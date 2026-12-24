// Read-only health checks for a Parabok repository.
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use rusqlite::{Connection, OpenFlags};

use crate::logfile::{HEADER, MAX_OBJECT};
use crate::shared::shared_folder;

pub const SCHEMA_VERSION: u32 = 2;
const HEADER_V1: &[u8; 8] = b"PRBKLOG1";
const REQUIRED_TABLES: &[&str] = &["campaigns", "variants", "trials", "objects"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckStatus {
    Ok,
    Warn,
    Fail,
}

impl CheckStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Warn => "warn",
            Self::Fail => "fail",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HealthCheck {
    pub name: &'static str,
    pub status: CheckStatus,
    pub detail: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HealthReport {
    pub ok: bool,
    pub repo: PathBuf,
    pub checks: Vec<HealthCheck>,
}

/// Inspect `.parabok` without mutating, migrating, or healing any file.
pub fn doctor(repo: &Path) -> HealthReport {
    let parabok = repo.join(".parabok");
    let db_path = parabok.join("graph.sqlite");
    let mut checks = Vec::new();
    if !parabok.is_dir() || !db_path.is_file() {
        checks.push(check(
            "repo_dir",
            CheckStatus::Fail,
            format!("no Parabok repository at {}", repo.display()),
        ));
        return HealthReport {
            ok: false,
            repo: repo.to_path_buf(),
            checks,
        };
    }
    checks.push(check(
        "repo_dir",
        CheckStatus::Ok,
        parabok.display().to_string(),
    ));
    checks.push(check_sqlite(&db_path));
    checks.push(check_object_log(&parabok));
    checks.push(check_lock(&parabok));
    checks.push(check_shared(repo));
    let ok = checks.iter().all(|item| item.status != CheckStatus::Fail);
    HealthReport {
        ok,
        repo: repo.to_path_buf(),
        checks,
    }
}

fn check(name: &'static str, status: CheckStatus, detail: impl Into<String>) -> HealthCheck {
    HealthCheck {
        name,
        status,
        detail: detail.into(),
    }
}

fn check_sqlite(path: &Path) -> HealthCheck {
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let conn = match Connection::open_with_flags(path, flags) {
        Ok(conn) => conn,
        Err(err) => return check("sqlite", CheckStatus::Fail, format!("open failed: {err}")),
    };
    let integrity: String = match conn.query_row("PRAGMA integrity_check", [], |row| row.get(0)) {
        Ok(value) => value,
        Err(err) => {
            return check(
                "sqlite",
                CheckStatus::Fail,
                format!("integrity_check failed: {err}"),
            );
        }
    };
    if integrity != "ok" {
        return check(
            "sqlite",
            CheckStatus::Fail,
            format!("integrity: {integrity}"),
        );
    }
    for table in REQUIRED_TABLES {
        let found: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name=?1",
                [table],
                |row| row.get(0),
            )
            .unwrap_or(0);
        if found == 0 {
            return check(
                "sqlite",
                CheckStatus::Fail,
                format!("missing table {table}"),
            );
        }
    }
    let journal: String = conn
        .query_row("PRAGMA journal_mode", [], |row| row.get(0))
        .unwrap_or_else(|_| "unknown".to_string());
    if !journal.eq_ignore_ascii_case("wal") {
        return check(
            "sqlite",
            CheckStatus::Warn,
            format!("integrity ok, journal_mode={journal} (expected wal)"),
        );
    }
    check(
        "sqlite",
        CheckStatus::Ok,
        format!("integrity ok, journal_mode=wal, schema_version={SCHEMA_VERSION}"),
    )
}

fn check_object_log(parabok: &Path) -> HealthCheck {
    let path = parabok.join("objects.log");
    if !path.is_file() {
        return check("object_log", CheckStatus::Fail, "objects.log is missing");
    }
    let file_len = match fs::metadata(&path) {
        Ok(meta) => meta.len(),
        Err(err) => {
            return check(
                "object_log",
                CheckStatus::Fail,
                format!("stat failed: {err}"),
            )
        }
    };
    if file_len < 8 {
        return check(
            "object_log",
            CheckStatus::Fail,
            "objects.log shorter than 8-byte header",
        );
    }
    let mut file = match File::open(&path) {
        Ok(file) => file,
        Err(err) => {
            return check(
                "object_log",
                CheckStatus::Fail,
                format!("open failed: {err}"),
            )
        }
    };
    let mut magic = [0u8; 8];
    if let Err(err) = file.read_exact(&mut magic) {
        return check(
            "object_log",
            CheckStatus::Fail,
            format!("header read failed: {err}"),
        );
    }
    let legacy = if &magic == HEADER {
        false
    } else if &magic == HEADER_V1 {
        true
    } else {
        return check("object_log", CheckStatus::Fail, "bad object log magic");
    };
    let mut pos: u64 = 8;
    let mut records: u64 = 0;
    while pos < file_len {
        if file_len - pos < 9 {
            return check(
                "object_log",
                CheckStatus::Fail,
                format!("truncated record header at offset {pos}"),
            );
        }
        let mut head = [0u8; 9];
        if let Err(err) = file.read_exact(&mut head) {
            return check(
                "object_log",
                CheckStatus::Fail,
                format!("read failed at {pos}: {err}"),
            );
        }
        if head[0] > 1 {
            return check(
                "object_log",
                CheckStatus::Fail,
                format!("unknown object kind {} at offset {pos}", head[0]),
            );
        }
        let len = u64::from_le_bytes(head[1..].try_into().expect("eight bytes"));
        if len > MAX_OBJECT || pos + 9 + len > file_len {
            return check(
                "object_log",
                CheckStatus::Fail,
                format!("truncated object payload at offset {pos}"),
            );
        }
        pos += 9 + len;
        if let Err(err) = file.seek(SeekFrom::Start(pos)) {
            return check(
                "object_log",
                CheckStatus::Fail,
                format!("seek failed: {err}"),
            );
        }
        records += 1;
    }
    let torn = count_torn(parabok);
    if legacy {
        return check(
            "object_log",
            CheckStatus::Warn,
            format!("v1 header ({records} records, {file_len} bytes); upgrades on next write"),
        );
    }
    if torn > 0 {
        return check(
            "object_log",
            CheckStatus::Warn,
            format!("{records} records ({file_len} bytes); {torn} torn tail backup(s) present"),
        );
    }
    check(
        "object_log",
        CheckStatus::Ok,
        format!("PRBKLOG2, {records} records, {file_len} bytes"),
    )
}

fn count_torn(parabok: &Path) -> usize {
    fs::read_dir(parabok)
        .ok()
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| {
            entry
                .file_name()
                .to_string_lossy()
                .starts_with("objects.log.torn-")
        })
        .count()
}

fn check_lock(parabok: &Path) -> HealthCheck {
    let path = parabok.join("objects.lock");
    if !path.is_file() {
        return check("object_lock", CheckStatus::Ok, "lock file not created yet");
    }
    let file = match File::open(&path) {
        Ok(file) => file,
        Err(err) => {
            return check(
                "object_lock",
                CheckStatus::Fail,
                format!("open failed: {err}"),
            )
        }
    };
    match file.try_lock_shared() {
        Ok(()) => {
            let _ = file.unlock();
            check("object_lock", CheckStatus::Ok, "lock available")
        }
        Err(fs::TryLockError::WouldBlock) => check(
            "object_lock",
            CheckStatus::Warn,
            "lock currently held by another process",
        ),
        Err(fs::TryLockError::Error(err)) => check(
            "object_lock",
            CheckStatus::Fail,
            format!("lock unsupported: {err}"),
        ),
    }
}

fn check_shared(repo: &Path) -> HealthCheck {
    match shared_folder(repo) {
        Some(found) => check(
            "shared_folder",
            CheckStatus::Warn,
            format!(
                "{} folder ({}) may break file locking",
                found.kind.as_str(),
                found.detail
            ),
        ),
        None => check("shared_folder", CheckStatus::Ok, "local filesystem"),
    }
}

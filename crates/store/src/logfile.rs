// Records in objects.log: header, append, read, scan. obsidian-vault/12-Scope-Docs/CD-PRBK-30-store-compartilhado.md
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use parabok_domain::{Hash, Result};
use rusqlite::params;

use crate::db::Db;
use crate::error::{io_err, sql_err};

// 0.1.2 wrote PRBKLOG1 and appended without a lock; its binary must refuse a store that needs one.
pub(crate) const HEADER: &[u8; 8] = b"PRBKLOG2";
const HEADER_V1: &[u8; 8] = b"PRBKLOG1";
pub(crate) const MAX_OBJECT: u64 = 512 * 1024 * 1024;

pub(crate) fn ensure_header(path: &Path) -> Result<()> {
    let mut file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(path)
        .map_err(|err| io_err(err, "open log", path))?;
    if file
        .metadata()
        .map_err(|err| io_err(err, "stat log", path))?
        .len()
        == 0
    {
        file.write_all(HEADER)
            .map_err(|err| io_err(err, "write log header", path))?;
        file.sync_all()
            .map_err(|err| io_err(err, "sync log", path))?;
        return Ok(());
    }
    let mut magic = [0u8; 8];
    file.read_exact(&mut magic)
        .map_err(|err| io_err(err, "read log header", path))?;
    if &magic == HEADER {
        return Ok(());
    }
    if &magic == HEADER_V1 {
        file.seek(SeekFrom::Start(0))
            .map_err(|err| io_err(err, "seek log header", path))?;
        file.write_all(HEADER)
            .map_err(|err| io_err(err, "upgrade log header", path))?;
        return file.sync_all().map_err(|err| io_err(err, "sync log", path));
    }
    Err(
        parabok_domain::coded(&parabok_domain::INTEGRITY_FAILURE, "bad object log magic")
            .ctx("path", path.display().to_string()),
    )
}

pub(crate) fn append_record(path: &Path, kind: u8, payload: &[u8]) -> Result<u64> {
    if payload.len() as u64 > MAX_OBJECT {
        return Err(
            parabok_domain::coded(&parabok_domain::INVALID_INPUT, "object exceeds 512MB")
                .ctx("len", payload.len()),
        );
    }
    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)
        .map_err(|err| io_err(err, "append log", path))?;
    let offset = file
        .seek(SeekFrom::End(0))
        .map_err(|err| io_err(err, "seek log", path))?;
    let mut head = [0u8; 9];
    head[0] = kind;
    head[1..].copy_from_slice(&(payload.len() as u64).to_le_bytes());
    file.write_all(&head)
        .map_err(|err| io_err(err, "write log", path))?;
    file.write_all(payload)
        .map_err(|err| io_err(err, "write log", path))?;
    file.sync_all()
        .map_err(|err| io_err(err, "sync log", path))?;
    Ok(offset)
}

pub(crate) fn read_record(path: &Path, offset: u64, expected_len: u64) -> Result<(u8, Vec<u8>)> {
    if expected_len > MAX_OBJECT {
        return Err(
            parabok_domain::coded(&parabok_domain::INVALID_INPUT, "object exceeds 512MB")
                .ctx("len", expected_len),
        );
    }
    let mut file = File::open(path).map_err(|err| io_err(err, "open log", path))?;
    file.seek(SeekFrom::Start(offset))
        .map_err(|err| io_err(err, "seek log", path))?;
    let mut kind = [0u8; 1];
    file.read_exact(&mut kind)
        .map_err(|err| io_err(err, "read log", path))?;
    let mut len_buf = [0u8; 8];
    file.read_exact(&mut len_buf)
        .map_err(|err| io_err(err, "read log", path))?;
    let len = u64::from_le_bytes(len_buf);
    if len != expected_len {
        return Err(
            parabok_domain::coded(&parabok_domain::INTEGRITY_FAILURE, "object length mismatch")
                .ctx("path", path.display().to_string()),
        );
    }
    let mut payload = vec![0u8; len as usize];
    file.read_exact(&mut payload)
        .map_err(|err| io_err(err, "read log", path))?;
    Ok((kind[0], payload))
}

// A record cut short after the committed end is what a dead writer leaves; `heal` cuts it away.
pub(crate) fn scan_log(path: &Path, mut pos: u64, db: &Db, heal: bool) -> Result<u64> {
    let file_len = fs::metadata(path)
        .map_err(|err| io_err(err, "stat log", path))?
        .len();
    let mut file = File::open(path).map_err(|err| io_err(err, "open log", path))?;
    while pos < file_len {
        file.seek(SeekFrom::Start(pos))
            .map_err(|err| io_err(err, "seek log", path))?;
        let mut head = [0u8; 9];
        let have = (file_len - pos).min(9) as usize;
        file.read_exact(&mut head[..have])
            .map_err(|err| io_err(err, "scan log", path))?;
        if have >= 1 && head[0] > 1 {
            return Err(
                parabok_domain::coded(&parabok_domain::INTEGRITY_FAILURE, "unknown object kind")
                    .ctx("kind", head[0]),
            );
        }
        if have < 9 {
            return cut_tail(path, pos, file_len, heal);
        }
        let kind = head[0];
        let len = u64::from_le_bytes(head[1..].try_into().expect("eight bytes"));
        if len > MAX_OBJECT {
            return Err(parabok_domain::coded(
                &parabok_domain::INTEGRITY_FAILURE,
                "truncated object log",
            )
            .ctx("offset", pos));
        }
        if pos + 1 + 8 + len > file_len {
            return cut_tail(path, pos, file_len, heal);
        }
        let mut payload = vec![0u8; len as usize];
        file.read_exact(&mut payload)
            .map_err(|err| io_err(err, "scan log", path))?;
        let hash = if kind == 0 {
            Hash::blob(&payload)
        } else {
            Hash::tree(&payload)
        };
        db.write("scan insert", |tx| {
            tx.execute(
                "INSERT OR IGNORE INTO objects(hash, offset, len, kind) VALUES (?1, ?2, ?3, ?4)",
                params![hash.to_hex(), pos as i64, len as i64, kind as i64],
            )
            .map_err(|err| sql_err(err, "scan insert"))?;
            Ok(())
        })?;
        pos += 1 + 8 + len;
    }
    Ok(pos)
}

// The cut bytes are kept beside the log first; nothing below `pos` is touched.
fn cut_tail(path: &Path, pos: u64, file_len: u64, heal: bool) -> Result<u64> {
    if !heal {
        return Err(
            parabok_domain::coded(&parabok_domain::INTEGRITY_FAILURE, "truncated object log")
                .ctx("offset", pos),
        );
    }
    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)
        .map_err(|err| io_err(err, "open log", path))?;
    file.seek(SeekFrom::Start(pos))
        .map_err(|err| io_err(err, "seek log", path))?;
    let mut tail = Vec::with_capacity((file_len - pos) as usize);
    file.read_to_end(&mut tail)
        .map_err(|err| io_err(err, "read torn tail", path))?;
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis())
        .unwrap_or(0);
    let kept = path.with_file_name(format!("objects.log.torn-{stamp}"));
    fs::write(&kept, &tail).map_err(|err| io_err(err, "keep torn tail", &kept))?;
    file.set_len(pos)
        .map_err(|err| io_err(err, "cut torn tail", path))?;
    file.sync_all()
        .map_err(|err| io_err(err, "sync log", path))?;
    Ok(pos)
}

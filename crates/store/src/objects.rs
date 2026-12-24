use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use parabok_domain::{BlobCache, Hash, ObjectStore, Result, TreeEntry};
use rusqlite::params;

use crate::busy::BusyPolicy;
use crate::db::{Db, meta_get, meta_set};
use crate::error::{io_err, sql_err};
use crate::logfile::{HEADER, append_record, ensure_header, read_record, scan_log};
use crate::objlock::{LogLock, Mode};

static PARTIALS: AtomicU64 = AtomicU64::new(0);

pub struct Objects {
    pub(crate) db: Arc<Db>,
    pub(crate) parabok: PathBuf,
    gate: Mutex<()>,
    lock: LogLock,
}

pub(crate) struct Located {
    pub offset: u64,
    pub len: u64,
    pub kind: u8,
    pub loc: u8,
    pub clen: u64,
}

impl Objects {
    pub(crate) fn open(db: Arc<Db>, parabok: PathBuf) -> Result<Self> {
        let lock = LogLock::new(&parabok, BusyPolicy::from_env()?.total);
        let objects = Self {
            db,
            parabok,
            gate: Mutex::new(()),
            lock,
        };
        objects.sync()?;
        Ok(objects)
    }

    pub(crate) fn log_path(&self) -> PathBuf {
        self.parabok.join("objects.log")
    }

    pub(crate) fn pack_path(&self) -> PathBuf {
        self.parabok.join("objects.pack")
    }

    pub(crate) fn lock_file(&self, mode: Mode) -> Result<crate::objlock::Held> {
        self.lock.acquire(mode)
    }

    pub(crate) fn lock_gate(&self) -> Result<std::sync::MutexGuard<'_, ()>> {
        self.gate
            .lock()
            .map_err(|_| parabok_domain::coded(&parabok_domain::INTERNAL, "object log lock poisoned"))
    }

    // The open check is shared; only a log longer than its recorded end needs the exclusive lock.
    fn sync(&self) -> Result<()> {
        let _gate = self.lock_gate()?;
        {
            let _shared = self.lock.acquire(Mode::Shared)?;
            if self.log_is_current()? {
                return Ok(());
            }
        }
        let _held = self.lock.acquire(Mode::Exclusive)?;
        ensure_header(&self.log_path())?;
        self.catch_up_locked()
    }

    fn log_is_current(&self) -> Result<bool> {
        let path = self.log_path();
        let Ok(mut file) = File::open(&path) else {
            return Ok(false);
        };
        let len = file
            .metadata()
            .map_err(|err| io_err(err, "stat log", &path))?
            .len();
        let mut magic = [0u8; 8];
        if len < HEADER.len() as u64 || file.read_exact(&mut magic).is_err() || &magic != HEADER {
            return Ok(false);
        }
        let conn = self.db.lock()?;
        let end = meta_get(&conn, "log_end")?.and_then(|value| value.parse::<u64>().ok());
        Ok(end == Some(len))
    }

    // Holds the exclusive lock. Indexes what a dead writer left whole and cuts what it left torn.
    fn catch_up_locked(&self) -> Result<()> {
        let len = fs::metadata(self.log_path())
            .map_err(|err| io_err(err, "stat log", &self.log_path()))?
            .len();
        let conn = self.db.lock()?;
        let committed = meta_get(&conn, "log_end")?.and_then(|value| value.parse::<u64>().ok());
        drop(conn);
        let start = committed.unwrap_or(HEADER.len() as u64);
        if start > len {
            return self.reconcile_locked();
        }
        if start == len {
            return Ok(());
        }
        let end = scan_log(&self.log_path(), start, &self.db, committed.is_some())?;
        if end == start {
            return Ok(());
        }
        self.db
            .write("log end", |tx| meta_set(tx, "log_end", &end.to_string()))
    }

    fn put_raw(&self, kind: u8, payload: &[u8], hash: Hash) -> Result<()> {
        let _gate = self.lock_gate()?;
        let hex = hash.to_hex();
        let conn = self.db.lock()?;
        let exists: bool = conn
            .query_row("SELECT 1 FROM objects WHERE hash = ?1", [&hex], |_| Ok(()))
            .optional_row()
            .map_err(|err| sql_err(err, "object lookup"))?
            .is_some();
        if exists {
            return Ok(());
        }
        drop(conn);
        let _held = self.lock.acquire(Mode::Exclusive)?;
        let conn = self.db.lock()?;
        let exists: bool = conn
            .query_row("SELECT 1 FROM objects WHERE hash = ?1", [&hex], |_| Ok(()))
            .optional_row()
            .map_err(|err| sql_err(err, "object lookup"))?
            .is_some();
        drop(conn);
        if exists {
            return Ok(());
        }
        self.catch_up_locked()?;
        let offset = append_record(&self.log_path(), kind, payload)?;
        let end = offset + 1 + 8 + payload.len() as u64;
        self.db.write("object insert", |tx| {
            tx.execute(
                "INSERT OR IGNORE INTO objects(hash, offset, len, kind) VALUES (?1, ?2, ?3, ?4)",
                params![hex, offset as i64, payload.len() as i64, kind as i64],
            )
            .map_err(|err| sql_err(err, "object insert"))?;
            meta_set(tx, "log_end", &end.to_string())
        })
    }

    pub(crate) fn locate(&self, hash: &Hash) -> Result<Located> {
        let conn = self.db.lock()?;
        let found = conn
            .query_row(
                "SELECT offset, len, kind, loc, clen FROM objects WHERE hash = ?1",
                [hash.to_hex()],
                |row| {
                    Ok(Located {
                        offset: row.get::<_, i64>(0)? as u64,
                        len: row.get::<_, i64>(1)? as u64,
                        kind: row.get::<_, i64>(2)? as u8,
                        loc: row.get::<_, i64>(3)? as u8,
                        clen: row.get::<_, i64>(4)? as u64,
                    })
                },
            )
            .optional_located()
            .map_err(|err| sql_err(err, "object read"))?;
        found.ok_or_else(|| {
            parabok_domain::coded(&parabok_domain::NOT_FOUND, "object not found")
                .ctx("hash", hash.to_hex())
        })
    }

    fn read_any(&self, hash: &Hash) -> Result<(u8, Vec<u8>)> {
        let _gate = self.lock_gate()?;
        let _shared = self.lock.acquire(Mode::Shared)?;
        let located = self.locate(hash)?;
        let (kind, payload) = if located.loc == 0 {
            read_record(&self.log_path(), located.offset, located.len)?
        } else {
            crate::pack::read_packed(&self.pack_path(), &located)?
        };
        verify(hash, located.kind, kind, &payload)?;
        Ok((kind, payload))
    }

    fn read_log_only(&self, hash: &Hash) -> Result<(u8, Vec<u8>)> {
        let _gate = self.lock_gate()?;
        let _shared = self.lock.acquire(Mode::Shared)?;
        let located = self.locate(hash)?;
        if located.loc != 0 {
            return Err(
                parabok_domain::coded(&parabok_domain::CONFLICT, "object is packed")
                    .ctx("hash", hash.to_hex()),
            );
        }
        let (kind, payload) = read_record(&self.log_path(), located.offset, located.len)?;
        verify(hash, located.kind, kind, &payload)?;
        Ok((kind, payload))
    }
}

fn verify(hash: &Hash, expected_kind: u8, kind: u8, payload: &[u8]) -> Result<()> {
    if kind != expected_kind {
        return Err(
            parabok_domain::coded(&parabok_domain::INTEGRITY_FAILURE, "object kind mismatch")
                .ctx("hash", hash.to_hex()),
        );
    }
    let actual = match kind {
        0 => Hash::blob(payload),
        1 => Hash::tree(payload),
        _ => {
            return Err(
                parabok_domain::coded(&parabok_domain::INTEGRITY_FAILURE, "unknown object kind")
                    .ctx("kind", kind),
            );
        }
    };
    if actual != *hash {
        return Err(
            parabok_domain::coded(&parabok_domain::INTEGRITY_FAILURE, "object hash mismatch")
                .ctx("hash", hash.to_hex()),
        );
    }
    Ok(())
}

impl ObjectStore for Objects {
    fn put_blob(&self, content: &[u8]) -> Result<Hash> {
        let hash = Hash::blob(content);
        self.put_raw(0, content, hash)?;
        Ok(hash)
    }

    fn put_tree(&self, entries: &[TreeEntry]) -> Result<Hash> {
        let canonical = parabok_domain::canonical_tree(entries)?;
        let hash = Hash::tree(&canonical);
        self.put_raw(1, &canonical, hash)?;
        Ok(hash)
    }

    fn get_blob(&self, hash: &Hash) -> Result<Vec<u8>> {
        let (kind, payload) = self.read_any(hash)?;
        if kind != 0 {
            return Err(
                parabok_domain::coded(&parabok_domain::INVALID_INPUT, "object is not a blob")
                    .ctx("hash", hash.to_hex()),
            );
        }
        Ok(payload)
    }

    fn get_tree(&self, hash: &Hash) -> Result<Vec<TreeEntry>> {
        let (kind, payload) = self.read_log_only(hash)?;
        if kind != 1 {
            return Err(
                parabok_domain::coded(&parabok_domain::INVALID_INPUT, "object is not a tree")
                    .ctx("hash", hash.to_hex()),
            );
        }
        parabok_domain::decode_tree(&payload)
    }

    fn has_object(&self, hash: &Hash) -> Result<bool> {
        let conn = self.db.lock()?;
        let found = conn
            .query_row(
                "SELECT 1 FROM objects WHERE hash = ?1",
                [hash.to_hex()],
                |_| Ok(()),
            )
            .optional_row()
            .map_err(|err| sql_err(err, "object lookup"))?;
        Ok(found.is_some())
    }

    fn read_object(&self, hash: &Hash) -> Result<(u8, Vec<u8>)> {
        self.read_any(hash)
    }

    fn put_object(&self, kind: u8, bytes: &[u8]) -> Result<Hash> {
        let hash = match kind {
            0 => Hash::blob(bytes),
            1 => Hash::tree(bytes),
            other => {
                return Err(parabok_domain::coded(
                    &parabok_domain::INTEGRITY_FAILURE,
                    "unknown object kind",
                )
                .ctx("kind", other));
            }
        };
        self.put_raw(kind, bytes, hash)?;
        Ok(hash)
    }

    fn pack(&self) -> Result<parabok_domain::PackReport> {
        self.pack_blobs()
    }
}

impl BlobCache for Objects {
    fn materialize_blob(&self, hash: &Hash) -> Result<PathBuf> {
        let path = cache_path(&self.parabok, hash);
        if path.is_file() {
            return Ok(path);
        }
        let bytes = self.get_blob(hash)?;
        let _gate = self.lock_gate()?;
        if path.is_file() {
            return Ok(path);
        }
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|err| io_err(err, "create cache", parent))?;
        }
        let tmp = path.with_extension(format!(
            "partial-{}-{}",
            std::process::id(),
            PARTIALS.fetch_add(1, Ordering::Relaxed)
        ));
        fs::write(&tmp, bytes).map_err(|err| io_err(err, "write cache", &tmp))?;
        let mut perms = fs::metadata(&tmp)
            .map_err(|err| io_err(err, "stat cache", &tmp))?
            .permissions();
        perms.set_readonly(true);
        fs::set_permissions(&tmp, perms).map_err(|err| io_err(err, "chmod cache", &tmp))?;
        if let Err(err) = fs::rename(&tmp, &path) {
            // Another process cached the same blob first; that copy is as good.
            let _ = fs::remove_file(&tmp);
            if !path.is_file() {
                return Err(io_err(err, "rename cache", &path));
            }
        }
        Ok(path)
    }
}

fn cache_path(parabok: &Path, hash: &Hash) -> PathBuf {
    let hex = hash.to_hex();
    parabok.join("cache").join(&hex[..2]).join(&hex[2..])
}

trait OptionalUnit {
    fn optional_row(self) -> rusqlite::Result<Option<()>>;
}

impl OptionalUnit for rusqlite::Result<()> {
    fn optional_row(self) -> rusqlite::Result<Option<()>> {
        match self {
            Ok(()) => Ok(Some(())),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(err) => Err(err),
        }
    }
}

trait OptionalLocated {
    fn optional_located(self) -> rusqlite::Result<Option<Located>>;
}

impl OptionalLocated for rusqlite::Result<Located> {
    fn optional_located(self) -> rusqlite::Result<Option<Located>> {
        match self {
            Ok(value) => Ok(Some(value)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(err) => Err(err),
        }
    }
}

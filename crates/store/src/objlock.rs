// One system file lock for objects.log. obsidian-vault/12-Scope-Docs/CD-PRBK-30-store-compartilhado.md
use std::fs::{File, OpenOptions, TryLockError};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use parabok_domain::{IO_FAILURE, Result, STORE_BUSY, coded};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mode {
    Shared,
    Exclusive,
}

pub(crate) struct LogLock {
    path: PathBuf,
    turn: PathBuf,
    total: Duration,
}

/// The lock is held while this value lives; closing its handle gives it back.
pub(crate) struct Held {
    file: File,
}

impl Drop for Held {
    fn drop(&mut self) {
        let _ = self.file.unlock();
    }
}

impl LogLock {
    pub(crate) fn new(parabok: &Path, total: Duration) -> Self {
        Self {
            path: parabok.join("objects.lock"),
            turn: parabok.join("objects.turn"),
            total,
        }
    }

    /// Every call opens its own handles, so no two threads ever share one lock.
    /// The turn file is held while waiting for the lock itself: a waiting writer
    /// then stops new readers from taking the lock first, so nobody starves.
    pub(crate) fn acquire(&self, mode: Mode) -> Result<Held> {
        let started = Instant::now();
        let turn = self.take(&self.turn, Mode::Exclusive, started)?;
        let held = self.take(&self.path, mode, started);
        drop(turn);
        held
    }

    fn take(&self, path: &Path, mode: Mode, started: Instant) -> Result<Held> {
        let file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(path)
            .map_err(|err| crate::error::io_err(err, "open object lock", path))?;
        let mut wait = Duration::from_millis(1);
        loop {
            let tried = match mode {
                Mode::Shared => file.try_lock_shared(),
                Mode::Exclusive => file.try_lock(),
            };
            match tried {
                Ok(()) => return Ok(Held { file }),
                Err(TryLockError::WouldBlock) => {}
                Err(TryLockError::Error(err)) => {
                    return Err(coded(&IO_FAILURE, err.to_string())
                        .ctx("op", "lock objects")
                        .ctx("path", path.display().to_string())
                        .ctx(
                            "hint",
                            "this file system refuses file locks; keep .parabok on a local disk",
                        ));
                }
            }
            if started.elapsed() >= self.total {
                return Err(
                    coded(&STORE_BUSY, "the object log is held by another process")
                        .ctx("op", "object log lock")
                        .ctx("waited_ms", started.elapsed().as_millis() as u64),
                );
            }
            thread::sleep(wait);
            wait = (wait * 2).min(Duration::from_millis(20));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!("parabok-objlock-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        path
    }

    #[test]
    fn exclusive_waits_for_shared_and_shared_ones_share() {
        let path = dir("modes");
        let lock = LogLock::new(&path, Duration::from_millis(80));
        let one = lock.acquire(Mode::Shared).unwrap();
        let two = lock.acquire(Mode::Shared).unwrap();
        let busy = lock.acquire(Mode::Exclusive).err().unwrap();
        assert_eq!(busy.code(), STORE_BUSY);
        assert!(busy.retryable());
        drop((one, two));
        let held = lock.acquire(Mode::Exclusive).unwrap();
        assert_eq!(lock.acquire(Mode::Shared).err().unwrap().code(), STORE_BUSY);
        drop(held);
        assert!(lock.acquire(Mode::Shared).is_ok());
        let _ = std::fs::remove_dir_all(&path);
    }
}

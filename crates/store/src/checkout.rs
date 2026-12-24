use std::fs;
use std::path::{Path, PathBuf};

use parabok_domain::{CheckoutWrite, Result};
use reflink_copy::reflink_or_copy;

use crate::error::io_err;
use crate::scan::WorkspaceFs;

impl CheckoutWrite for WorkspaceFs {
    fn prepare_empty_dir(&self, path: &Path) -> Result<()> {
        if path.exists() {
            let mut entries = fs::read_dir(path).map_err(|err| io_err(err, "read dir", path))?;
            if entries.next().is_some() {
                return Err(
                    parabok_domain::coded(&parabok_domain::CONFLICT, "destination is not empty")
                        .ctx("path", path.display().to_string()),
                );
            }
        } else {
            fs::create_dir_all(path).map_err(|err| io_err(err, "create", path))?;
        }
        Ok(())
    }

    fn create_dirs(&self, path: &Path) -> Result<()> {
        fs::create_dir_all(path).map_err(|err| io_err(err, "create", path))
    }

    fn canonical(&self, path: &Path) -> Result<PathBuf> {
        fs::canonicalize(path).map_err(|err| io_err(err, "canonicalize", path))
    }

    fn place_reflink(&self, from: &Path, to: &Path, mode: u32) -> Result<()> {
        if let Some(parent) = to.parent() {
            fs::create_dir_all(parent).map_err(|err| io_err(err, "create", parent))?;
        }
        if to.exists() {
            fs::remove_file(to).map_err(|err| io_err(err, "remove", to))?;
        }
        reflink_or_copy(from, to).map_err(|err| io_err(err, "reflink", to))?;
        apply_mode(to, mode)
    }
}

// obsidian-vault/11-Domain-Reference/parabok-windows.md
#[cfg(unix)]
fn apply_mode(to: &Path, mode: u32) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let mut perms = fs::metadata(to)
        .map_err(|err| io_err(err, "stat", to))?
        .permissions();
    perms.set_mode(if mode & 0o111 != 0 { 0o755 } else { 0o644 });
    fs::set_permissions(to, perms).map_err(|err| io_err(err, "chmod", to))
}

// obsidian-vault/11-Domain-Reference/parabok-windows.md
#[cfg(not(unix))]
#[allow(clippy::permissions_set_readonly_false)]
fn apply_mode(to: &Path, _mode: u32) -> Result<()> {
    let mut perms = fs::metadata(to)
        .map_err(|err| io_err(err, "stat", to))?
        .permissions();
    perms.set_readonly(false);
    fs::set_permissions(to, perms).map_err(|err| io_err(err, "chmod", to))
}


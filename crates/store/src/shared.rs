// Is the store on a network or synced folder? obsidian-vault/12-Scope-Docs/CD-PRBK-30-store-compartilhado.md
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SharedKind {
    Network,
    Synced,
}

impl SharedKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Network => "network",
            Self::Synced => "synced",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SharedFolder {
    pub kind: SharedKind,
    /// The file system name or the sync client the folder belongs to.
    pub detail: String,
    pub path: PathBuf,
}

/// Looks at `.parabok` after its symlinks are resolved, and at the path as it was given.
pub fn shared_folder(repo: &Path) -> Option<SharedFolder> {
    let parabok = repo.join(".parabok");
    let real = std::fs::canonicalize(&parabok).unwrap_or_else(|_| parabok.clone());
    let found = network(&real)
        .map(|detail| (SharedKind::Network, detail))
        .or_else(|| {
            synced(&real)
                .or_else(|| synced(repo))
                .map(|name| (SharedKind::Synced, name))
        });
    found.map(|(kind, detail)| SharedFolder {
        kind,
        detail,
        path: repo.to_path_buf(),
    })
}

fn synced(path: &Path) -> Option<String> {
    path.components().find_map(|part| match part {
        std::path::Component::Normal(name) => synced_name(&name.to_string_lossy()),
        _ => None,
    })
}

// Whole folder names only: a checkout called onedrive-cli is not a sync folder.
fn synced_name(name: &str) -> Option<String> {
    let lower = name.trim().to_lowercase();
    let client = match lower.as_str() {
        "dropbox" => "Dropbox",
        "onedrive" => "OneDrive",
        "google drive" | "googledrive" => "Google Drive",
        "icloud drive" | "iclouddrive" | "mobile documents" | "com~apple~clouddocs" => "iCloud",
        "cloudstorage" => "CloudStorage",
        "box sync" => "Box",
        "nextcloud" => "Nextcloud",
        "owncloud" => "ownCloud",
        _ if lower.starts_with("dropbox (") => "Dropbox",
        _ if lower.starts_with("onedrive - ") => "OneDrive",
        _ => return None,
    };
    Some(client.to_string())
}

// What `statfs` calls a Linux file system whose locks and caching cannot be trusted.
#[allow(dead_code)]
fn linux_network(magic: u64) -> Option<&'static str> {
    Some(match magic & 0xFFFF_FFFF {
        0x6969 => "nfs",
        0x517B => "smb",
        0xFE53_4D42 => "smb2",
        0xFF53_4D42 => "cifs",
        0x7375_7245 => "coda",
        0x5346_414F => "afs",
        0x564C => "ncp",
        0x00C3_6400 => "ceph",
        0x0102_1997 => "9p",
        0x0BD0_0BD0 => "lustre",
        0x786F_4256 => "vboxsf",
        _ => return None,
    })
}

#[allow(dead_code)]
fn macos_network(name: &str) -> Option<&'static str> {
    Some(match name {
        "nfs" => "nfs",
        "smbfs" => "smbfs",
        "afpfs" => "afpfs",
        "webdav" => "webdav",
        "cifs" => "cifs",
        _ => return None,
    })
}

#[cfg(target_os = "linux")]
fn network(path: &Path) -> Option<String> {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;
    let c_path = CString::new(path.as_os_str().as_bytes()).ok()?;
    let mut stats = std::mem::MaybeUninit::<libc::statfs>::zeroed();
    // SAFETY: the path is a valid C string and `stats` is a zeroed statfs the call fills in.
    let status = unsafe { libc::statfs(c_path.as_ptr(), stats.as_mut_ptr()) };
    if status != 0 {
        return None;
    }
    // SAFETY: statfs returned 0, so the structure is initialised.
    let stats = unsafe { stats.assume_init() };
    linux_network(stats.f_type as u64).map(str::to_string)
}

#[cfg(target_os = "macos")]
fn network(path: &Path) -> Option<String> {
    use std::ffi::{CStr, CString};
    use std::os::unix::ffi::OsStrExt;
    let c_path = CString::new(path.as_os_str().as_bytes()).ok()?;
    let mut stats = std::mem::MaybeUninit::<libc::statfs>::zeroed();
    // SAFETY: the path is a valid C string and `stats` is a zeroed statfs the call fills in.
    let status = unsafe { libc::statfs(c_path.as_ptr(), stats.as_mut_ptr()) };
    if status != 0 {
        return None;
    }
    // SAFETY: statfs returned 0, so the structure is initialised.
    let stats = unsafe { stats.assume_init() };
    // SAFETY: the kernel fills f_fstypename with a NUL ended name.
    let name = unsafe { CStr::from_ptr(stats.f_fstypename.as_ptr()) };
    macos_network(&name.to_string_lossy()).map(str::to_string)
}

#[cfg(windows)]
fn network(path: &Path) -> Option<String> {
    use std::path::{Component, Prefix};
    #[link(name = "kernel32")]
    unsafe extern "system" {
        #[allow(non_snake_case)]
        fn GetDriveTypeW(root: *const u16) -> u32;
    }
    const DRIVE_REMOTE: u32 = 4;
    let Some(Component::Prefix(prefix)) = path.components().next() else {
        return None;
    };
    match prefix.kind() {
        Prefix::UNC(..) | Prefix::VerbatimUNC(..) => Some("unc".to_string()),
        Prefix::Disk(letter) | Prefix::VerbatimDisk(letter) => {
            let root: Vec<u16> = format!("{}:\\", letter as char)
                .encode_utf16()
                .chain([0])
                .collect();
            // SAFETY: `root` is a NUL ended UTF-16 string that outlives the call.
            let kind = unsafe { GetDriveTypeW(root.as_ptr()) };
            (kind == DRIVE_REMOTE).then(|| "remote drive".to_string())
        }
        _ => None,
    }
}

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
fn network(_path: &Path) -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linux_names_the_network_file_systems_and_not_the_local_ones() {
        assert_eq!(linux_network(0x6969), Some("nfs"));
        assert_eq!(linux_network(0xFF53_4D42), Some("cifs"));
        assert_eq!(linux_network(0xFFFF_FFFF_FF53_4D42), Some("cifs"));
        assert_eq!(linux_network(0x0102_1997), Some("9p"));
        assert_eq!(linux_network(0xEF53), None); // ext4
        assert_eq!(linux_network(0x9123_683E), None); // btrfs
        assert_eq!(linux_network(0x0102_1994), None); // tmpfs
        assert_eq!(linux_network(0x6573_5546), None); // fuse
    }

    #[test]
    fn macos_names_the_network_file_systems_and_not_the_local_ones() {
        for name in ["nfs", "smbfs", "afpfs", "webdav", "cifs"] {
            assert!(macos_network(name).is_some(), "{name}");
        }
        for name in ["apfs", "hfs", "msdos", "exfat", "devfs"] {
            assert_eq!(macos_network(name), None, "{name}");
        }
    }

    #[test]
    fn sync_client_folders_are_found_by_their_whole_name() {
        for (path, client) in [
            ("/Users/ana/Dropbox/lab", "Dropbox"),
            ("/Users/ana/Dropbox (Personal)/lab", "Dropbox"),
            ("C:/Users/ana/OneDrive - Acme/lab", "OneDrive"),
            ("C:/Users/ana/OneDRIVE/lab", "OneDrive"),
            ("/Users/ana/Google Drive/lab", "Google Drive"),
            (
                "/Users/ana/Library/Mobile Documents/com~apple~CloudDocs/lab",
                "iCloud",
            ),
            (
                "/Users/ana/Library/CloudStorage/OneDrive-Acme/lab",
                "CloudStorage",
            ),
            ("/home/ana/Nextcloud/lab", "Nextcloud"),
        ] {
            assert_eq!(synced(Path::new(path)).as_deref(), Some(client), "{path}");
        }
    }

    #[test]
    fn other_folders_are_not_flagged() {
        for path in [
            "/Users/ana/work/sync/lab",
            "/home/ana/src/onedrive-cli",
            "/home/ana/src/nextcloud-app/store",
            "/home/ana/dropbox-tools",
            "/var/lib/parabok",
            "C:/Users/ana/Documents/lab",
        ] {
            assert_eq!(synced(Path::new(path)), None, "{path}");
        }
    }

    #[test]
    fn a_store_on_the_local_disk_is_not_flagged_and_a_synced_name_is() {
        let root = std::env::temp_dir().join(format!("parabok-shared-{}", std::process::id()));
        let local = root.join("lab");
        let synced_dir = root.join("Dropbox").join("lab");
        for dir in [&local, &synced_dir] {
            std::fs::create_dir_all(dir.join(".parabok")).unwrap();
        }
        assert_eq!(shared_folder(&local), None);
        let found = shared_folder(&synced_dir).unwrap();
        assert_eq!(found.kind, SharedKind::Synced);
        assert_eq!(found.detail, "Dropbox");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn the_path_it_reports_is_the_repo() {
        let root = std::env::temp_dir().join(format!("parabok-shared-path-{}", std::process::id()));
        let repo = root.join("OneDrive").join("lab");
        std::fs::create_dir_all(repo.join(".parabok")).unwrap();
        assert_eq!(shared_folder(&repo).unwrap().path, repo);
        let _ = std::fs::remove_dir_all(&root);
    }
}

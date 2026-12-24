// Multi-workspace root tracking and repo-scoped frontier URI parsing for MCP.
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use parabok_domain::{Result, UNKNOWN_RESOURCE, coded, validate_campaign_name};
use serde_json::Value;

const PREFIX: &str = "parabok://campaign/";
const SUFFIX: &str = "/frontier";

#[derive(Default)]
pub struct Roots {
    dirs: Mutex<Vec<PathBuf>>,
}

impl Roots {
    fn lock(&self) -> MutexGuard<'_, Vec<PathBuf>> {
        self.dirs
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub fn update_from_value(&self, result: &Value) {
        let Some(items) = result.get("roots").and_then(Value::as_array) else {
            return;
        };
        let mut parsed = Vec::new();
        for item in items {
            if let Some(uri) = item.get("uri").and_then(Value::as_str)
                && let Some(path) = file_uri_to_path(uri)
                && !parsed.contains(&path)
            {
                parsed.push(path);
            }
        }
        *self.lock() = parsed;
    }

    pub fn snapshot(&self) -> Vec<PathBuf> {
        self.lock().clone()
    }

    /// Repositories visible to `resources/list`, paired with whether URIs should carry `?repo=`.
    pub fn list_repos(&self) -> Result<Vec<(PathBuf, bool)>> {
        let configured = self.snapshot();
        if !configured.is_empty() {
            let mut repos = Vec::new();
            for dir in &configured {
                if let Ok(found) = parabok_store::find_repo(dir)
                    && !repos.contains(&found)
                {
                    repos.push(found);
                }
            }
            let cwd_repo = parabok_store::find_repo(Path::new(".")).ok();
            let qualify = repos.len() > 1
                || repos
                    .first()
                    .is_some_and(|only| cwd_repo.as_ref() != Some(only));
            return Ok(repos.into_iter().map(|repo| (repo, qualify)).collect());
        }
        if let Some(env_repo) = env_repo() {
            return Ok(match parabok_store::find_repo(&env_repo) {
                Ok(found) => vec![(found, false)],
                Err(_) => Vec::new(),
            });
        }
        match parabok_store::find_repo(Path::new(".")) {
            Ok(found) => Ok(vec![(found, false)]),
            Err(err) if err.code() == parabok_domain::ErrorCode::RepoNotFound => Ok(Vec::new()),
            Err(err) => Err(err),
        }
    }

    /// Resolves the target repository for a resource read/subscription.
    pub fn resolve_repo(&self, explicit: Option<&Path>) -> Option<PathBuf> {
        if let Some(path) = explicit {
            return parabok_store::find_repo(path)
                .ok()
                .or_else(|| Some(path.to_path_buf()));
        }
        let configured = self.snapshot();
        if !configured.is_empty() {
            let mut repos = Vec::new();
            for dir in &configured {
                if let Ok(found) = parabok_store::find_repo(dir)
                    && !repos.contains(&found)
                {
                    repos.push(found);
                }
            }
            if repos.len() == 1 {
                return repos.into_iter().next();
            }
        }
        if let Some(env_repo) = env_repo() {
            return parabok_store::find_repo(&env_repo).ok().or(Some(env_repo));
        }
        parabok_store::find_repo(Path::new(".")).ok()
    }
}

pub fn env_repo() -> Option<PathBuf> {
    std::env::var_os("PARABOK_REPO")
        .filter(|val| !val.is_empty())
        .map(PathBuf::from)
}

pub fn format_frontier_uri(campaign: &str, repo: Option<&Path>) -> String {
    match repo {
        Some(path) => format!(
            "{PREFIX}{campaign}{SUFFIX}?repo={}",
            percent_encode(&path.to_string_lossy())
        ),
        None => format!("{PREFIX}{campaign}{SUFFIX}"),
    }
}

pub fn parse_frontier_uri(uri: &str) -> Result<(String, Option<PathBuf>)> {
    let (base, query) = match uri.split_once('?') {
        Some((base, query)) => (base, Some(query)),
        None => (uri, None),
    };
    let name = base
        .strip_prefix(PREFIX)
        .and_then(|rest| rest.strip_suffix(SUFFIX));
    let Some(campaign) = name.filter(|name| validate_campaign_name(name).is_ok()) else {
        return Err(coded(&UNKNOWN_RESOURCE, "unknown resource").ctx("uri", uri));
    };
    let repo = match query {
        None => None,
        Some(q) => {
            let Some(raw) = q.strip_prefix("repo=") else {
                return Err(coded(&UNKNOWN_RESOURCE, "unknown resource").ctx("uri", uri));
            };
            if raw.is_empty() || raw.contains('&') {
                return Err(coded(&UNKNOWN_RESOURCE, "unknown resource").ctx("uri", uri));
            }
            let decoded = percent_decode(raw)
                .ok_or_else(|| coded(&UNKNOWN_RESOURCE, "unknown resource").ctx("uri", uri))?;
            Some(PathBuf::from(decoded))
        }
    };
    Ok((campaign.to_string(), repo))
}

pub fn file_uri_to_path(uri: &str) -> Option<PathBuf> {
    let rest = uri.strip_prefix("file://")?;
    let path_part = rest.strip_prefix("localhost").unwrap_or(rest);
    let decoded = percent_decode(path_part)?;
    if cfg!(windows) && decoded.starts_with('/') && decoded.as_bytes().get(2) == Some(&b':') {
        return Some(PathBuf::from(&decoded[1..]));
    }
    Some(PathBuf::from(decoded))
}

pub fn percent_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for byte in input.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(byte as char);
        } else {
            out.push('%');
            out.push(hex_digit(byte >> 4));
            out.push(hex_digit(byte & 0x0f));
        }
    }
    out
}

pub fn percent_decode(input: &str) -> Option<String> {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            if i + 2 >= bytes.len() {
                return None;
            }
            let hi = from_hex(bytes[i + 1])?;
            let lo = from_hex(bytes[i + 2])?;
            out.push((hi << 4) | lo);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

fn hex_digit(nibble: u8) -> char {
    match nibble {
        0..=9 => (b'0' + nibble) as char,
        10..=15 => (b'A' + (nibble - 10)) as char,
        _ => '0',
    }
}

fn from_hex(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_frontier_uri_with_and_without_repo() {
        let plain = format_frontier_uri("engine", None);
        assert_eq!(plain, "parabok://campaign/engine/frontier");
        assert_eq!(parse_frontier_uri(&plain).unwrap(), ("engine".into(), None));

        let repo = Path::new("/tmp/my project/repo");
        let scoped = format_frontier_uri("engine", Some(repo));
        assert!(
            scoped.contains("?repo=%2Ftmp%2Fmy%20project%2Frepo"),
            "{scoped}"
        );
        assert_eq!(
            parse_frontier_uri(&scoped).unwrap(),
            ("engine".into(), Some(repo.to_path_buf()))
        );
    }

    #[test]
    fn converts_file_uris_with_spaces() {
        let path = file_uri_to_path("file:///tmp/my%20workspace/app").unwrap();
        assert_eq!(path, PathBuf::from("/tmp/my workspace/app"));
        assert!(file_uri_to_path("https://example.com").is_none());
    }
}

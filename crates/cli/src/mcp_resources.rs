// The frontier of each campaign as a subscribable MCP resource.
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, SystemTime};

use parabok_domain::{INVALID_ARGUMENTS, Result, UNKNOWN_RESOURCE, coded};
use serde_json::{Value, json};

use crate::mcp_roots::{Roots, format_frontier_uri, parse_frontier_uri};
use crate::mcp_tools;

const CONTRACT_URI: &str = "parabok://contract";
const CONTRACT_PREFIX: &str = "parabok://contract/";
const TICK: Duration = Duration::from_millis(500);

/// What the server tells the client: one JSON-RPC message.
pub type Notify = Arc<dyn Fn(&Value) + Send + Sync>;

/// The subscribed URIs, each with the frontier as the client last knew it.
#[derive(Default)]
pub struct Watch {
    seen: Mutex<BTreeMap<String, Value>>,
    closed: AtomicBool,
}

impl Watch {
    fn seen(&self) -> MutexGuard<'_, BTreeMap<String, Value>> {
        self.seen
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub fn close(&self) {
        self.closed.store(true, Ordering::Relaxed);
        self.seen().clear();
    }

    pub fn is_closed(&self) -> bool {
        self.closed.load(Ordering::Relaxed)
    }
}

pub fn uri_param(message: &Value) -> Result<&str> {
    message
        .pointer("/params/uri")
        .and_then(Value::as_str)
        .ok_or_else(|| coded(&INVALID_ARGUMENTS, "resource uri is missing").ctx("field", "uri"))
}

pub fn templates() -> Value {
    json!({
        "resourceTemplates": [
            {
                "uriTemplate": "parabok://contract/{part}",
                "name": "Parabok contract section",
                "description": "One section of the canonical Parabok contract: indice, objetivo, recursos, como-usar, boas-praticas, exemplos, mau-uso, or trade-offs.",
                "mimeType": "text/markdown",
            },
            {
                "uriTemplate": "parabok://campaign/{campaign}/frontier",
                "name": "campaign frontier",
                "description": "The hypotheses no measured hypothesis beats in one campaign, with their numbers.",
                "mimeType": "application/json",
            },
            {
                "uriTemplate": "parabok://campaign/{campaign}/frontier?repo={repo}",
                "name": "repo-scoped campaign frontier",
                "description": "The frontier of one campaign inside a specific URL-encoded Parabok repository path.",
                "mimeType": "application/json",
            },
        ]
    })
}

/// The contract resource, plus one resource per campaign across visible repositories.
pub fn list(roots: &Roots) -> Result<Value> {
    let mut resources = vec![json!({
        "uri": CONTRACT_URI,
        "name": "Parabok operational contract",
        "description": "Canonical Parabok contract for agents in this computer's language. Read parabok://contract/<part> (indice, objetivo, recursos, como-usar, boas-praticas, exemplos, mau-uso, trade-offs) for a single section.",
        "mimeType": "text/markdown",
    })];
    for (repo, qualify) in roots.list_repos()? {
        let args = json!({ "repo": repo.display().to_string() });
        let Ok(listed) = outcome("campaign_list", &args, "parabok://campaign") else {
            continue;
        };
        let names = listed.pointer("/campaigns").and_then(Value::as_array);
        let uri_repo = qualify.then_some(repo.as_path());
        resources.extend(
            names
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(|name| {
                    json!({
                        "uri": format_frontier_uri(name, uri_repo),
                        "name": format!("frontier of {name}"),
                        "description": "The hypotheses no measured hypothesis beats, with their numbers. Subscribe to be told when it changes; read it again to get the truth.",
                        "mimeType": "application/json",
                    })
                }),
        );
    }
    Ok(json!({ "resources": resources }))
}

fn contract_text(uri: &str) -> Result<Option<String>> {
    if uri == CONTRACT_URI {
        let (_, text) = crate::assistant::document(None)?;
        return Ok(Some(text));
    }
    if let Some(part) = uri.strip_prefix(CONTRACT_PREFIX) {
        if crate::assistant::NAMES.contains(&part) {
            return Ok(Some(crate::assistant::part_text(part).to_string()));
        }
        return Err(coded(&UNKNOWN_RESOURCE, "unknown contract section")
            .ctx("uri", uri)
            .ctx("valid", crate::assistant::NAMES.join(" ")));
    }
    Ok(None)
}

pub fn read(roots: &Roots, uri: &str) -> Result<Value> {
    if let Some(text) = contract_text(uri)? {
        return Ok(json!({
            "contents": [{"uri": uri, "mimeType": "text/markdown", "text": text}]
        }));
    }
    let frontier = frontier_of(roots, uri)?;
    Ok(json!({
        "contents": [{"uri": uri, "mimeType": "application/json", "text": frontier.to_string()}]
    }))
}

pub fn subscribe(watch: &Watch, roots: &Roots, uri: &str) -> Result<Value> {
    if contract_text(uri)?.is_some() {
        return Ok(json!({}));
    }
    let frontier = frontier_of(roots, uri)?;
    watch.seen().insert(uri.to_string(), frontier);
    Ok(json!({}))
}

pub fn unsubscribe(watch: &Watch, uri: &str) -> Value {
    watch.seen().remove(uri);
    json!({})
}

fn frontier_of(roots: &Roots, uri: &str) -> Result<Value> {
    let (campaign, explicit_repo) = parse_frontier_uri(uri)?;
    let mut args = json!({"campaign": campaign});
    if let Some(repo) = roots.resolve_repo(explicit_repo.as_deref()) {
        args["repo"] = json!(repo.display().to_string());
    }
    outcome("frontier", &args, uri)
}

/// A tool result as data. A failed call becomes `unknown_resource` with the cause attached.
fn outcome(tool: &str, arguments: &Value, uri: &str) -> Result<Value> {
    let done = mcp_tools::call(tool, arguments)?;
    match (done.failed, done.structured) {
        (false, Some(value)) => Ok(value),
        _ => Err(coded(&UNKNOWN_RESOURCE, "the resource cannot be read")
            .ctx("uri", uri)
            .ctx("cause", done.text)),
    }
}

/// Every file of one store folder, by name, size and time; the reader's lock file is left out.
fn signature_of(repo: &Path) -> Option<Vec<(String, u64, SystemTime)>> {
    let mut files: Vec<_> = fs::read_dir(repo.join(".parabok"))
        .ok()?
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            let meta = entry.metadata().ok()?;
            let time = meta.modified().ok()?;
            (!name.ends_with("-shm")).then_some((name, meta.len(), time))
        })
        .collect();
    files.sort();
    Some(files)
}

/// Polls each subscribed repository twice a second and notifies only when its frontier changed.
pub fn watch(watch: Arc<Watch>, roots: Arc<Roots>, notify: Notify) {
    std::thread::spawn(move || {
        let mut last: BTreeMap<PathBuf, Vec<(String, u64, SystemTime)>> = BTreeMap::new();
        loop {
            std::thread::sleep(TICK);
            if watch.is_closed() {
                break;
            }
            let uris: Vec<String> = watch.seen().keys().cloned().collect();
            if uris.is_empty() {
                continue;
            }
            let mut by_repo: BTreeMap<PathBuf, Vec<String>> = BTreeMap::new();
            for uri in uris {
                let Ok((_, explicit)) = parse_frontier_uri(&uri) else {
                    continue;
                };
                if let Some(repo) = roots.resolve_repo(explicit.as_deref()) {
                    by_repo.entry(repo).or_default().push(uri);
                }
            }
            for (repo, repo_uris) in by_repo {
                let Some(now) = signature_of(&repo) else {
                    continue;
                };
                if last.get(&repo) == Some(&now) {
                    continue;
                }
                for uri in repo_uris {
                    let Ok(frontier) = frontier_of(&roots, &uri) else {
                        continue;
                    };
                    let changed = {
                        let mut seen = watch.seen();
                        match seen.get_mut(&uri) {
                            Some(known) if *known != frontier => {
                                *known = frontier;
                                true
                            }
                            _ => false,
                        }
                    };
                    if changed {
                        notify(&json!({
                            "jsonrpc": "2.0",
                            "method": "notifications/resources/updated",
                            "params": {"uri": uri}
                        }));
                    }
                }
                last.insert(repo, now);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_uri_names_one_valid_campaign() {
        assert_eq!(
            parse_frontier_uri(&format_frontier_uri("engine", None))
                .unwrap()
                .0,
            "engine"
        );
        for bad in [
            "parabok://campaign//frontier",
            "parabok://campaign/a b/frontier",
            "parabok://campaign/engine",
            "parabok://other/engine/frontier",
        ] {
            let err = parse_frontier_uri(bad).unwrap_err();
            assert_eq!(
                err.code(),
                parabok_domain::ErrorCode::UnknownResource,
                "{bad}"
            );
        }
    }
}

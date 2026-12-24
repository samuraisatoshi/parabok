// The frontier of each campaign as a subscribable MCP resource: obsidian-vault/12-Scope-Docs/CD-PRBK-18-aviso-de-fronteira.md
use std::collections::BTreeMap;
use std::fs;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, SystemTime};

use parabok_domain::{
    ErrorCode, INVALID_ARGUMENTS, Result, UNKNOWN_RESOURCE, coded, validate_campaign_name,
};
use serde_json::{Value, json};

use crate::mcp_tools;

const PREFIX: &str = "parabok://campaign/";
const SUFFIX: &str = "/frontier";
const CONTRACT_URI: &str = "parabok://contract";
const CONTRACT_PREFIX: &str = "parabok://contract/";
const TICK: Duration = Duration::from_millis(500);

/// What the server tells the client: one JSON-RPC message.
pub type Notify = Arc<dyn Fn(&Value) + Send + Sync>;

/// The subscribed URIs, each with the frontier as the client last knew it.
#[derive(Default)]
pub struct Watch {
    seen: Mutex<BTreeMap<String, Value>>,
}

impl Watch {
    fn seen(&self) -> MutexGuard<'_, BTreeMap<String, Value>> {
        self.seen
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

pub fn uri_of(campaign: &str) -> String {
    format!("{PREFIX}{campaign}{SUFFIX}")
}

fn campaign_of(uri: &str) -> Result<&str> {
    let name = uri
        .strip_prefix(PREFIX)
        .and_then(|rest| rest.strip_suffix(SUFFIX));
    match name {
        Some(name) if validate_campaign_name(name).is_ok() => Ok(name),
        _ => Err(coded(&UNKNOWN_RESOURCE, "unknown resource").ctx("uri", uri)),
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
        ]
    })
}

/// The contract resource, plus one resource per campaign of the repository in this folder.
pub fn list() -> Result<Value> {
    let mut resources = vec![json!({
        "uri": CONTRACT_URI,
        "name": "Parabok operational contract",
        "description": "Canonical Parabok contract for agents in this computer's language. Read parabok://contract/<part> (indice, objetivo, recursos, como-usar, boas-praticas, exemplos, mau-uso, trade-offs) for a single section.",
        "mimeType": "text/markdown",
    })];
    if let Err(err) = parabok_store::find_repo(std::path::Path::new(".")) {
        if err.code() == ErrorCode::RepoNotFound {
            return Ok(json!({ "resources": resources }));
        }
        return Err(err);
    }
    let listed = outcome("campaign_list", &json!({}), "parabok://campaign")?;
    let names = listed.pointer("/campaigns").and_then(Value::as_array);
    resources.extend(
        names
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(|name| {
                json!({
                    "uri": uri_of(name),
                    "name": format!("frontier of {name}"),
                    "description": "The hypotheses no measured hypothesis beats, with their numbers. Subscribe to be told when it changes; read it again to get the truth.",
                    "mimeType": "application/json",
                })
            }),
    );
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

pub fn read(uri: &str) -> Result<Value> {
    if let Some(text) = contract_text(uri)? {
        return Ok(json!({
            "contents": [{"uri": uri, "mimeType": "text/markdown", "text": text}]
        }));
    }
    let frontier = frontier_of(uri)?;
    Ok(json!({
        "contents": [{"uri": uri, "mimeType": "application/json", "text": frontier.to_string()}]
    }))
}

pub fn subscribe(watch: &Watch, uri: &str) -> Result<Value> {
    if contract_text(uri)?.is_some() {
        return Ok(json!({}));
    }
    let frontier = frontier_of(uri)?;
    watch.seen().insert(uri.to_string(), frontier);
    Ok(json!({}))
}

pub fn unsubscribe(watch: &Watch, uri: &str) -> Value {
    watch.seen().remove(uri);
    json!({})
}

fn frontier_of(uri: &str) -> Result<Value> {
    let campaign = campaign_of(uri)?;
    outcome("frontier", &json!({"campaign": campaign}), uri)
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

/// Every file of the store folder, by name, size and time; the reader's lock file is left out.
fn signature() -> Option<Vec<(String, u64, SystemTime)>> {
    let repo = parabok_store::find_repo(std::path::Path::new(".")).ok()?;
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

/// Looks at the store folder twice a second. A frontier is read again only when a file changed,
/// and a notification goes out only when that frontier differs from the one the client last saw.
pub fn watch(watch: Arc<Watch>, notify: Notify) {
    std::thread::spawn(move || {
        let mut last = None;
        loop {
            std::thread::sleep(TICK);
            if watch.seen().is_empty() {
                continue;
            }
            let now = signature();
            if now == last {
                continue;
            }
            let uris: Vec<String> = watch.seen().keys().cloned().collect();
            for uri in uris {
                let Ok(frontier) = frontier_of(&uri) else {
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
            last = now;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_uri_names_one_valid_campaign() {
        assert_eq!(campaign_of(&uri_of("engine")).unwrap(), "engine");
        for bad in [
            "parabok://campaign//frontier",
            "parabok://campaign/a b/frontier",
            "parabok://campaign/engine",
            "parabok://other/engine/frontier",
        ] {
            let err = campaign_of(bad).unwrap_err();
            assert_eq!(err.code(), parabok_domain::ErrorCode::UnknownResource, "{bad}");
        }
    }
}

// Writes the MCP entry of one or all supported runners into a project.
use std::fs;
use std::path::{Path, PathBuf};

use parabok_domain::{CONFLICT, INVALID_INPUT, IO_FAILURE, NOT_FOUND, Result, coded};
use serde_json::{Map, Value, json};

use crate::args::{Runner, Transport};

mod smoke;
mod toml_merge;

const SIX_RUNNERS: [Runner; 6] = [
    Runner::ClaudeCode,
    Runner::Opencode,
    Runner::Antigravity,
    Runner::Cursor,
    Runner::Grok,
    Runner::Codex,
];

pub struct Options<'a> {
    pub dir: &'a Path,
    pub command: &'a str,
    pub transport: Transport,
    pub url: &'a str,
    pub dry_run: bool,
}

pub enum Output {
    One(Done),
    All {
        wrote: bool,
        transport: Transport,
        runners: Vec<Done>,
    },
}

pub struct Done {
    pub runner: Runner,
    pub transport: Transport,
    pub path: PathBuf,
    pub wrote: bool,
    pub tools: usize,
    pub entry: Value,
    pub content: Value,
}

fn runner_name(runner: Runner) -> &'static str {
    match runner {
        Runner::ClaudeCode => "claude-code",
        Runner::Opencode => "opencode",
        Runner::Antigravity => "antigravity",
        Runner::Cursor => "cursor",
        Runner::Grok => "grok",
        Runner::Codex => "codex",
        Runner::All => "all",
    }
}

fn transport_name(transport: Transport) -> &'static str {
    match transport {
        Transport::Stdio => "stdio",
        Transport::Http => "http",
    }
}

/// The project file and the JSON path of the entry, per JSON-configured runner.
fn json_target(runner: Runner) -> (&'static str, &'static [&'static str]) {
    match runner {
        Runner::ClaudeCode => (".mcp.json", &["mcpServers", "parabok"]),
        Runner::Antigravity => (
            ".agents/plugins/parabok/mcp_config.json",
            &["mcpServers", "parabok"],
        ),
        Runner::Opencode => ("opencode.json", &["mcp", "parabok"]),
        Runner::Cursor => (".cursor/mcp.json", &["mcpServers", "parabok"]),
        Runner::Grok => (".grok/mcp.json", &["mcpServers", "parabok"]),
        Runner::Codex | Runner::All => unreachable!("handled separately"),
    }
}

fn json_entry(runner: Runner, opts: &Options<'_>) -> Value {
    match (runner, opts.transport) {
        (Runner::ClaudeCode, Transport::Stdio) => {
            json!({"type": "stdio", "command": opts.command, "args": ["mcp"]})
        }
        (Runner::ClaudeCode | Runner::Cursor | Runner::Grok, Transport::Http) => {
            json!({"type": "http", "url": opts.url})
        }
        (Runner::Antigravity | Runner::Cursor | Runner::Grok, Transport::Stdio) => {
            json!({"command": opts.command, "args": ["mcp"]})
        }
        (Runner::Antigravity, Transport::Http) => json!({"serverUrl": opts.url}),
        (Runner::Opencode, Transport::Stdio) => {
            json!({"type": "local", "command": [opts.command, "mcp"]})
        }
        (Runner::Opencode, Transport::Http) => {
            json!({"type": "remote", "url": opts.url, "enabled": true})
        }
        (Runner::Codex | Runner::All, _) => unreachable!("handled separately"),
    }
}

pub fn run(runner: Runner, opts: &Options<'_>) -> Result<Output> {
    if !opts.dir.is_dir() {
        return Err(coded(&NOT_FOUND, "the project folder does not exist")
            .ctx("dir", opts.dir.display().to_string()));
    }
    if opts.transport == Transport::Http {
        validate_url(opts.url)?;
    }
    if runner == Runner::All {
        let tools = verify_stdio(opts)?;
        let mut runners = Vec::with_capacity(SIX_RUNNERS.len());
        for each in SIX_RUNNERS {
            runners.push(run_one(each, opts, Some(tools))?);
        }
        return Ok(Output::All {
            wrote: !opts.dry_run,
            transport: opts.transport,
            runners,
        });
    }
    Ok(Output::One(run_one(runner, opts, None)?))
}

fn run_one(runner: Runner, opts: &Options<'_>, verified_tools: Option<usize>) -> Result<Done> {
    if runner == Runner::Codex {
        return run_codex(opts, verified_tools);
    }
    let (file, path_in_json) = json_target(runner);
    let path = opts.dir.join(file);
    let entry = json_entry(runner, opts);
    let content = merged_json(runner, &path, path_in_json, &entry)?;
    let tools = match verified_tools {
        Some(n) => n,
        None => verify_stdio(opts)?,
    };
    if !opts.dry_run {
        eprintln!(
            "parabok setup: writing {}\n{}",
            path.display(),
            serde_json::to_string_pretty(&content).unwrap_or_default()
        );
        write_json(&path, &content)?;
        if runner == Runner::Antigravity {
            let manifest = opts.dir.join(".agents/plugins/parabok/plugin.json");
            if !manifest.exists() {
                write_json(&manifest, &json!({"name": "parabok"}))?;
            }
        }
    }
    Ok(Done {
        runner,
        transport: opts.transport,
        path,
        wrote: !opts.dry_run,
        tools,
        entry,
        content,
    })
}

fn run_codex(opts: &Options<'_>, verified_tools: Option<usize>) -> Result<Done> {
    let path = opts.dir.join(".codex/config.toml");
    let (block, entry) = match opts.transport {
        Transport::Stdio => (
            toml_merge::render_stdio(opts.command),
            json!({"command": opts.command, "args": ["mcp"]}),
        ),
        Transport::Http => (toml_merge::render_http(opts.url), json!({"url": opts.url})),
    };
    let merged = toml_merge::merge_file(&path, &block)?;
    let tools = match verified_tools {
        Some(n) => n,
        None => verify_stdio(opts)?,
    };
    if !opts.dry_run {
        eprintln!("parabok setup: writing {}\n{merged}", path.display());
        write_text(&path, &merged, "toml.parabok-new")?;
    }
    Ok(Done {
        runner: Runner::Codex,
        transport: opts.transport,
        path,
        wrote: !opts.dry_run,
        tools,
        entry,
        content: Value::String(merged),
    })
}

fn verify_stdio(opts: &Options<'_>) -> Result<usize> {
    if opts.transport == Transport::Http {
        return Ok(crate::mcp_tools::names().len());
    }
    smoke::check(opts.command, &["mcp".to_string()], opts.dir)
}

fn validate_url(url: &str) -> Result<()> {
    let rest = url
        .strip_prefix("http://")
        .or_else(|| url.strip_prefix("https://"));
    match rest {
        Some(rest) if !rest.is_empty() && !rest.chars().any(char::is_whitespace) => Ok(()),
        _ => Err(coded(
            &INVALID_INPUT,
            "HTTP MCP URL must start with http:// or https://",
        )
        .ctx("url", url)),
    }
}

/// The file as it will be: every key it had, plus the `parabok` entry.
fn merged_json(runner: Runner, path: &Path, at: &[&str], entry: &Value) -> Result<Value> {
    let mut root = read_json(path)?;
    if runner == Runner::Opencode {
        refuse_nested_servers_shape(path, &root)?;
        if root.as_object().is_some_and(Map::is_empty) {
            root["$schema"] = json!("https://opencode.ai/config.json");
        }
    }
    let mut node = &mut root;
    for key in &at[..at.len() - 1] {
        let map = node.as_object_mut().expect("checked below");
        let next = map.entry(*key).or_insert_with(|| json!({}));
        if !next.is_object() {
            return Err(shape(path, key));
        }
        node = next;
    }
    node.as_object_mut()
        .expect("checked above")
        .insert(at[at.len() - 1].to_string(), entry.clone());
    Ok(root)
}

fn read_json(path: &Path) -> Result<Value> {
    if !path.exists() {
        return Ok(json!({}));
    }
    let bytes = fs::read(path).map_err(|err| {
        coded(&IO_FAILURE, err.to_string())
            .ctx("op", "read config")
            .ctx("path", path.display().to_string())
    })?;
    let value: Value = serde_json::from_slice(&bytes).map_err(|err| {
        coded(
            &INVALID_INPUT,
            format!("the config is not plain JSON: {err}"),
        )
        .ctx("path", path.display().to_string())
        .ctx(
            "fix",
            "remove comments and trailing commas, or add the entry by hand",
        )
    })?;
    if value.is_object() {
        Ok(value)
    } else {
        Err(shape(path, "(root)"))
    }
}

fn shape(path: &Path, key: &str) -> parabok_domain::Error {
    coded(
        &CONFLICT,
        "the config has a value of the wrong type; nothing was written",
    )
    .ctx("path", path.display().to_string())
    .ctx("key", key)
}

/// OpenCode keeps MCP servers directly under `mcp.<name>`, not under `mcp.servers`.
fn refuse_nested_servers_shape(path: &Path, root: &Value) -> Result<()> {
    let nested = root["mcp"]["servers"]
        .as_object()
        .is_some_and(|servers| servers.get("type").is_none());
    if nested {
        return Err(coded(
            &CONFLICT,
            "the config nests servers under mcp.servers; OpenCode expects entries directly under mcp.<name>; nothing was written",
        )
        .ctx("path", path.display().to_string())
        .ctx(
            "fix",
            "move the server entries directly under mcp, then run setup again",
        ));
    }
    Ok(())
}

fn write_json(path: &Path, content: &Value) -> Result<()> {
    let mut text = serde_json::to_string_pretty(content)
        .map_err(|err| coded(&IO_FAILURE, err.to_string()).ctx("op", "render config"))?;
    text.push('\n');
    write_text(path, &text, "json.parabok-new")
}

fn write_text(path: &Path, text: &str, ext: &str) -> Result<()> {
    let io = |err: std::io::Error, op: &str| {
        coded(&IO_FAILURE, err.to_string())
            .ctx("op", op)
            .ctx("path", path.display().to_string())
    };
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|err| io(err, "create folder"))?;
    }
    let staged = path.with_extension(ext);
    fs::write(&staged, text).map_err(|err| io(err, "write config"))?;
    fs::rename(&staged, path).map_err(|err| io(err, "replace config"))
}

fn render_one(done: &Done) -> (Value, String) {
    let path = done.path.display().to_string();
    let value = json!({
        "runner": runner_name(done.runner),
        "transport": transport_name(done.transport),
        "path": path,
        "wrote": done.wrote,
        "tools": done.tools,
        "prompt": "research_loop",
        "entry": done.entry,
        "content": done.content,
    });
    let verb = if done.wrote { "wrote" } else { "would write" };
    let text = format!(
        "{verb} {path}: {} tools and the prompt research_loop answer",
        done.tools
    );
    (value, text)
}

pub fn render(output: &Output) -> (Value, String) {
    match output {
        Output::One(done) => render_one(done),
        Output::All {
            wrote,
            transport,
            runners,
        } => {
            let mut values = Vec::with_capacity(runners.len());
            let mut lines = Vec::with_capacity(runners.len());
            for done in runners {
                let (val, line) = render_one(done);
                values.push(val);
                lines.push(line);
            }
            (
                json!({
                    "wrote": wrote,
                    "transport": transport_name(*transport),
                    "runners": values,
                }),
                lines.join("\n"),
            )
        }
    }
}

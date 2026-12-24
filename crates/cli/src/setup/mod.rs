// Writes the MCP entry of one runner into a project: obsidian-vault/12-Scope-Docs/CD-PRBK-21-setup-por-runner.md
use std::fs;
use std::path::{Path, PathBuf};

use parabok_domain::{CONFLICT, INVALID_INPUT, IO_FAILURE, NOT_FOUND, Result, coded};
use serde_json::{Map, Value, json};

use crate::args::Runner;

mod smoke;

pub struct Plan {
    pub path: PathBuf,
    pub content: Value,
    pub entry: Value,
}

pub struct Done {
    pub plan: Plan,
    pub wrote: bool,
    pub tools: usize,
}

/// The project file and the JSON path of the entry, per runner.
fn target(runner: Runner) -> (&'static str, &'static [&'static str]) {
    match runner {
        Runner::ClaudeCode => (".mcp.json", &["mcpServers", "parabok"]),
        Runner::Antigravity => (".agents/plugins/parabok/mcp_config.json", &["mcpServers", "parabok"]),
        Runner::Opencode => ("opencode.json", &["mcp", "parabok"]),
    }
}

fn entry(runner: Runner, command: &str) -> Value {
    match runner {
        Runner::ClaudeCode => json!({"type": "stdio", "command": command, "args": ["mcp"]}),
        Runner::Antigravity => json!({"command": command, "args": ["mcp"]}),
        Runner::Opencode => json!({"type": "local", "command": [command, "mcp"]}),
    }
}

/// The program and arguments the runner will start, read back from the entry.
fn launch(entry: &Value) -> Result<(String, Vec<String>)> {
    let strings = |value: &Value| -> Vec<String> {
        let items = value.as_array().into_iter().flatten();
        items
            .filter_map(|item| item.as_str().map(str::to_string))
            .collect()
    };
    let words = match &entry["command"] {
        Value::String(command) => [vec![command.clone()], strings(&entry["args"])].concat(),
        other => strings(other),
    };
    let mut words = words.into_iter();
    let program = words
        .next()
        .ok_or_else(|| coded(&INVALID_INPUT, "the entry has no command"))?;
    Ok((program, words.collect()))
}

pub fn run(runner: Runner, dir: &Path, command: &str, dry_run: bool) -> Result<Done> {
    let (file, path_in_json) = target(runner);
    let path = dir.join(file);
    let entry = entry(runner, command);
    let content = merged(runner, &path, path_in_json, &entry)?;
    let plan = Plan {
        path,
        content,
        entry,
    };
    let (program, args) = launch(&plan.entry)?;
    if !dir.is_dir() {
        return Err(coded(&NOT_FOUND, "the project folder does not exist")
            .ctx("dir", dir.display().to_string()));
    }
    let tools = smoke::check(&program, &args, dir)?;
    if !dry_run {
        eprintln!(
            "parabok setup: writing {}\n{}",
            plan.path.display(),
            serde_json::to_string_pretty(&plan.content).unwrap_or_default()
        );
        write(&plan.path, &plan.content)?;
        if runner == Runner::Antigravity {
            let manifest = dir.join(".agents/plugins/parabok/plugin.json");
            if !manifest.exists() {
                write(&manifest, &json!({"name": "parabok"}))?;
            }
        }
    }
    Ok(Done {
        plan,
        wrote: !dry_run,
        tools,
    })
}

/// The file as it will be: every key it had, plus the `parabok` entry.
fn merged(runner: Runner, path: &Path, at: &[&str], entry: &Value) -> Result<Value> {
    let mut root = read(path)?;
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

fn read(path: &Path) -> Result<Value> {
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

fn write(path: &Path, content: &Value) -> Result<()> {
    let io = |err: std::io::Error, op: &str| {
        coded(&IO_FAILURE, err.to_string())
            .ctx("op", op)
            .ctx("path", path.display().to_string())
    };
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|err| io(err, "create folder"))?;
    }
    let mut text = serde_json::to_string_pretty(content)
        .map_err(|err| coded(&IO_FAILURE, err.to_string()).ctx("op", "render config"))?;
    text.push('\n');
    let staged = path.with_extension("json.parabok-new");
    fs::write(&staged, text).map_err(|err| io(err, "write config"))?;
    fs::rename(&staged, path).map_err(|err| io(err, "replace config"))
}

pub fn render(done: &Done) -> (Value, String) {
    let path = done.plan.path.display().to_string();
    let value = json!({
        "path": path,
        "wrote": done.wrote,
        "tools": done.tools,
        "prompt": "research_loop",
        "entry": done.plan.entry,
        "content": done.plan.content,
    });
    let verb = if done.wrote { "wrote" } else { "would write" };
    let text = format!(
        "{verb} {path}: {} tools and the prompt research_loop answer",
        done.tools
    );
    (value, text)
}

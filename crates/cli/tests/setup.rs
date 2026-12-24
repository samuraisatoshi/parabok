// `parabok setup` writes a runner config and proves it works: obsidian-vault/12-Scope-Docs/CD-PRBK-21-setup-por-runner.md
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use serde_json::{Value, json};

const RUNNERS: [(&str, &str); 3] = [
    ("claude-code", ".mcp.json"),
    ("antigravity", ".agents/plugins/parabok/mcp_config.json"),
    ("opencode", "opencode.json"),
];

fn project(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/parabok-tests/setup")
        .join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn setup(dir: &Path, runner: &str, extra: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_parabok"))
        .args(["setup", runner, "--dir"])
        .arg(dir)
        .args(["--command", env!("CARGO_BIN_EXE_parabok")])
        .args(extra)
        .output()
        .unwrap()
}

fn stdout(out: &Output) -> Value {
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout).unwrap()
}

fn error(out: &Output) -> Value {
    assert!(
        !out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
    serde_json::from_slice(&out.stderr).unwrap()
}

fn read(path: &Path) -> Value {
    serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
}

/// What each runner would start, read from the file it reads.
fn launched(runner: &str, file: &Value) -> Vec<String> {
    let entry = match runner {
        "opencode" => &file["mcp"]["parabok"],
        _ => &file["mcpServers"]["parabok"],
    };
    let words = |value: &Value| -> Vec<String> {
        value
            .as_array()
            .into_iter()
            .flatten()
            .map(|word| word.as_str().unwrap().to_string())
            .collect()
    };
    match &entry["command"] {
        Value::String(command) => [vec![command.clone()], words(&entry["args"])].concat(),
        other => words(other),
    }
}

/// An independent handshake against the command written in the file.
fn tools_of(words: &[String]) -> Vec<String> {
    let mut child = Command::new(&words[0])
        .args(&words[1..])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = BufReader::new(child.stdout.take().unwrap());
    let mut ask = |id: i64, method: &str| -> Value {
        let body = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": {}});
        writeln!(stdin, "{body}").unwrap();
        let mut line = String::new();
        stdout.read_line(&mut line).unwrap();
        serde_json::from_str(line.trim()).unwrap()
    };
    ask(1, "initialize");
    let listed = ask(2, "tools/list");
    let _ = child.kill();
    let _ = child.wait();
    listed["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|tool| tool["name"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn each_runner_gets_a_config_that_starts_a_server_with_the_tools() {
    for (runner, file) in RUNNERS {
        let dir = project(&format!("write-{runner}"));
        let result = stdout(&setup(&dir, runner, &[]));
        assert_eq!(result["wrote"], true, "{runner}");
        assert_eq!(result["prompt"], "research_loop");
        assert!(result["tools"].as_u64().unwrap() >= 20, "{result}");
        let written = read(&dir.join(file));
        let tools = tools_of(&launched(runner, &written));
        assert!(
            tools.iter().any(|name| name == "context"),
            "{runner}: {tools:?}"
        );
        assert!(!tools.iter().any(|name| name == "setup"), "{runner}");
        assert_eq!(result["content"], written, "{runner}");
    }
}

#[test]
fn the_runner_shapes_are_the_ones_each_runner_documents() {
    let claude = project("shape-claude");
    stdout(&setup(&claude, "claude-code", &[]));
    let entry = &read(&claude.join(".mcp.json"))["mcpServers"]["parabok"];
    assert_eq!(
        (&entry["type"], &entry["args"]),
        (&json!("stdio"), &json!(["mcp"]))
    );

    let agy = project("shape-agy");
    stdout(&setup(&agy, "antigravity", &[]));
    let entry = &read(&agy.join(".agents/plugins/parabok/mcp_config.json"))["mcpServers"]["parabok"];
    assert_eq!(entry["args"], json!(["mcp"]));
    assert!(entry["type"].is_null());
    assert_eq!(
        read(&agy.join(".agents/plugins/parabok/plugin.json")),
        json!({"name": "parabok"})
    );

    let opencode = project("shape-opencode");
    stdout(&setup(&opencode, "opencode", &[]));
    let file = read(&opencode.join("opencode.json"));
    assert_eq!(file["$schema"], "https://opencode.ai/config.json");
    let entry = &file["mcp"]["parabok"];
    assert_eq!(entry["type"], "local");
    assert_eq!(entry["command"][1], "mcp");
}

#[test]
fn other_entries_and_keys_survive_and_a_second_run_changes_nothing() {
    let before = json!({
        "mcpServers": {"other": {"command": "other-server", "args": ["--x"]}},
        "theme": "dark"
    });
    let dir = project("preserve");
    fs::write(dir.join(".mcp.json"), before.to_string()).unwrap();
    stdout(&setup(&dir, "claude-code", &[]));
    let first = fs::read_to_string(dir.join(".mcp.json")).unwrap();
    let file: Value = serde_json::from_str(&first).unwrap();
    assert_eq!(file["mcpServers"]["other"], before["mcpServers"]["other"]);
    assert_eq!(file["theme"], "dark");
    assert!(file["mcpServers"]["parabok"].is_object());
    stdout(&setup(&dir, "claude-code", &[]));
    assert_eq!(fs::read_to_string(dir.join(".mcp.json")).unwrap(), first);

    let dir = project("preserve-opencode");
    let before = json!({"model": "x", "mcp": {"keep": {"type": "local", "command": ["k"]}}});
    fs::write(dir.join("opencode.json"), before.to_string()).unwrap();
    stdout(&setup(&dir, "opencode", &[]));
    let file = read(&dir.join("opencode.json"));
    assert_eq!(file["mcp"]["keep"], before["mcp"]["keep"]);
    assert!(file["mcp"]["parabok"].is_object());
    assert_eq!(file["model"], "x");
    assert!(file["$schema"].is_null());

    let agy = project("preserve-agy-plugin");
    let manifest_dir = agy.join(".agents/plugins/parabok");
    fs::create_dir_all(&manifest_dir).unwrap();
    let custom = json!({"name": "parabok", "author": "team"});
    fs::write(manifest_dir.join("plugin.json"), custom.to_string()).unwrap();
    stdout(&setup(&agy, "antigravity", &[]));
    assert_eq!(read(&manifest_dir.join("plugin.json")), custom);
}

#[test]
fn a_dry_run_checks_and_shows_but_writes_nothing() {
    let dir = project("dry");
    let result = stdout(&setup(&dir, "antigravity", &["--dry-run"]));
    assert_eq!(result["wrote"], false);
    assert!(result["content"]["mcpServers"]["parabok"].is_object());
    assert!(!dir.join(".agents").exists());
}

#[test]
fn a_file_that_cannot_be_merged_is_left_alone_with_a_coded_error() {
    let cases: [(&str, &str, &str, &str); 4] = [
        (
            "claude-code",
            ".mcp.json",
            "{ // comment\n}",
            "invalid_input",
        ),
        ("claude-code", ".mcp.json", "[1]", "conflict"),
        (
            "claude-code",
            ".mcp.json",
            "{\"mcpServers\": 3}",
            "conflict",
        ),
        (
            "opencode",
            "opencode.json",
            "{\"mcp\": {\"servers\": {\"old\": {\"type\": \"local\", \"command\": [\"x\"]}}}}",
            "conflict",
        ),
    ];
    for (n, (runner, file, text, code)) in cases.into_iter().enumerate() {
        let dir = project(&format!("refuse-{n}"));
        fs::write(dir.join(file), text).unwrap();
        let body = error(&setup(&dir, runner, &[]));
        assert_eq!(body["code"], code, "{body}");
        assert!(
            body["context"]["path"].as_str().unwrap().ends_with(file),
            "{body}"
        );
        assert_eq!(fs::read_to_string(dir.join(file)).unwrap(), text);
    }
}

#[test]
fn a_command_that_does_not_start_writes_nothing() {
    let dir = project("missing-command");
    let out = Command::new(env!("CARGO_BIN_EXE_parabok"))
        .args(["setup", "claude-code", "--dir"])
        .arg(&dir)
        .args(["--command", "/no/such/parabok"])
        .output()
        .unwrap();
    let body = error(&out);
    assert_eq!(body["code"], "io_failure", "{body}");
    assert!(
        body["context"]["fix"]
            .as_str()
            .unwrap()
            .contains("--command")
    );
    assert!(!dir.join(".mcp.json").exists());

    let not_mcp = Command::new(env!("CARGO_BIN_EXE_parabok"))
        .args(["setup", "claude-code", "--dir"])
        .arg(&dir)
        .args(["--command", "true"])
        .output()
        .unwrap();
    assert_ne!(error(&not_mcp)["code"], "internal");
    assert!(!dir.join(".mcp.json").exists());

    let body = error(&setup(&dir.join("nope"), "claude-code", &[]));
    assert_eq!(body["code"], "not_found", "{body}");
}

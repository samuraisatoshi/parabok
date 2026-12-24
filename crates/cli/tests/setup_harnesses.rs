// Contract tests for the 6 Ukar harnesses, HTTP transport, and `setup all`.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::{Value, json};

fn project(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/parabok-tests/setup-six")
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

fn ok_json(out: &Output) -> Value {
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout).unwrap()
}

#[test]
fn cursor_grok_and_codex_write_expected_stdio_configs_idempotently() {
    for (runner, file) in [("cursor", ".cursor/mcp.json"), ("grok", ".grok/mcp.json")] {
        let dir = project(&format!("stdio-{runner}"));
        let res = ok_json(&setup(&dir, runner, &[]));
        assert_eq!(res["wrote"], true, "{res}");
        assert_eq!(res["transport"], "stdio");
        assert!(res["tools"].as_u64().unwrap() >= 20);
        let written: Value =
            serde_json::from_str(&fs::read_to_string(dir.join(file)).unwrap()).unwrap();
        assert_eq!(written["mcpServers"]["parabok"]["args"], json!(["mcp"]));
        let first = fs::read_to_string(dir.join(file)).unwrap();
        ok_json(&setup(&dir, runner, &[]));
        assert_eq!(fs::read_to_string(dir.join(file)).unwrap(), first);
    }

    let codex_dir = project("stdio-codex");
    fs::create_dir_all(codex_dir.join(".codex")).unwrap();
    let ukar_block = "# BEGIN UKAR-MCP MANAGED\n[mcp_servers.\"ukar-code\"]\nurl = \"http://127.0.0.1:6583/mcp/code\"\n# END UKAR-MCP MANAGED\n";
    fs::write(codex_dir.join(".codex/config.toml"), ukar_block).unwrap();

    let res = ok_json(&setup(&codex_dir, "codex", &[]));
    assert_eq!(res["wrote"], true, "{res}");
    assert_eq!(res["runner"], "codex");
    let first = fs::read_to_string(codex_dir.join(".codex/config.toml")).unwrap();
    assert!(first.contains("# BEGIN UKAR-MCP MANAGED"), "{first}");
    assert!(first.contains("[mcp_servers.\"ukar-code\"]"), "{first}");
    assert!(first.contains("# BEGIN PARABOK-MCP MANAGED"), "{first}");
    assert!(first.contains("[mcp_servers.parabok]"), "{first}");
    assert!(first.contains("args = [\"mcp\"]"), "{first}");

    ok_json(&setup(&codex_dir, "codex", &[]));
    assert_eq!(
        fs::read_to_string(codex_dir.join(".codex/config.toml")).unwrap(),
        first
    );
}

#[test]
fn setup_all_with_http_transport_writes_all_six_ukar_harness_shapes() {
    let dir = project("all-http");
    let url = "http://127.0.0.1:6589/mcp";
    let res = ok_json(&setup(&dir, "all", &["--transport", "http", "--url", url]));
    assert_eq!(res["wrote"], true, "{res}");
    assert_eq!(res["transport"], "http");
    assert_eq!(res["runners"].as_array().unwrap().len(), 6);

    let read_json = |rel: &str| -> Value {
        serde_json::from_str(&fs::read_to_string(dir.join(rel)).unwrap()).unwrap()
    };
    assert_eq!(
        read_json(".mcp.json")["mcpServers"]["parabok"],
        json!({"type": "http", "url": url})
    );
    assert_eq!(
        read_json("opencode.json")["mcp"]["parabok"],
        json!({"type": "remote", "url": url, "enabled": true})
    );
    assert_eq!(
        read_json(".agents/plugins/parabok/mcp_config.json")["mcpServers"]["parabok"],
        json!({"serverUrl": url})
    );
    assert_eq!(
        read_json(".cursor/mcp.json")["mcpServers"]["parabok"],
        json!({"type": "http", "url": url})
    );
    assert_eq!(
        read_json(".grok/mcp.json")["mcpServers"]["parabok"],
        json!({"type": "http", "url": url})
    );
    let toml = fs::read_to_string(dir.join(".codex/config.toml")).unwrap();
    assert!(toml.contains(&format!("url = \"{url}\"")), "{toml}");
}

#[test]
fn http_transport_rejects_invalid_url_and_writes_nothing() {
    let dir = project("bad-url");
    let out = setup(
        &dir,
        "cursor",
        &["--transport", "http", "--url", "ftp://bad"],
    );
    assert!(!out.status.success());
    let body: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(body["code"], "invalid_input", "{body}");
    assert!(!dir.join(".cursor/mcp.json").exists());
}

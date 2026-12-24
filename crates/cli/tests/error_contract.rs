// Every CLI failure prints one JSON body on stderr with a catalog code, its hint and retry flag.
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::Value;

fn parabok(dir: &Path, args: &[&str]) -> (Option<i32>, Value) {
    let out = Command::new(env!("CARGO_BIN_EXE_parabok"))
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    let body = serde_json::from_str(stderr.trim()).unwrap_or(Value::Null);
    (out.status.code(), body)
}

fn repo() -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/parabok-tests/errors");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    for args in [
        &["init", "--repo", "."][..],
        &["campaign", "create", "search", "--metric", "t:higher"],
    ] {
        assert_eq!(parabok(&dir, args).0, Some(0), "{args:?}");
    }
    dir
}

#[test]
fn failures_carry_the_code_that_names_their_cause() {
    let dir = repo();
    let zeros = "0".repeat(64);
    let missing = dir.join("missing").display().to_string();
    let cases: [(&[&str], &str); 7] = [
        (&["why", "--repo", ".", "zz"], "invalid_input"),
        (&["why", "--repo", ".", "00000000"], "variant_not_found"),
        (
            &["campaign", "create", "x", "--metric", "bad"],
            "invalid_input",
        ),
        (&["nosuch"], "invalid_usage"),
        (
            &["frontier", "--repo", ".", "--campaign", "nope"],
            "campaign_not_found",
        ),
        (
            &["frontier", "--repo", &missing, "--campaign", "search"],
            "repo_not_found",
        ),
        (
            &[
                "fetch",
                "--repo",
                ".",
                "--from",
                "127.0.0.1:1",
                "--variant",
                &zeros,
                "--campaign",
                "search",
            ],
            "network_failure",
        ),
    ];
    for (args, want) in cases {
        let (exit, body) = parabok(&dir, args);
        assert_eq!(exit, Some(1), "{args:?}");
        assert_eq!(body["code"], want, "{args:?}: {body}");
        let code = parabok_domain::lookup(want).unwrap();
        assert_eq!(body["hint"], code.hint(), "{args:?}");
        assert_eq!(body["retryable"], code.retryable(), "{args:?}");
        assert!(
            body["error"].as_str().is_some_and(|m| !m.is_empty()),
            "{args:?}"
        );
    }
}

fn mcp_tool_names() -> Vec<String> {
    let mut child = Command::new(env!("CARGO_BIN_EXE_parabok"))
        .arg("mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let request = br#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#;
    let mut stdin = child.stdin.take().unwrap();
    stdin.write_all(request).unwrap();
    stdin.write_all(b"\n").unwrap();
    drop(stdin);
    let out = child.wait_with_output().unwrap();
    let listed: Value = serde_json::from_slice(&out.stdout).unwrap();
    listed["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|tool| tool["name"].as_str().unwrap().to_string())
        .collect()
}

fn word_after<'a>(hint: &'a str, marker: &str) -> Vec<&'a str> {
    hint.match_indices(marker)
        .filter_map(|(at, _)| hint[at + marker.len()..].split_whitespace().next())
        .map(|word| word.trim_end_matches(|c: char| !c.is_ascii_alphanumeric() && c != '_'))
        .filter(|word| !word.starts_with('-') && !word.starts_with('<'))
        .collect()
}

#[test]
fn hints_name_real_commands_and_tools_and_retry_only_when_retryable() {
    let tools = mcp_tool_names();
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    for code in parabok_domain::CATALOG {
        let hint = code.hint();
        for command in word_after(hint, "parabok ") {
            let (exit, _) = parabok(&dir, &[command, "--help"]);
            assert_eq!(exit, Some(0), "{}: no parabok command {command}", code.id());
        }
        for tool in word_after(hint, "MCP tool ") {
            assert!(
                tools.iter().any(|t| t == tool),
                "{}: no MCP tool {tool}",
                code.id()
            );
        }
        let says_retry = (hint.contains("retry") && !hint.contains("not retry"))
            || hint.contains("same command");
        assert_eq!(says_retry, code.retryable(), "{}: {hint}", code.id());
    }
}

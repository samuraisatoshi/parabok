use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};

use serde_json::{Value, json};

const TOOLS: &[&str] = &[
    "init",
    "campaign_create",
    "campaign_list",
    "seed",
    "materialize",
    "status",
    "record",
    "score",
    "reject",
    "compare",
    "file_diff",
    "frontier",
    "recall",
    "why",
    "backtrack",
    "pack",
    "push",
    "fetch",
    "promote",
    "context",
    "guide",
    "capabilities",
    "doctor",
    "export",
    "assistant",
    "spend",
];

struct Client {
    stdin: std::process::ChildStdin,
    stdout: BufReader<std::process::ChildStdout>,
    child: std::process::Child,
}

impl Drop for Client {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Client {
    fn spawn() -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_parabok"))
            .arg("mcp")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .unwrap();
        let stdin = child.stdin.take().unwrap();
        let stdout = BufReader::new(child.stdout.take().unwrap());
        Self {
            stdin,
            stdout,
            child,
        }
    }

    fn request(&mut self, id: i64, method: &str, params: Value) -> Value {
        let mut body = serde_json::to_vec(&json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": method,
            "params": params
        }))
        .unwrap();
        body.push(b'\n');
        self.raw(&body)
    }

    fn raw(&mut self, bytes: &[u8]) -> Value {
        self.stdin.write_all(bytes).unwrap();
        self.stdin.flush().unwrap();
        let mut line = String::new();
        assert!(
            self.stdout.read_line(&mut line).unwrap() > 0,
            "mcp closed stdout"
        );
        serde_json::from_str(line.trim()).unwrap()
    }
}

#[test]
fn mcp_lists_every_verb_and_keeps_the_cli_error() {
    let mut client = Client::spawn();
    let hello = client.request(
        1,
        "initialize",
        json!({"protocolVersion": "2024-11-05", "capabilities": {}}),
    );
    assert_eq!(hello["result"]["serverInfo"]["name"], "parabok");
    let instructions = hello["result"]["instructions"].as_str().unwrap();
    assert!(instructions.contains("context"), "{instructions}");
    assert!(instructions.contains("research_loop"), "{instructions}");
    assert!(instructions.contains("parabok://contract"), "{instructions}");
    let ping = client.request(11, "ping", json!({}));
    assert_eq!(ping["result"], json!({}), "{ping}");

    let listed = client.request(2, "tools/list", json!({}));
    let mut names: Vec<String> = listed["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|tool| tool["name"].as_str().unwrap().to_string())
        .collect();
    let mut expected: Vec<String> = TOOLS.iter().map(|name| (*name).to_string()).collect();
    names.sort();
    expected.sort();
    assert_eq!(names, expected);

    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/parabok-tests/mcp");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let repo = root.join("repo");
    let created = client.request(
        3,
        "tools/call",
        json!({"name": "init", "arguments": {"repo": repo}}),
    );
    assert_eq!(created["result"]["isError"], false);
    let text = created["result"]["content"][0]["text"].as_str().unwrap();
    assert!(text.contains("repo"), "{text}");

    let failed = client.request(
        4,
        "tools/call",
        json!({"name": "frontier", "arguments": {"repo": repo, "campaign": "nope"}}),
    );
    assert_eq!(failed["result"]["isError"], true);
    let tool_error = failed["result"]["content"][0]["text"].as_str().unwrap();
    let direct = Command::new(env!("CARGO_BIN_EXE_parabok"))
        .arg("--repo")
        .arg(&repo)
        .args(["frontier", "--campaign", "nope"])
        .output()
        .unwrap();
    assert!(!direct.status.success());
    let cli_error = String::from_utf8(direct.stderr).unwrap();
    assert_eq!(tool_error.trim(), cli_error.trim());
    let parsed: Value = serde_json::from_str(tool_error.trim()).unwrap();
    assert_eq!(parsed["code"], "campaign_not_found", "{tool_error}");
    assert!(parsed.get("error").is_some(), "{tool_error}");
}

fn rpc_error(response: &Value) -> (i64, &str) {
    let error = &response["error"];
    (
        error["code"].as_i64().unwrap(),
        error["data"]["code"].as_str().unwrap(),
    )
}

#[test]
fn mcp_answers_bad_frames_and_keeps_serving() {
    let mut client = Client::spawn();
    let malformed = client.raw(b"{not json\n");
    assert_eq!(malformed["id"], Value::Null);
    assert_eq!(rpc_error(&malformed), (-32700, "invalid_request"));

    let oversized = 9 * 1024 * 1024;
    let mut frame = format!("Content-Length: {oversized}\r\n\r\n").into_bytes();
    frame.resize(frame.len() + oversized, b' ');
    let skipped = client.raw(&frame);
    assert_eq!(rpc_error(&skipped), (-32600, "invalid_request"));

    let not_object = client.raw(b"[1, 2]\n");
    assert_eq!(rpc_error(&not_object), (-32600, "invalid_request"));
    let no_method = client.raw(b"{\"jsonrpc\":\"2.0\",\"id\":5}\n");
    assert_eq!(no_method["id"], 5);
    assert_eq!(rpc_error(&no_method), (-32600, "invalid_request"));

    let unknown_method = client.request(6, "nope", json!({}));
    assert_eq!(rpc_error(&unknown_method), (-32601, "unknown_method"));
    let unknown_tool = client.request(7, "tools/call", json!({"name": "nope"}));
    assert_eq!(rpc_error(&unknown_tool), (-32602, "unknown_tool"));
    assert_eq!(unknown_tool["error"]["data"]["context"]["tool"], "nope");
    let bad_arguments = client.request(8, "tools/call", json!({"name": "init", "arguments": 3}));
    assert_eq!(rpc_error(&bad_arguments), (-32602, "invalid_arguments"));
    let no_name = client.request(9, "tools/call", json!({}));
    assert_eq!(rpc_error(&no_name), (-32602, "invalid_arguments"));

    let alive = client.request(10, "tools/list", json!({}));
    assert!(alive["result"]["tools"].is_array(), "{alive}");
}

#[test]
fn mcp_score_requires_a_key_or_a_trace_and_refuses_a_call_with_neither() {
    let mut client = Client::spawn();
    let listed = client.request(1, "tools/list", json!({}));
    let score = listed["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .find(|tool| tool["name"] == "score")
        .unwrap();
    let either = score["inputSchema"]["anyOf"].as_array().unwrap();
    assert!(
        either.contains(&json!({"required": ["key", "metrics"]})),
        "{either:?}"
    );
    assert!(
        either.contains(&json!({"required": ["from_trace"]})),
        "{either:?}"
    );
    assert!(score["inputSchema"]["properties"]["key"].is_object());

    let refused = client.request(
        2,
        "tools/call",
        json!({"name": "score", "arguments": {"variant": "ffffffffffff", "metrics": ["t=1"]}}),
    );
    assert_eq!(rpc_error(&refused), (-32602, "invalid_arguments"));
    assert_eq!(refused["error"]["data"]["context"]["field"], "key");
}

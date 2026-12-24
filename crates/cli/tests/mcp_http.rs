// End-to-end tests for `parabok mcp --http` Streamable HTTP transport.
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use serde_json::{Value, json};

struct HttpServer {
    addr: String,
    child: Child,
}

impl Drop for HttpServer {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl HttpServer {
    fn start(extra_args: &[&str], env: Option<(&str, &str)>) -> Self {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_parabok"));
        cmd.args(["mcp", "--http", "127.0.0.1:0"])
            .args(extra_args)
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        if let Some((k, v)) = env {
            cmd.env(k, v);
        }
        let mut child = cmd.spawn().unwrap();
        let mut reader = BufReader::new(child.stdout.take().unwrap());
        let mut line = String::new();
        reader.read_line(&mut line).unwrap();
        let announced: Value = serde_json::from_str(line.trim()).unwrap();
        let addr = announced["listening"].as_str().unwrap().to_string();
        Self { addr, child }
    }

    fn raw(
        &self,
        method: &str,
        path: &str,
        headers: &[(&str, &str)],
        body: Option<&str>,
    ) -> (u16, String, String) {
        let mut stream = TcpStream::connect(&self.addr).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        let body_bytes = body.unwrap_or("").as_bytes();
        let mut req = format!(
            "{method} {path} HTTP/1.1\r\nHost: {}\r\nContent-Length: {}\r\nConnection: close\r\n",
            self.addr,
            body_bytes.len()
        );
        for (k, v) in headers {
            req.push_str(&format!("{k}: {v}\r\n"));
        }
        req.push_str("\r\n");
        stream.write_all(req.as_bytes()).unwrap();
        if !body_bytes.is_empty() {
            stream.write_all(body_bytes).unwrap();
        }
        stream.flush().unwrap();
        let mut resp = String::new();
        stream.read_to_string(&mut resp).unwrap();
        let (head, body) = resp.split_once("\r\n\r\n").unwrap();
        let status: u16 = head
            .lines()
            .next()
            .unwrap()
            .split_whitespace()
            .nth(1)
            .unwrap()
            .parse()
            .unwrap();
        (status, head.to_string(), body.to_string())
    }
}

fn header_value<'a>(head: &'a str, name: &str) -> Option<&'a str> {
    head.lines().find_map(|line| {
        let (k, v) = line.split_once(':')?;
        k.eq_ignore_ascii_case(name).then(|| v.trim())
    })
}

#[test]
fn streamable_http_handles_initialize_tools_sse_notifications_and_delete() {
    let root =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/parabok-tests/mcp-http/full");
    let _ = fs::remove_dir_all(&root);
    let repo = root.join("repo");
    let work = root.join("work");
    fs::create_dir_all(&work).unwrap();
    fs::write(work.join("a.txt"), "seed").unwrap();

    let server = HttpServer::start(&[], None);
    let (status, _, health_body) = server.raw("GET", "/healthz", &[], None);
    assert_eq!(status, 200);
    let health: Value = serde_json::from_str(&health_body).unwrap();
    assert_eq!(health["ok"], true);

    let init_req = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": {"protocolVersion": "2024-11-05", "capabilities": {}}
    })
    .to_string();
    let (status, head, body) = server.raw(
        "POST",
        "/mcp",
        &[("Content-Type", "application/json")],
        Some(&init_req),
    );
    assert_eq!(status, 200, "{body}");
    let sid = header_value(&head, "mcp-session-id")
        .expect("missing Mcp-Session-Id")
        .to_string();
    let init: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(init["result"]["serverInfo"]["name"], "parabok");

    let call = |id: i64, name: &str, args: Value| -> Value {
        let payload = json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": "tools/call",
            "params": {"name": name, "arguments": args}
        })
        .to_string();
        let (code, _, resp) = server.raw(
            "POST",
            "/mcp",
            &[
                ("Content-Type", "application/json"),
                ("Mcp-Session-Id", &sid),
            ],
            Some(&payload),
        );
        assert_eq!(code, 200, "{resp}");
        serde_json::from_str(&resp).unwrap()
    };

    assert_eq!(
        call(2, "init", json!({"repo": repo}))["result"]["isError"],
        false
    );
    assert_eq!(
        call(
            3,
            "campaign_create",
            json!({"repo": repo, "name": "engine", "metrics": ["speed:higher"]})
        )["result"]["isError"],
        false
    );
    let seeded = call(
        4,
        "seed",
        json!({"repo": repo, "path": work, "premise": "baseline"}),
    );
    let variant = seeded["result"]["structuredContent"]["variant"]
        .as_str()
        .unwrap()
        .to_string();

    let encoded_repo = repo
        .display()
        .to_string()
        .replace('/', "%2F")
        .replace('\\', "%5C")
        .replace(':', "%3A");
    let uri = format!("parabok://campaign/engine/frontier?repo={encoded_repo}");
    let sub_req = json!({
        "jsonrpc": "2.0",
        "id": 5,
        "method": "resources/subscribe",
        "params": {"uri": uri}
    })
    .to_string();
    let (code, _, resp) = server.raw(
        "POST",
        "/mcp",
        &[
            ("Content-Type", "application/json"),
            ("Mcp-Session-Id", &sid),
        ],
        Some(&sub_req),
    );
    assert_eq!(code, 200, "{resp}");

    let mut sse_stream = TcpStream::connect(&server.addr).unwrap();
    sse_stream
        .set_read_timeout(Some(Duration::from_secs(4)))
        .unwrap();
    write!(
        sse_stream,
        "GET /mcp HTTP/1.1\r\nHost: {}\r\nAccept: text/event-stream\r\nMcp-Session-Id: {sid}\r\n\r\n",
        server.addr
    )
    .unwrap();
    sse_stream.flush().unwrap();
    let mut sse_reader = BufReader::new(sse_stream);
    let mut header_line = String::new();
    sse_reader.read_line(&mut header_line).unwrap();
    assert!(header_line.contains("200 OK"), "{header_line}");
    loop {
        header_line.clear();
        sse_reader.read_line(&mut header_line).unwrap();
        if header_line == "\r\n" || header_line.is_empty() {
            break;
        }
    }

    assert_eq!(
        call(
            6,
            "score",
            json!({"repo": repo, "variant": variant, "key": "k1", "metrics": ["speed=10"]})
        )["result"]["isError"],
        false
    );

    let mut got_update = false;
    for _ in 0..10 {
        let mut line = String::new();
        if sse_reader.read_line(&mut line).unwrap_or(0) == 0 {
            break;
        }
        if let Some(data) = line.strip_prefix("data: ") {
            let msg: Value = serde_json::from_str(data.trim()).unwrap();
            if msg["method"] == "notifications/resources/updated" {
                assert_eq!(msg["params"]["uri"], uri);
                got_update = true;
                break;
            }
        }
    }
    assert!(got_update, "expected SSE resource update notification");

    let (del_status, _, _) = server.raw("DELETE", "/mcp", &[("Mcp-Session-Id", &sid)], None);
    assert_eq!(del_status, 204);

    let ping = json!({"jsonrpc": "2.0", "id": 7, "method": "ping", "params": {}}).to_string();
    let (after_del, _, _) = server.raw(
        "POST",
        "/mcp",
        &[
            ("Content-Type", "application/json"),
            ("Mcp-Session-Id", &sid),
        ],
        Some(&ping),
    );
    assert_eq!(after_del, 404);
}

#[test]
fn streamable_http_enforces_origin_and_bearer_token() {
    let server = HttpServer::start(
        &["--bearer-env", "PARABOK_TEST_TOKEN"],
        Some(("PARABOK_TEST_TOKEN", "s3cr3t-token")),
    );
    let ping = json!({"jsonrpc": "2.0", "id": 1, "method": "ping", "params": {}}).to_string();

    let (forbidden, _, _) = server.raw(
        "POST",
        "/mcp",
        &[
            ("Origin", "https://evil.example"),
            ("Authorization", "Bearer s3cr3t-token"),
        ],
        Some(&ping),
    );
    assert_eq!(forbidden, 403);

    let (unauth, _, _) = server.raw("POST", "/mcp", &[], Some(&ping));
    assert_eq!(unauth, 401);

    let (wrong, _, _) = server.raw(
        "POST",
        "/mcp",
        &[("Authorization", "Bearer wrong")],
        Some(&ping),
    );
    assert_eq!(wrong, 401);

    let (ok_code, _, body) = server.raw(
        "POST",
        "/mcp",
        &[
            ("Origin", "http://127.0.0.1:3000"),
            ("Authorization", "Bearer s3cr3t-token"),
        ],
        Some(&ping),
    );
    assert_eq!(ok_code, 200, "{body}");
}

// Multi-workspace MCP resources, roots/list handshake, and isolated subscriptions.
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

struct Repo {
    dir: PathBuf,
    work: PathBuf,
}

impl Repo {
    fn new(name: &str, campaign: &str) -> Self {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/parabok-tests/multi-ws")
            .join(name);
        let _ = fs::remove_dir_all(&dir);
        let work = dir.join("work");
        fs::create_dir_all(&work).unwrap();
        fs::write(work.join("a.txt"), "seed").unwrap();
        let repo = Self { dir, work };
        repo.cli(&["init"]);
        repo.cli(&["campaign", "create", campaign, "--metric", "speed:higher"]);
        repo
    }

    fn cli(&self, args: &[&str]) -> Value {
        let out = Command::new(env!("CARGO_BIN_EXE_parabok"))
            .arg("--repo")
            .arg(&self.dir)
            .args(args)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        serde_json::from_slice(&out.stdout).unwrap()
    }

    fn seed(&self, campaign: &str) -> String {
        let work = self.work.display().to_string();
        let res = self.cli(&[
            "seed",
            "--campaign",
            campaign,
            "--path",
            &work,
            "--premise",
            "baseline",
        ]);
        res["variant"].as_str().unwrap().to_string()
    }

    fn score(&self, variant: &str, key: &str, speed: u32) {
        let metric = format!("speed={speed}");
        self.cli(&[
            "score",
            "--variant",
            variant,
            "--key",
            key,
            "--metric",
            &metric,
        ]);
    }
}

fn file_uri(path: &Path) -> String {
    let abs = fs::canonicalize(path).unwrap();
    let s = abs.to_string_lossy().replace('\\', "/");
    if s.starts_with('/') {
        format!("file://{s}")
    } else {
        format!("file:///{s}")
    }
}

struct Server {
    stdin: ChildStdin,
    lines: Receiver<Value>,
    child: Child,
    next: i64,
    notices: Vec<Value>,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Server {
    fn start(cwd: &Path, env_repo: Option<&Path>) -> Self {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_parabok"));
        cmd.arg("mcp")
            .current_dir(cwd)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        if let Some(repo) = env_repo {
            cmd.env("PARABOK_REPO", repo);
        } else {
            cmd.env_remove("PARABOK_REPO");
        }
        let mut child = cmd.spawn().unwrap();
        let stdout = BufReader::new(child.stdout.take().unwrap());
        let (send, lines) = mpsc::channel();
        std::thread::spawn(move || {
            for line in stdout.lines().map_while(|line| line.ok()) {
                let _ = send.send(serde_json::from_str(&line).unwrap());
            }
        });
        Self {
            stdin: child.stdin.take().unwrap(),
            lines,
            child,
            next: 0,
            notices: Vec::new(),
        }
    }

    fn send(&mut self, value: &Value) {
        writeln!(self.stdin, "{value}").unwrap();
        self.stdin.flush().unwrap();
    }

    fn request(&mut self, method: &str, params: Value) -> Value {
        self.next += 1;
        let id = self.next;
        self.send(&json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}));
        loop {
            let msg = self
                .lines
                .recv_timeout(Duration::from_secs(10))
                .expect("no answer");
            if msg["id"] == json!(id) {
                return msg;
            }
            self.notices.push(msg);
        }
    }

    fn reply_to_roots_request(&mut self, roots: &[&Path]) {
        let req = loop {
            if let Some(idx) = self
                .notices
                .iter()
                .position(|m| m["method"] == "roots/list")
            {
                break self.notices.remove(idx);
            }
            let msg = self
                .lines
                .recv_timeout(Duration::from_secs(5))
                .expect("expected roots/list request from server");
            if msg["method"] == "roots/list" {
                break msg;
            }
            self.notices.push(msg);
        };
        let entries: Vec<Value> = roots
            .iter()
            .map(|p| json!({"uri": file_uri(p), "name": p.file_name().unwrap().to_string_lossy()}))
            .collect();
        self.send(&json!({
            "jsonrpc": "2.0",
            "id": req["id"],
            "result": {"roots": entries}
        }));
    }

    fn notices_within(&mut self, wait: Duration) -> Vec<String> {
        let start = Instant::now();
        while let Some(left) = wait.checked_sub(start.elapsed()) {
            match self.lines.recv_timeout(left) {
                Ok(msg) => self.notices.push(msg),
                Err(_) => break,
            }
        }
        self.notices
            .drain(..)
            .filter(|m| m["method"] == "notifications/resources/updated")
            .map(|m| m["params"]["uri"].as_str().unwrap().to_string())
            .collect()
    }
}

#[test]
fn roots_list_exposes_and_watches_multiple_repositories_independently() {
    let empty = std::env::temp_dir().join(format!("parabok-mws-cwd-{}", std::process::id()));
    let _ = fs::remove_dir_all(&empty);
    fs::create_dir_all(&empty).unwrap();

    let alpha = Repo::new("alpha", "camp-a");
    let beta = Repo::new("beta", "camp-b");
    let v_a = alpha.seed("camp-a");
    let v_b = beta.seed("camp-b");

    let mut server = Server::start(&empty, None);
    let hello = server.request(
        "initialize",
        json!({"protocolVersion": "2024-11-05", "capabilities": {"roots": {"listChanged": true}}}),
    );
    assert_eq!(hello["result"]["serverInfo"]["name"], "parabok");

    server.send(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"}));
    server.reply_to_roots_request(&[&alpha.dir, &beta.dir]);

    let listed = server.request("resources/list", json!({}));
    let uris: Vec<String> = listed["result"]["resources"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["uri"].as_str().unwrap().to_string())
        .collect();
    let uri_a = uris
        .iter()
        .find(|u| u.starts_with("parabok://campaign/camp-a/frontier?repo="))
        .unwrap_or_else(|| panic!("missing camp-a in {uris:?}"))
        .clone();
    let uri_b = uris
        .iter()
        .find(|u| u.starts_with("parabok://campaign/camp-b/frontier?repo="))
        .unwrap_or_else(|| panic!("missing camp-b in {uris:?}"))
        .clone();

    assert_eq!(
        server.request("resources/subscribe", json!({"uri": uri_a}))["result"],
        json!({})
    );
    assert_eq!(
        server.request("resources/subscribe", json!({"uri": uri_b}))["result"],
        json!({})
    );

    alpha.score(&v_a, "k1", 10);
    let updated = server.notices_within(Duration::from_secs(2));
    assert_eq!(updated, vec![uri_a.clone()]);

    let read_a = server.request("resources/read", json!({"uri": uri_a}));
    let body_a: Value =
        serde_json::from_str(read_a["result"]["contents"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(body_a["variants"].as_array().unwrap().len(), 1);

    let read_b = server.request("resources/read", json!({"uri": uri_b}));
    let body_b: Value =
        serde_json::from_str(read_b["result"]["contents"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(body_b["variants"].as_array().unwrap().len(), 0);

    beta.score(&v_b, "k2", 20);
    let updated = server.notices_within(Duration::from_secs(2));
    assert_eq!(updated, vec![uri_b]);

    let _ = fs::remove_dir_all(&empty);
}

#[test]
fn parabok_repo_env_provides_fallback_when_cwd_has_no_repo() {
    let empty = std::env::temp_dir().join(format!("parabok-env-cwd-{}", std::process::id()));
    let _ = fs::remove_dir_all(&empty);
    fs::create_dir_all(&empty).unwrap();

    let repo = Repo::new("env-fallback", "solo");
    let mut server = Server::start(&empty, Some(&repo.dir));
    let listed = server.request("resources/list", json!({}));
    let resources = listed["result"]["resources"].as_array().unwrap();
    assert!(
        resources
            .iter()
            .any(|r| r["uri"] == "parabok://campaign/solo/frontier"),
        "{listed}"
    );
    let prompt = server.request(
        "prompts/get",
        json!({"name": "research_loop", "arguments": {"campaign": "solo", "repo": repo.dir}}),
    );
    let text = prompt["result"]["messages"][0]["content"]["text"]
        .as_str()
        .unwrap();
    assert!(text.contains(&repo.dir.display().to_string()), "{text}");
    let _ = fs::remove_dir_all(&empty);
}

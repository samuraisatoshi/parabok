// The frontier is a resource and a subscribed client hears when it moves: obsidian-vault/12-Scope-Docs/CD-PRBK-18-aviso-de-fronteira.md
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

const URI: &str = "parabok://campaign/engine/frontier";

struct Lab {
    repo: PathBuf,
    work: PathBuf,
}

impl Lab {
    fn new(name: &str) -> Self {
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/parabok-tests/resources")
            .join(name);
        let _ = fs::remove_dir_all(&repo);
        let work = repo.join("work");
        fs::create_dir_all(&work).unwrap();
        fs::write(work.join("a.txt"), "seed").unwrap();
        let lab = Lab { repo, work };
        lab.cli(&["init"]);
        lab.cli(&["campaign", "create", "engine", "--metric", "speed:higher"]);
        lab
    }

    fn cli(&self, args: &[&str]) -> Value {
        let out = Command::new(env!("CARGO_BIN_EXE_parabok"))
            .arg("--repo")
            .arg(&self.repo)
            .args(args)
            .current_dir(&self.repo)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        serde_json::from_slice(&out.stdout).unwrap()
    }

    fn seed(&self) -> String {
        let work = self.work.display().to_string();
        let seeded = self.cli(&["seed", "--path", &work, "--premise", "slow engine"]);
        seeded["variant"].as_str().unwrap().to_string()
    }

    fn record(&self, premise: &str) -> String {
        fs::write(self.work.join("a.txt"), premise).unwrap();
        let work = self.work.display().to_string();
        let recorded = self.cli(&["record", "--workspace", &work, "--premise", premise]);
        recorded["variant"].as_str().unwrap().to_string()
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
    /// The server finds the repository from its working folder, as an editor would start it.
    fn start(repo: &Path) -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_parabok"))
            .arg("mcp")
            .current_dir(repo)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let stdout = BufReader::new(child.stdout.take().unwrap());
        let (send, lines) = mpsc::channel();
        std::thread::spawn(move || {
            for line in stdout.lines().map_while(|line| line.ok()) {
                let _ = send.send(serde_json::from_str(&line).unwrap());
            }
        });
        Server {
            stdin: child.stdin.take().unwrap(),
            lines,
            child,
            next: 0,
            notices: Vec::new(),
        }
    }

    fn request(&mut self, method: &str, params: Value) -> Value {
        self.next += 1;
        let id = self.next;
        let body = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
        writeln!(self.stdin, "{body}").unwrap();
        self.stdin.flush().unwrap();
        loop {
            let message = self
                .lines
                .recv_timeout(Duration::from_secs(10))
                .expect("no answer");
            if message["id"] == json!(id) {
                return message;
            }
            self.notices.push(message);
        }
    }

    /// The updated URIs that arrive within `wait`, with the time the first took.
    fn notices_within(&mut self, wait: Duration) -> (Vec<String>, Duration) {
        let start = Instant::now();
        let mut first = None;
        while let Some(left) = wait.checked_sub(start.elapsed()) {
            match self.lines.recv_timeout(left) {
                Ok(message) => {
                    first.get_or_insert(start.elapsed());
                    self.notices.push(message);
                }
                Err(_) => break,
            }
        }
        let uris = self
            .notices
            .drain(..)
            .map(|m| {
                assert_eq!(m["method"], "notifications/resources/updated", "{m}");
                assert!(m.get("id").is_none(), "{m}");
                m["params"]["uri"].as_str().unwrap().to_string()
            })
            .collect();
        (uris, first.unwrap_or_default())
    }
}

#[test]
fn the_server_lists_and_reads_the_frontier_of_each_campaign() {
    let lab = Lab::new("read");
    let variant = lab.seed();
    lab.score(&variant, "k1", 1);
    let mut server = Server::start(&lab.repo);
    let hello = server.request("initialize", json!({"protocolVersion": "2024-11-05"}));
    assert_eq!(
        hello["result"]["capabilities"]["resources"]["subscribe"],
        true
    );

    let listed = server.request("resources/list", json!({}));
    let resources = listed["result"]["resources"].as_array().unwrap();
    assert_eq!(resources.len(), 2, "{listed}");
    assert_eq!(resources[0]["uri"], "parabok://contract");
    assert_eq!(resources[0]["mimeType"], "text/markdown");
    assert_eq!(resources[1]["uri"], URI);
    assert_eq!(resources[1]["mimeType"], "application/json");
    assert!(resources[1]["description"].as_str().unwrap().len() > 40);

    let read = server.request("resources/read", json!({"uri": URI}));
    let content = &read["result"]["contents"][0];
    assert_eq!(content["uri"], URI);
    let body: Value = serde_json::from_str(content["text"].as_str().unwrap()).unwrap();
    assert_eq!(body, lab.cli(&["frontier", "--campaign", "engine"]));
    assert_eq!(body["variants"].as_array().unwrap().len(), 1);
}

#[test]
fn a_bad_or_unknown_uri_is_refused_with_a_code() {
    let lab = Lab::new("refuse");
    let mut server = Server::start(&lab.repo);
    for uri in [
        "parabok://campaign/nope/frontier",
        "parabok://campaign/a b/frontier",
        "http://x",
    ] {
        for method in ["resources/read", "resources/subscribe"] {
            let answer = server.request(method, json!({"uri": uri}));
            assert_eq!(answer["error"]["code"], -32002, "{method} {uri}: {answer}");
            assert_eq!(answer["error"]["data"]["code"], "unknown_resource");
            assert_eq!(answer["error"]["data"]["context"]["uri"], uri);
        }
    }
    let missing = server.request("resources/read", json!({}));
    assert_eq!(
        missing["error"]["data"]["code"], "invalid_arguments",
        "{missing}"
    );
}

#[test]
fn a_subscriber_hears_of_a_change_within_two_seconds_and_of_nothing_else() {
    let lab = Lab::new("subscribe");
    let first = lab.seed();
    let mut server = Server::start(&lab.repo);
    server.request("initialize", json!({"protocolVersion": "2024-11-05"}));
    assert_eq!(
        server.request("resources/subscribe", json!({"uri": URI}))["result"],
        json!({})
    );

    lab.score(&first, "k1", 1);
    let (uris, took) = server.notices_within(Duration::from_secs(2));
    assert_eq!(uris, [URI], "the frontier gained a member");
    assert!(took < Duration::from_secs(2), "{took:?}");

    // Writes that leave the frontier as it is stay silent.
    let second = lab.record("a second idea");
    lab.score(&first, "k1", 1);
    let (uris, _) = server.notices_within(Duration::from_millis(2500));
    assert!(uris.is_empty(), "{uris:?}");
    assert_eq!(second.len(), 64);

    // A better hypothesis moves it again.
    lab.score(&second, "k3", 5);
    let (uris, took) = server.notices_within(Duration::from_secs(2));
    assert_eq!(uris, [URI]);
    assert!(took < Duration::from_secs(2), "{took:?}");
    let read = server.request("resources/read", json!({"uri": URI}));
    let body: Value =
        serde_json::from_str(read["result"]["contents"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(body["variants"].as_array().unwrap().len(), 1, "{body}");

    // After unsubscribe nothing arrives.
    server.request("resources/unsubscribe", json!({"uri": URI}));
    let third = lab.record("a third idea");
    lab.score(&third, "k4", 9);
    let (uris, _) = server.notices_within(Duration::from_millis(2500));
    assert!(uris.is_empty(), "{uris:?}");
}

#[test]
fn an_idle_subscription_stays_silent() {
    let lab = Lab::new("idle");
    let first = lab.seed();
    lab.score(&first, "k1", 1);
    let mut server = Server::start(&lab.repo);
    server.request("resources/subscribe", json!({"uri": URI}));
    let (uris, _) = server.notices_within(Duration::from_secs(3));
    assert!(uris.is_empty(), "{uris:?}");
}

#[test]
fn resources_list_still_offers_the_contract_without_a_repository() {
    // Keep outside the repo tree so find_repo does not discover the repo's own .parabok/.
    let empty = std::env::temp_dir().join(format!("parabok-no-repo-resources-{}", std::process::id()));
    let _ = fs::remove_dir_all(&empty);
    fs::create_dir_all(&empty).unwrap();
    let mut server = Server::start(&empty);
    let listed = server.request("resources/list", json!({}));
    let resources = listed["result"]["resources"].as_array().unwrap();
    assert_eq!(resources.len(), 1, "{listed}");
    assert_eq!(resources[0]["uri"], "parabok://contract");
    let _ = fs::remove_dir_all(&empty);
}

#[test]
fn contract_resource_and_templates_serve_full_and_single_sections() {
    let empty = std::env::temp_dir().join(format!("parabok-contract-resources-{}", std::process::id()));
    let _ = fs::remove_dir_all(&empty);
    fs::create_dir_all(&empty).unwrap();
    let mut server = Server::start(&empty);

    let templates = server.request("resources/templates/list", json!({}));
    let items = templates["result"]["resourceTemplates"].as_array().unwrap();
    assert!(
        items
            .iter()
            .any(|t| t["uriTemplate"] == "parabok://contract/{part}" && t["mimeType"] == "text/markdown"),
        "{templates}"
    );
    assert!(
        items.iter().any(|t| t["uriTemplate"] == "parabok://campaign/{campaign}/frontier"
            && t["mimeType"] == "application/json"),
        "{templates}"
    );

    let full = server.request("resources/read", json!({"uri": "parabok://contract"}));
    let full_content = &full["result"]["contents"][0];
    assert_eq!(full_content["mimeType"], "text/markdown");
    let full_text = full_content["text"].as_str().unwrap();
    assert!(!full_text.is_empty());

    let part = server.request("resources/read", json!({"uri": "parabok://contract/como-usar"}));
    let part_content = &part["result"]["contents"][0];
    assert_eq!(part_content["mimeType"], "text/markdown");
    let part_text = part_content["text"].as_str().unwrap();
    assert!(!part_text.is_empty() && part_text.len() < full_text.len());

    let sub = server.request("resources/subscribe", json!({"uri": "parabok://contract"}));
    assert_eq!(sub["result"], json!({}), "{sub}");

    for method in ["resources/read", "resources/subscribe"] {
        let bad = server.request(method, json!({"uri": "parabok://contract/nope"}));
        assert_eq!(bad["error"]["code"], -32002, "{method}: {bad}");
        assert_eq!(bad["error"]["data"]["code"], "unknown_resource");
        assert!(bad["error"]["data"]["context"]["valid"].is_string(), "{bad}");
    }
    let _ = fs::remove_dir_all(&empty);
}

// Score from a tlc-rs trace: obsidian-vault/12-Scope-Docs/CD-PRBK-32-score-a-partir-de-trace-tlc.md
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use serde_json::{Value, json};

struct Lab {
    repo: PathBuf,
    work: PathBuf,
}

impl Lab {
    fn new(name: &str, metrics: &[&str]) -> Self {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/parabok-tests")
            .join(name);
        let _ = fs::remove_dir_all(&root);
        let work = root.join("work");
        fs::create_dir_all(&work).unwrap();
        fs::write(work.join("a.txt"), "seed").unwrap();
        let lab = Lab {
            repo: root.join("repo"),
            work,
        };
        lab.json(&["init"]);
        let mut args = vec!["campaign", "create", "design"];
        for metric in metrics {
            args.extend(["--metric", metric]);
        }
        lab.json(&args);
        lab.json(&[
            "seed",
            "--path",
            ".",
            "--premise",
            "the protocol never deadlocks",
        ]);
        lab
    }

    fn run(&self, args: &[&str], stdin: Option<&str>) -> Output {
        let mut child = Command::new(env!("CARGO_BIN_EXE_parabok"))
            .arg("--repo")
            .arg(&self.repo)
            .args(args)
            .current_dir(&self.work)
            .env("LC_ALL", "en_US.UTF-8")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        if let Some(text) = stdin {
            child
                .stdin
                .take()
                .unwrap()
                .write_all(text.as_bytes())
                .unwrap();
        }
        child.wait_with_output().unwrap()
    }

    fn json(&self, args: &[&str]) -> Value {
        let out = self.run(args, None);
        assert!(
            out.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        serde_json::from_slice(&out.stdout).unwrap()
    }

    fn refused(&self, args: &[&str], stdin: Option<&str>) -> Value {
        let out = self.run(args, stdin);
        assert!(!out.status.success(), "{args:?} should fail");
        serde_json::from_slice(&out.stderr).unwrap()
    }

    fn variant(&self, claim: &str) -> String {
        fs::write(self.work.join("a.txt"), claim).unwrap();
        self.json(&["record", "--premise", claim])["variant"]
            .as_str()
            .unwrap()
            .to_string()
    }
}

fn trace(verdict: &str, exit: i64, proof: bool, dead: &[&str]) -> Value {
    json!({
        "schema": "tlcrs.trace.v1", "verdict": verdict, "exit": exit, "proof": proof,
        "spec": "Protocol.tla", "cfg": "Protocol.cfg", "violated_property": null,
        "dead_actions": dead, "total_steps": 0,
        "metrics": {"generated": 5, "distinct": 4, "elapsed_ms": 1},
        "steps": [], "spec_data": [],
    })
}

fn write(lab: &Lab, name: &str, document: &Value) -> String {
    let path = lab.work.parent().unwrap().join(name);
    fs::write(&path, document.to_string()).unwrap();
    path.display().to_string()
}

fn at(path: &Path) -> String {
    path.display().to_string()
}

#[test]
fn a_verdict_is_a_measurement_and_a_counterexample_loses_to_a_proof() {
    let lab = Lab::new("trace-compete", &["violations:lower", "proof:higher"]);
    let broken = lab.variant("fix by retry");
    let sound = lab.variant("fix by ordering");
    let bad = write(&lab, "bad.json", &trace("DEADLOCK_REACHED", 11, false, &[]));
    let good = write(&lab, "good.json", &trace("VALID_EXHAUSTIVE", 0, true, &[]));

    let first = lab.json(&["score", "--variant", &broken, "--from-trace", &bad]);
    assert_eq!(first["metrics"], json!({"violations": 1.0, "proof": 0.0}));
    assert_eq!(first["status"], "on_frontier");

    let second = lab.json(&["score", "--variant", &sound, "--from-trace", &good]);
    assert_eq!(second["metrics"], json!({"violations": 0.0, "proof": 1.0}));
    assert_eq!(second["entered"], true);
    assert!(broken.starts_with(second["beat"][0].as_str().unwrap()));

    let replay = lab.json(&["score", "--variant", &sound, "--from-trace", &good]);
    assert_eq!(replay["duplicate"], true);
    assert_eq!(replay["trial"], second["trial"]);

    let why = lab.json(&["why", &broken]);
    assert_eq!(why["on_frontier"], false, "{why}");
}

#[test]
fn a_trace_and_a_hand_measure_make_one_complete_trial() {
    let lab = Lab::new("trace-mixed", &["violations:lower", "speed:higher"]);
    let variant = lab.variant("cache the lookup");
    let good = write(
        &lab,
        "good.json",
        &trace("VALID_EXHAUSTIVE", 0, true, &["Idle"]),
    );

    let scored = lab.json(&[
        "score",
        "--variant",
        &variant,
        "--from-trace",
        &good,
        "--metric",
        "speed=3",
    ]);
    assert_eq!(scored["metrics"], json!({"violations": 0.0, "speed": 3.0}));
    assert_eq!(scored["status"], "on_frontier");

    let doubled = lab.refused(
        &[
            "score",
            "--variant",
            &variant,
            "--from-trace",
            &good,
            "--metric",
            "violations=0",
        ],
        None,
    );
    assert_eq!(doubled["code"], "invalid_input");
    assert_eq!(doubled["context"]["metric"], "violations");
}

#[test]
fn a_trace_can_come_from_standard_input_and_an_explicit_key_wins() {
    let lab = Lab::new("trace-stdin", &["violations:lower"]);
    let variant = lab.variant("order the writes");
    let text = trace("VALID_EXHAUSTIVE", 0, true, &[]).to_string();
    let scored = {
        let out = lab.run(
            &["score", "--variant", &variant, "--from-trace", "-"],
            Some(&text),
        );
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        serde_json::from_slice::<Value>(&out.stdout).unwrap()
    };
    assert_eq!(scored["metrics"], json!({"violations": 0.0}));

    let other = lab.variant("order the reads");
    let keyed = {
        let out = lab.run(
            &[
                "score",
                "--variant",
                &other,
                "--key",
                "mine",
                "--from-trace",
                "-",
            ],
            Some(&text),
        );
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        serde_json::from_slice::<Value>(&out.stdout).unwrap()
    };
    assert_eq!(keyed["duplicate"], false);
}

#[test]
fn a_trace_that_cannot_be_read_as_a_measurement_fails_with_a_named_field() {
    let lab = Lab::new("trace-refused", &["violations:lower"]);
    let variant = lab.variant("shard the queue");
    let score = |path: &str| {
        lab.refused(
            &["score", "--variant", &variant, "--from-trace", path],
            None,
        )
    };

    let config = write(&lab, "config.json", &trace("CONFIG_ERROR", 75, false, &[]));
    let refused = score(&config);
    assert_eq!(refused["code"], "invalid_input");
    assert_eq!(refused["context"]["field"], "verdict");

    let mut foreign = trace("VALID_EXHAUSTIVE", 0, true, &[]);
    foreign["schema"] = json!("other.v9");
    assert_eq!(
        score(&write(&lab, "foreign.json", &foreign))["context"]["field"],
        "schema"
    );

    let garbage = lab.work.parent().unwrap().join("garbage.json");
    fs::write(&garbage, "not json").unwrap();
    assert_eq!(score(&at(&garbage))["context"]["field"], "trace");

    let huge = lab.work.parent().unwrap().join("huge.json");
    fs::write(&huge, vec![b' '; 4 * 1024 * 1024 + 1]).unwrap();
    assert_eq!(score(&at(&huge))["context"]["field"], "size");

    let missing = lab.work.parent().unwrap().join("missing.json");
    assert_eq!(score(&at(&missing))["code"], "io_failure");
}

#[test]
fn a_campaign_that_declares_no_trace_metric_says_which_ones_exist() {
    let lab = Lab::new("trace-none", &["speed:higher"]);
    let variant = lab.variant("batch the writes");
    let good = write(&lab, "good.json", &trace("VALID_EXHAUSTIVE", 0, true, &[]));
    let refused = lab.refused(
        &["score", "--variant", &variant, "--from-trace", &good],
        None,
    );
    assert_eq!(refused["context"]["field"], "from_trace");
    assert!(
        refused["context"]["valid"]
            .as_str()
            .unwrap()
            .contains("dead_actions")
    );
}

#[test]
fn score_still_needs_a_key_and_a_metric_without_a_trace() {
    let lab = Lab::new("trace-usage", &["violations:lower"]);
    let variant = lab.variant("split the log");
    let refused = lab.refused(&["score", "--variant", &variant], None);
    assert_eq!(refused["code"], "invalid_usage");
}

#[test]
fn the_mcp_score_tool_takes_a_trace_path() {
    let lab = Lab::new("trace-mcp", &["violations:lower"]);
    let variant = lab.variant("retry with a budget");
    let good = write(&lab, "good.json", &trace("VALID_EXHAUSTIVE", 0, true, &[]));
    let call = |arguments: Value| -> Value {
        let mut child = Command::new(env!("CARGO_BIN_EXE_parabok"))
            .arg("mcp")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .unwrap();
        let mut stdin = child.stdin.take().unwrap();
        let mut stdout = BufReader::new(child.stdout.take().unwrap());
        let mut arguments = arguments;
        arguments["repo"] = json!(lab.repo.display().to_string());
        let request = json!({
            "jsonrpc": "2.0", "id": 1, "method": "tools/call",
            "params": {"name": "score", "arguments": arguments}
        });
        writeln!(stdin, "{request}").unwrap();
        stdin.flush().unwrap();
        let mut line = String::new();
        stdout.read_line(&mut line).unwrap();
        let _ = child.kill();
        let _ = child.wait();
        serde_json::from_str(line.trim()).unwrap()
    };
    let reply = call(json!({"variant": variant, "from_trace": good}));
    assert_eq!(reply["result"]["isError"], false, "{reply}");
    let body: Value =
        serde_json::from_str(reply["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(body["metrics"], json!({"violations": 0.0}));

    let neither = call(json!({"variant": variant}));
    assert_eq!(neither["error"]["data"]["code"], "invalid_arguments");
    assert_eq!(neither["error"]["data"]["context"]["field"], "key");
}

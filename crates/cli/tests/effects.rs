// Write responses name what changed and the next call: obsidian-vault/12-Scope-Docs/CD-PRBK-10-respostas-com-mudanca.md
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

struct Agent {
    repo: PathBuf,
    work: PathBuf,
    calls: usize,
}

impl Agent {
    fn new(name: &str) -> Self {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/parabok-tests")
            .join(name);
        let _ = fs::remove_dir_all(&root);
        let work = root.join("work");
        fs::create_dir_all(&work).unwrap();
        fs::write(work.join("a.txt"), "seed").unwrap();
        let mut agent = Agent {
            repo: root.join("repo"),
            work,
            calls: 0,
        };
        agent.init();
        agent
    }

    fn init(&mut self) {
        let work = self.work.clone();
        self.call(&work, &["init"]);
        self.call(
            &work,
            &[
                "campaign",
                "create",
                "engine",
                "--metric",
                "tests_passed:higher",
            ],
        );
        self.call(
            &work,
            &[
                "seed",
                "--path",
                ".",
                "--premise",
                "the cache is rebuilt too often",
            ],
        );
        self.calls = 0;
    }

    fn call(&mut self, dir: &Path, args: &[&str]) -> Value {
        self.calls += 1;
        let out = Command::new(env!("CARGO_BIN_EXE_parabok"))
            .arg("--repo")
            .arg(&self.repo)
            .args(args)
            .current_dir(dir)
            .env("LC_ALL", "en_US.UTF-8")
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        serde_json::from_slice(&out.stdout).unwrap()
    }

    fn record(&mut self, claim: &str, parent: Option<&str>) -> Value {
        let content = format!("{claim} {}", self.calls);
        fs::write(self.work.join("a.txt"), content).unwrap();
        let work = self.work.clone();
        let mut args = vec!["record", "--premise", claim];
        if let Some(parent) = parent {
            args.extend(["--parent", parent]);
        }
        self.call(&work, &args)
    }

    fn score(&mut self, variant: &str, key: &str, value: f64) -> Value {
        let work = self.work.clone();
        let metric = format!("tests_passed={value}");
        self.call(
            &work,
            &[
                "score",
                "--variant",
                variant,
                "--key",
                key,
                "--metric",
                &metric,
            ],
        )
    }
}

fn step(reply: &Value) -> &Value {
    let next = reply["next"].as_array().expect("next is an array");
    assert_eq!(next.len(), 1, "{reply}");
    &next[0]
}

#[test]
fn an_agent_following_the_hints_needs_two_calls_per_cycle() {
    let mut agent = Agent::new("effects-loop");
    let mut hint = None::<String>;
    let mut last = String::new();
    for cycle in 1..=3 {
        let recorded = agent.record(&format!("idea {cycle}"), hint.as_deref());
        assert_eq!(recorded["status"], "unmeasured");
        let todo = step(&recorded);
        assert_eq!(todo["do"], "score");
        assert_eq!(todo["metrics"][0], "tests_passed");
        let variant = todo["variant"].as_str().unwrap().to_string();
        let scored = agent.score(&variant, &format!("k{cycle}"), cycle as f64);
        assert_eq!(scored["status"], "on_frontier");
        assert_eq!(scored["entered"], true);
        if cycle > 1 {
            assert_eq!(scored["beat"][0], last.as_str(), "{scored}");
        }
        let onward = step(&scored);
        assert_eq!(onward["do"], "record");
        hint = onward["parent"].as_str().map(str::to_string);
        last = variant;
    }
    assert_eq!(agent.calls, 6);
    let work = agent.work.clone();
    let frontier = agent.call(&work, &["frontier"]);
    assert_eq!(frontier["variants"].as_array().unwrap().len(), 1);
}

#[test]
fn a_losing_score_names_who_to_build_on() {
    let mut agent = Agent::new("effects-losing");
    let best = agent.record("strong", None);
    let strong = best["variant"].as_str().unwrap().to_string();
    agent.score(&strong, "k1", 9.0);
    let weak = agent.record("weak", Some(&strong));
    let weak = weak["variant"].as_str().unwrap().to_string();
    let scored = agent.score(&weak, "k2", 2.0);
    assert_eq!(scored["status"], "superseded");
    assert_eq!(scored["entered"], false);
    assert!(scored.get("beat").is_none(), "{scored}");
    let onward = step(&scored);
    assert_eq!(onward["do"], "record");
    assert!(strong.starts_with(onward["parent"].as_str().unwrap()));
}

#[test]
fn a_replayed_score_reports_no_change() {
    let mut agent = Agent::new("effects-replay");
    let recorded = agent.record("idea", None);
    let variant = recorded["variant"].as_str().unwrap().to_string();
    let first = agent.score(&variant, "k1", 4.0);
    assert_eq!(first["entered"], true);
    let again = agent.score(&variant, "k1", 4.0);
    assert_eq!(again["duplicate"], true);
    assert_eq!(again["entered"], false);
    assert!(again.get("beat").is_none(), "{again}");
    assert_eq!(again["status"], "on_frontier");
}

#[test]
fn a_rejection_reports_its_status_and_points_at_the_frontier() {
    let mut agent = Agent::new("effects-reject");
    let work = agent.work.clone();
    let doomed = agent.record("doomed", None);
    let doomed = doomed["variant"].as_str().unwrap().to_string();
    let alone = agent.call(&work, &["reject", "--variant", &doomed, "--reason", "no"]);
    assert_eq!(alone["status"], "rejected");
    assert_eq!(alone["next"].as_array().unwrap().len(), 0, "{alone}");

    let good = agent.record("good", Some(&doomed));
    let good = good["variant"].as_str().unwrap().to_string();
    agent.score(&good, "k1", 3.0);
    let bad = agent.record("bad", Some(&good));
    let bad = bad["variant"].as_str().unwrap().to_string();
    let rejected = agent.call(&work, &["reject", "--variant", &bad, "--reason", "no"]);
    assert_eq!(rejected["status"], "rejected");
    assert_eq!(rejected["rejected"], true);
    let onward = step(&rejected);
    assert_eq!(onward["do"], "record");
    assert!(good.starts_with(onward["parent"].as_str().unwrap()));
}

#[test]
fn the_text_form_carries_the_same_effects_in_the_user_language() {
    let mut agent = Agent::new("effects-text");
    let recorded = agent.record("idea", None);
    let variant = recorded["variant"].as_str().unwrap().to_string();
    let out = Command::new(env!("CARGO_BIN_EXE_parabok"))
        .arg("--repo")
        .arg(&agent.repo)
        .args(["--format", "text", "score", "--variant", &variant])
        .args(["--key", "k1", "--metric", "tests_passed=1"])
        .current_dir(&agent.work)
        .env("LC_ALL", "pt_BR.UTF-8")
        .output()
        .unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.contains("Estado: on_frontier."), "{text}");
    assert!(text.contains("Entrou na fronteira."), "{text}");
    assert!(text.contains("Próximo: registrar a partir de"), "{text}");
}

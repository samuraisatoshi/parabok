// A retried score never duplicates a measurement. obsidian-vault/12-Scope-Docs/CD-PRBK-23-score-idempotente.md
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::thread;

use parabok_app::SeedRequest;
use parabok_cli::{init_at, open_at};
use parabok_domain::{Direction, Hash, MetricSpec};
use rusqlite::Connection;
use serde_json::{Value, json};

fn scratch(name: &str) -> PathBuf {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/parabok-tests")
        .join(name);
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).unwrap();
    path
}

fn campaign(root: &Path, claims: &[&str]) -> (PathBuf, Vec<Hash>) {
    let repo = root.join("repo");
    let app = init_at(&repo).unwrap();
    let ids = claims
        .iter()
        .map(|claim| {
            let name = format!("search-{claim}");
            app.create_campaign(
                &name,
                &[
                    MetricSpec {
                        name: "t".into(),
                        direction: Direction::Higher,
                    },
                    MetricSpec {
                        name: "ms".into(),
                        direction: Direction::Lower,
                    },
                ],
            )
            .unwrap();
            let source = root.join(format!("source-{claim}"));
            fs::create_dir_all(&source).unwrap();
            fs::write(source.join("one.txt"), claim).unwrap();
            app.seed(SeedRequest {
                campaign: name,
                path: source,
                claim: (*claim).into(),
                assumptions: Vec::new(),
                intent: String::new(),
                agent: "agent".into(),
            })
            .unwrap()
            .variant
        })
        .collect();
    (repo, ids)
}

fn run(repo: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_parabok"))
        .arg("--repo")
        .arg(repo)
        .args(args)
        .output()
        .unwrap()
}

fn score(repo: &Path, variant: &Hash, key: &str, t: &str, ms: &str) -> Output {
    run(
        repo,
        &[
            "score",
            "--variant",
            &variant.to_hex(),
            "--key",
            key,
            "--metric",
            &format!("t={t}"),
            "--metric",
            &format!("ms={ms}"),
        ],
    )
}

fn body(out: &Output) -> Value {
    let raw = if out.status.success() {
        &out.stdout
    } else {
        &out.stderr
    };
    serde_json::from_slice(raw).unwrap_or_else(|_| {
        panic!(
            "not json: {} / {}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        )
    })
}

fn trials(repo: &Path, variant: &Hash) -> usize {
    open_at(repo).unwrap().why(variant).unwrap().trials.len()
}

#[test]
fn two_calls_with_one_key_leave_one_measurement_and_the_second_says_duplicate() {
    let (repo, ids) = campaign(&scratch("idem-sequential"), &["a"]);
    let first = body(&score(&repo, &ids[0], "run-1", "5", "20"));
    assert_eq!(first["duplicate"], false);
    let again = score(&repo, &ids[0], "run-1", "5", "20");
    assert!(again.status.success());
    let again = body(&again);
    assert_eq!(again["duplicate"], true);
    assert_eq!(again["trial"], first["trial"]);
    assert_eq!(again["created_at"], first["created_at"]);
    assert_eq!(again["metrics"], json!({"ms": 20.0, "t": 5.0}));
    assert_eq!(trials(&repo, &ids[0]), 1);
}

#[test]
fn ten_processes_with_one_key_leave_one_measurement() {
    let (repo, ids) = campaign(&scratch("idem-parallel-cli"), &["a"]);
    let variant = ids[0];
    let handles: Vec<_> = (0..10)
        .map(|_| {
            let repo = repo.clone();
            thread::spawn(move || body(&score(&repo, &variant, "same", "7", "30")))
        })
        .collect();
    let answers: Vec<Value> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    let stored = answers.iter().filter(|a| a["duplicate"] == false).count();
    assert_eq!(stored, 1, "{answers:?}");
    assert!(answers.iter().all(|a| a["trial"] == answers[0]["trial"]));
    assert_eq!(trials(&repo, &variant), 1);
}

#[test]
fn other_metrics_under_the_same_key_fail_with_idempotency_conflict_and_write_nothing() {
    let (repo, ids) = campaign(&scratch("idem-conflict-cli"), &["a"]);
    assert!(score(&repo, &ids[0], "run-1", "5", "20").status.success());
    let out = score(&repo, &ids[0], "run-1", "6", "20");
    assert_eq!(out.status.code(), Some(1));
    let err = body(&out);
    assert_eq!(err["code"], "idempotency_conflict");
    assert_eq!(err["retryable"], false);
    let report = open_at(&repo).unwrap().why(&ids[0]).unwrap();
    assert_eq!(report.trials.len(), 1);
    assert_eq!(report.trials[0].metrics["t"], 5.0);
}

#[test]
fn the_same_key_on_another_hypothesis_is_a_new_measurement() {
    let (repo, ids) = campaign(&scratch("idem-scope-cli"), &["a", "b"]);
    for id in &ids {
        let out = body(&score(&repo, id, "run-1", "5", "20"));
        assert_eq!(out["duplicate"], false, "{out}");
    }
    assert_eq!(trials(&repo, &ids[0]), 1);
    assert_eq!(trials(&repo, &ids[1]), 1);
}

#[test]
fn a_score_without_a_key_is_refused_before_any_write() {
    let (repo, ids) = campaign(&scratch("idem-no-key"), &["a"]);
    let out = run(
        &repo,
        &[
            "score",
            "--variant",
            &ids[0].to_hex(),
            "--metric",
            "t=1",
            "--metric",
            "ms=1",
        ],
    );
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(body(&out)["code"], "invalid_usage");
    assert_eq!(trials(&repo, &ids[0]), 0);
}

#[test]
fn a_malformed_key_is_invalid_input_and_writes_nothing() {
    let (repo, ids) = campaign(&scratch("idem-bad-key"), &["a"]);
    let out = score(&repo, &ids[0], "has space", "1", "1");
    assert_eq!(out.status.code(), Some(1));
    let err = body(&out);
    assert_eq!(err["code"], "invalid_input");
    assert_eq!(err["context"]["argument"], "key");
    assert_eq!(trials(&repo, &ids[0]), 0);
}

#[test]
fn a_store_made_before_the_key_columns_scores_with_a_key_from_then_on() {
    let (repo, ids) = campaign(&scratch("idem-old-store"), &["a"]);
    assert!(score(&repo, &ids[0], "before", "1", "1").status.success());
    {
        let raw = Connection::open(repo.join(".parabok/graph.sqlite")).unwrap();
        raw.execute_batch(
            "DROP INDEX idx_trials_idem; ALTER TABLE trials DROP COLUMN idem_key; ALTER TABLE trials DROP COLUMN metrics_digest;",
        )
        .unwrap();
    }
    assert_eq!(trials(&repo, &ids[0]), 1);
    let first = body(&score(&repo, &ids[0], "after", "2", "2"));
    assert_eq!(first["duplicate"], false);
    let again = body(&score(&repo, &ids[0], "after", "2", "2"));
    assert_eq!(again["duplicate"], true);
    assert_eq!(trials(&repo, &ids[0]), 2);
}

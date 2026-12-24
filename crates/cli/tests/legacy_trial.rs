// A store holding a -0.0 trial from 0.1.2 reads again: obsidian-vault/12-Scope-Docs/CD-PRBK-31-reparo-de-trial-com-zero-negativo.md
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use parabok_app::SeedRequest;
use parabok_cli::init_at;
use parabok_domain::{Direction, Hash, MetricSpec};
use rusqlite::Connection;
use serde_json::Value;

const NONCE: u64 = 7;

fn run(repo: &Path, args: &[&str], envs: &[(&str, &str)]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_parabok"))
        .arg("--repo")
        .arg(repo)
        .args(args)
        .envs(envs.iter().copied())
        .output()
        .unwrap()
}

fn json(out: &Output) -> Value {
    serde_json::from_slice(&out.stdout).unwrap_or_else(|_| {
        panic!(
            "not json: {} / {}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        )
    })
}

// A repo whose only trial carries the id 0.1.2 gave to a score of -0.0.
fn legacy_repo(name: &str) -> (PathBuf, String, String) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/parabok-tests")
        .join(name);
    let _ = fs::remove_dir_all(&root);
    let repo = root.join("repo");
    let source = root.join("source");
    fs::create_dir_all(&source).unwrap();
    fs::write(source.join("one.txt"), "one").unwrap();
    let app = init_at(&repo).unwrap();
    app.create_campaign(
        "search",
        &[MetricSpec {
            name: "m".into(),
            direction: Direction::Higher,
        }],
    )
    .unwrap();
    let seeded = app
        .seed(SeedRequest {
            campaign: "search".into(),
            path: source,
            claim: "base".into(),
            assumptions: Vec::new(),
            intent: String::new(),
            agent: "agent".into(),
        })
        .unwrap();
    let variant = seeded.variant;
    let id = old_id(variant, NONCE, "m", -0.0);
    let conn = Connection::open(repo.join(".parabok/graph.sqlite")).unwrap();
    conn.execute(
        "INSERT INTO trials(id, variant, nonce, created_at) VALUES (?1, ?2, ?3, 42)",
        rusqlite::params![id.to_hex(), variant.to_hex(), NONCE as i64],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO trial_metrics(trial, name, value) VALUES (?1, 'm', ?2)",
        rusqlite::params![id.to_hex(), -0.0f64],
    )
    .unwrap();
    (repo, variant.to_hex(), id.to_hex())
}

fn old_id(variant: Hash, nonce: u64, name: &str, value: f64) -> Hash {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(variant.as_bytes());
    bytes.extend_from_slice(&nonce.to_le_bytes());
    bytes.extend_from_slice(&1u32.to_le_bytes());
    bytes.extend_from_slice(&(name.len() as u32).to_le_bytes());
    bytes.extend_from_slice(name.as_bytes());
    bytes.extend_from_slice(&value.to_le_bytes());
    Hash::trial(&bytes)
}

fn trial_ids(repo: &Path) -> Vec<String> {
    let conn = Connection::open(repo.join(".parabok/graph.sqlite")).unwrap();
    let mut stmt = conn.prepare("SELECT id FROM trials").unwrap();
    stmt.query_map([], |row| row.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

#[test]
fn every_read_works_on_a_store_with_a_legacy_trial() {
    let (repo, variant, old) = legacy_repo("legacy-trial-reads");
    for args in [
        vec!["why", variant.as_str()],
        vec!["frontier", "--campaign", "search"],
        vec!["compare", variant.as_str(), variant.as_str()],
        vec!["recall", "--query", "base"],
    ] {
        let out = run(&repo, &args, &[]);
        assert!(
            out.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(
            json(&out).get("error").is_none(),
            "{args:?}: {}",
            json(&out)
        );
    }
    let why = json(&run(&repo, &["why", &variant], &[]));
    let value = why["trials"][0]["metrics"]["m"].as_f64().unwrap();
    assert_eq!(value.to_bits(), 0.0f64.to_bits(), "stored value {value:?}");
    let ids = trial_ids(&repo);
    assert_eq!(ids.len(), 1);
    assert_ne!(ids[0], old, "the legacy id was not mended");
}

#[test]
fn a_read_blocked_past_the_bound_fails_with_store_busy_and_changes_nothing() {
    let (repo, variant, old) = legacy_repo("legacy-trial-busy");
    let holder = Connection::open(repo.join(".parabok/graph.sqlite")).unwrap();
    holder.execute_batch("BEGIN IMMEDIATE").unwrap();
    let envs = [
        ("PARABOK_BUSY_TIMEOUT_MS", "200"),
        ("PARABOK_BUSY_RETRIES", "2"),
        ("PARABOK_BUSY_TOTAL_MS", "600"),
    ];
    let out = run(&repo, &["why", &variant], &envs);
    holder.execute_batch("ROLLBACK").unwrap();
    assert_eq!(out.status.code(), Some(1));
    let body: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(body["code"], "store_busy");
    assert_eq!(body["retryable"], true);
    assert_eq!(trial_ids(&repo), vec![old]);
    let again = run(&repo, &["why", &variant], &[]);
    assert!(
        again.status.success(),
        "{}",
        String::from_utf8_lossy(&again.stderr)
    );
}

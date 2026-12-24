// Many processes write one store: obsidian-vault/11-Domain-Reference/parabok-store-busy.md
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

use parabok_app::SeedRequest;
use parabok_cli::{init_at, open_at};
use parabok_domain::{Direction, Hash, MetricSpec};
use serde_json::Value;

const WRITERS: usize = 10;
const CALLS: usize = 30;

fn scratch(name: &str) -> PathBuf {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/parabok-tests")
        .join(name);
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).unwrap();
    path
}

fn campaign_with_variant(root: &Path) -> (PathBuf, Hash) {
    let repo = root.join("repo");
    let source = root.join("source");
    fs::create_dir_all(&source).unwrap();
    fs::write(source.join("one.txt"), "one").unwrap();
    let app = init_at(&repo).unwrap();
    app.create_campaign(
        "search",
        &[MetricSpec {
            name: "t".into(),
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
    (repo, seeded.variant)
}

fn score(repo: &Path, variant: &Hash, value: usize, envs: &[(&str, &str)]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_parabok"))
        .arg("--repo")
        .arg(repo)
        .args(["score", "--variant", &variant.to_hex(), "--key"])
        .arg(format!("w{value}"))
        .arg("--metric")
        .arg(format!("t={value}"))
        .envs(envs.iter().copied())
        .output()
        .unwrap()
}

#[test]
fn ten_writer_processes_store_every_measurement() {
    let root = scratch("parallel-writers");
    let (repo, variant) = campaign_with_variant(&root);
    let handles: Vec<_> = (0..WRITERS)
        .map(|writer| {
            let repo = repo.clone();
            thread::spawn(move || {
                let mut failures = Vec::new();
                for call in 0..CALLS {
                    let out = score(&repo, &variant, writer * 1000 + call, &[]);
                    if !out.status.success() {
                        failures.push(String::from_utf8_lossy(&out.stderr).to_string());
                    }
                }
                failures
            })
        })
        .collect();
    let failures: Vec<String> = handles
        .into_iter()
        .flat_map(|handle| handle.join().unwrap())
        .collect();
    assert!(
        failures.is_empty(),
        "{} of {} calls failed, first: {}",
        failures.len(),
        WRITERS * CALLS,
        failures[0]
    );
    let stored = open_at(&repo).unwrap().why(&variant).unwrap().trials.len();
    assert_eq!(stored, WRITERS * CALLS);
}

#[test]
fn a_write_blocked_past_the_bound_fails_with_store_busy_in_time() {
    let root = scratch("busy-bound");
    let (repo, variant) = campaign_with_variant(&root);
    let holder = rusqlite::Connection::open(repo.join(".parabok/graph.sqlite")).unwrap();
    holder.execute_batch("BEGIN IMMEDIATE").unwrap();
    let envs = [
        ("PARABOK_BUSY_TIMEOUT_MS", "300"),
        ("PARABOK_BUSY_RETRIES", "3"),
        ("PARABOK_BUSY_TOTAL_MS", "1000"),
    ];
    let started = Instant::now();
    let out = score(&repo, &variant, 1, &envs);
    let elapsed = started.elapsed();
    holder.execute_batch("ROLLBACK").unwrap();
    assert_eq!(
        out.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let body: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(body["code"], "store_busy");
    assert_eq!(body["retryable"], true);
    assert!(
        // Windows sleeps in ~15 ms steps, so the wait can end a little before the bound.
        elapsed >= Duration::from_millis(900),
        "gave up early: {elapsed:?}"
    );
    assert!(
        elapsed < Duration::from_millis(2000),
        "gave up late: {elapsed:?}"
    );
    assert_eq!(
        open_at(&repo).unwrap().why(&variant).unwrap().trials.len(),
        0
    );
}

// Keyed trials: lookup and insert are one write. obsidian-vault/13-Formal-Specs/CD-PRBK-23/review/REVIEW.md
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use parabok_domain::{
    CampaignStore, Direction, EdgeKind, ErrorCode, Hash, IdemKey, KeyedInsert, MetricSpec, Premise,
    Trial, TrialStore, Variant, VariantStore,
};
use parabok_store::{init_repo, open_repo};
use rusqlite::Connection;

fn repo(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/parabok-tests")
        .join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn variant(claim: &str) -> Variant {
    Variant {
        tree: Hash::tree(claim.as_bytes()),
        parents: Vec::new(),
        edge: EdgeKind::Seed,
        premise: Premise {
            claim: claim.into(),
            assumptions: Vec::new(),
            revises: None,
        },
        intent: String::new(),
        agent: "agent".into(),
    }
}

fn seeded(dir: &Path, claims: &[&str]) -> Vec<Hash> {
    let opened = init_repo(dir).unwrap();
    opened
        .graph
        .insert_campaign(
            "c",
            &[MetricSpec {
                name: "m".into(),
                direction: Direction::Higher,
            }],
            1,
        )
        .unwrap();
    claims
        .iter()
        .map(|claim| {
            opened
                .graph
                .insert_variant("c", &variant(claim), 1)
                .unwrap()
        })
        .collect()
}

fn trial(variant: Hash, nonce: u64, value: f64) -> Trial {
    Trial {
        variant,
        nonce,
        metrics: BTreeMap::from([("m".to_string(), value)]),
    }
}

fn key(raw: &str) -> IdemKey {
    IdemKey::parse(raw).unwrap()
}

fn rows(dir: &Path) -> i64 {
    Connection::open(dir.join(".parabok/graph.sqlite"))
        .unwrap()
        .query_row("SELECT COUNT(*) FROM trials", [], |row| row.get(0))
        .unwrap()
}

#[test]
fn a_repeated_key_with_equal_metrics_returns_the_original_row() {
    let dir = repo("idem-duplicate");
    let v = seeded(&dir, &["a"])[0];
    let graph = open_repo(&dir).unwrap().graph;
    let first = trial(v, 1, 0.0);
    let id = match graph
        .insert_keyed_trial(&first, &key("run-1"), 100)
        .unwrap()
    {
        KeyedInsert::Stored(id) => id,
        other => panic!("{other:?}"),
    };
    let retry = trial(v, 2, -0.0);
    match graph
        .insert_keyed_trial(&retry, &key("run-1"), 900)
        .unwrap()
    {
        KeyedInsert::Duplicate { id: seen, stored } => {
            assert_eq!(seen, id);
            assert_eq!(stored.created_at, 100);
            assert_eq!(stored.trial, first);
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(rows(&dir), 1);
}

#[test]
fn a_repeated_key_with_other_metrics_is_a_conflict_and_writes_nothing() {
    let dir = repo("idem-conflict");
    let v = seeded(&dir, &["a"])[0];
    let graph = open_repo(&dir).unwrap().graph;
    graph
        .insert_keyed_trial(&trial(v, 1, 1.0), &key("run-1"), 100)
        .unwrap();
    let err = graph
        .insert_keyed_trial(&trial(v, 2, 2.0), &key("run-1"), 200)
        .unwrap_err();
    assert_eq!(err.code(), ErrorCode::IdempotencyConflict);
    assert!(!err.code().retryable());
    assert_eq!(rows(&dir), 1);
    let kept = graph.trials_of(&v).unwrap();
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].trial.metrics["m"], 1.0);
}

#[test]
fn the_same_key_on_another_hypothesis_is_a_new_measurement() {
    let dir = repo("idem-scope");
    let v = seeded(&dir, &["a", "b"]);
    let graph = open_repo(&dir).unwrap().graph;
    for (n, hypothesis) in v.iter().enumerate() {
        let out = graph
            .insert_keyed_trial(&trial(*hypothesis, n as u64, 1.0), &key("run-1"), 10)
            .unwrap();
        assert!(matches!(out, KeyedInsert::Stored(_)), "{out:?}");
    }
    assert_eq!(rows(&dir), 2);
}

#[test]
fn keyless_trials_still_append_every_time() {
    let dir = repo("idem-keyless");
    let v = seeded(&dir, &["a"])[0];
    let graph = open_repo(&dir).unwrap().graph;
    for nonce in 0..3 {
        graph.insert_trial(&trial(v, nonce, 1.0), 10).unwrap();
    }
    graph
        .insert_keyed_trial(&trial(v, 9, 1.0), &key("k"), 10)
        .unwrap();
    assert_eq!(rows(&dir), 4);
}

#[test]
fn ten_connections_with_one_key_leave_one_row() {
    let dir = repo("idem-parallel");
    let v = seeded(&dir, &["a"])[0];
    let handles: Vec<_> = (0..10u64)
        .map(|n| {
            let dir = dir.clone();
            thread::spawn(move || {
                let graph = open_repo(&dir).unwrap().graph;
                graph
                    .insert_keyed_trial(&trial(v, n, 1.0), &key("same"), 10 + n as i64)
                    .unwrap()
            })
        })
        .collect();
    let outcomes: Vec<_> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    let stored = outcomes
        .iter()
        .filter(|o| matches!(o, KeyedInsert::Stored(_)))
        .count();
    assert_eq!(stored, 1, "{outcomes:?}");
    assert_eq!(rows(&dir), 1);
}

#[test]
fn a_store_made_before_the_key_columns_opens_keeps_its_trials_and_enforces_keys() {
    let dir = repo("idem-migration");
    let v = seeded(&dir, &["a"])[0];
    let legacy = trial(v, 7, 3.0);
    open_repo(&dir)
        .unwrap()
        .graph
        .insert_trial(&legacy, 5)
        .unwrap();
    {
        let raw = Connection::open(dir.join(".parabok/graph.sqlite")).unwrap();
        raw.execute_batch(
            "DROP INDEX idx_trials_idem; ALTER TABLE trials DROP COLUMN idem_key; ALTER TABLE trials DROP COLUMN metrics_digest;",
        )
        .unwrap();
    }
    let graph = open_repo(&dir).unwrap().graph;
    let kept = graph.trials_of(&v).unwrap();
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].trial, legacy);
    graph
        .insert_keyed_trial(&trial(v, 8, 1.0), &key("k"), 6)
        .unwrap();
    let again = graph
        .insert_keyed_trial(&trial(v, 9, 1.0), &key("k"), 7)
        .unwrap();
    assert!(matches!(again, KeyedInsert::Duplicate { .. }), "{again:?}");
    assert_eq!(rows(&dir), 2);
}

#[test]
fn opening_a_store_does_not_wait_for_a_writer() {
    let dir = repo("idem-open-no-write");
    seeded(&dir, &["a"]);
    let holder = Connection::open(dir.join(".parabok/graph.sqlite")).unwrap();
    holder.execute_batch("BEGIN IMMEDIATE").unwrap();
    let started = Instant::now();
    open_repo(&dir).unwrap();
    let waited = started.elapsed();
    holder.execute_batch("ROLLBACK").unwrap();
    assert!(
        waited < Duration::from_millis(1000),
        "open waited {waited:?}"
    );
}

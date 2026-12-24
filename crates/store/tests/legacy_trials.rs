// A trial scored as -0.0 before 0.2.0 mends on read. obsidian-vault/12-Scope-Docs/CD-PRBK-31-reparo-de-trial-com-zero-negativo.md
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use parabok_domain::{
    CampaignStore, Direction, EdgeKind, ErrorCode, Hash, MetricSpec, Premise, Trial, TrialStore,
    Variant, VariantStore,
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

fn seeded(dir: &Path) -> Hash {
    let opened = init_repo(dir).unwrap();
    let schema: Vec<MetricSpec> = ["a", "b"]
        .iter()
        .map(|name| MetricSpec {
            name: (*name).into(),
            direction: Direction::Higher,
        })
        .collect();
    opened.graph.insert_campaign("c", &schema, 1).unwrap();
    let variant = Variant {
        tree: Hash::tree(b"t"),
        parents: Vec::new(),
        edge: EdgeKind::Seed,
        premise: Premise {
            claim: "claim".into(),
            assumptions: Vec::new(),
            revises: None,
        },
        intent: String::new(),
        agent: "agent".into(),
    };
    opened.graph.insert_variant("c", &variant, 1).unwrap()
}

fn raw(dir: &Path) -> Connection {
    Connection::open(dir.join(".parabok/graph.sqlite")).unwrap()
}

// The id 0.1.2 gave: the metric bytes exactly as scored, sign of zero included.
fn old_id(variant: Hash, nonce: u64, scored: &[(&str, f64)]) -> Hash {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(variant.as_bytes());
    bytes.extend_from_slice(&nonce.to_le_bytes());
    bytes.extend_from_slice(&(scored.len() as u32).to_le_bytes());
    for (name, value) in scored {
        bytes.extend_from_slice(&(name.len() as u32).to_le_bytes());
        bytes.extend_from_slice(name.as_bytes());
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    Hash::trial(&bytes)
}

// Writes a row the way 0.1.2 did: its id, and the metrics through SQLite.
fn plant(
    dir: &Path,
    id: Hash,
    variant: Hash,
    nonce: u64,
    created_at: i64,
    metrics: &[(&str, f64)],
) {
    let conn = raw(dir);
    conn.execute(
        "INSERT INTO trials(id, variant, nonce, created_at) VALUES (?1, ?2, ?3, ?4)",
        rusqlite::params![id.to_hex(), variant.to_hex(), nonce as i64, created_at],
    )
    .unwrap();
    for (name, value) in metrics {
        conn.execute(
            "INSERT INTO trial_metrics(trial, name, value) VALUES (?1, ?2, ?3)",
            rusqlite::params![id.to_hex(), name, value],
        )
        .unwrap();
    }
}

fn plant_legacy(
    dir: &Path,
    variant: Hash,
    nonce: u64,
    created_at: i64,
    scored: &[(&str, f64)],
) -> Hash {
    let id = old_id(variant, nonce, scored);
    plant(dir, id, variant, nonce, created_at, scored);
    id
}

fn version(conn: &Connection) -> i64 {
    conn.query_row("PRAGMA data_version", [], |row| row.get(0))
        .unwrap()
}

fn ids(dir: &Path) -> Vec<String> {
    let conn = raw(dir);
    let mut stmt = conn.prepare("SELECT id FROM trials ORDER BY id").unwrap();
    stmt.query_map([], |row| row.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

fn foreign_key_violations(dir: &Path) -> usize {
    let conn = raw(dir);
    let mut stmt = conn.prepare("PRAGMA foreign_key_check").unwrap();
    stmt.query_map([], |_| Ok(())).unwrap().count()
}

fn trial(variant: Hash, nonce: u64, pairs: &[(&str, f64)]) -> Trial {
    Trial {
        variant,
        nonce,
        metrics: pairs
            .iter()
            .map(|(k, v)| (k.to_string(), *v))
            .collect::<BTreeMap<_, _>>(),
    }
}

#[test]
fn a_legacy_trial_reads_again_and_keeps_what_it_held() {
    let dir = repo("legacy-reads");
    let v = seeded(&dir);
    let old = plant_legacy(&dir, v, 7, 42, &[("a", -0.0), ("b", 5.0)]);
    let graph = open_repo(&dir).unwrap().graph;
    let stored = graph.trials_of(&v).unwrap();
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0].created_at, 42);
    assert_eq!(stored[0].trial, trial(v, 7, &[("a", 0.0), ("b", 5.0)]));
    let canonical = stored[0].trial.id().to_hex();
    assert_ne!(canonical, old.to_hex());
    assert_eq!(ids(&dir), vec![canonical]);
    assert_eq!(foreign_key_violations(&dir), 0);
    let conn = raw(&dir);
    let metrics: i64 = conn
        .query_row("SELECT COUNT(*) FROM trial_metrics", [], |row| row.get(0))
        .unwrap();
    assert_eq!(metrics, 2);
}

#[test]
fn the_same_read_again_writes_nothing() {
    let dir = repo("legacy-idempotent");
    let v = seeded(&dir);
    plant_legacy(&dir, v, 7, 42, &[("a", -0.0), ("b", 5.0)]);
    let graph = open_repo(&dir).unwrap().graph;
    let observer = raw(&dir);
    let before = version(&observer);
    graph.trials_of(&v).unwrap();
    let healed = version(&observer);
    assert_ne!(before, healed, "the first read must write");
    graph.trials_of(&v).unwrap();
    graph.trials_of(&v).unwrap();
    assert_eq!(version(&observer), healed);
}

#[test]
fn opening_a_store_with_a_legacy_trial_writes_nothing_and_does_not_wait() {
    let dir = repo("legacy-open");
    let v = seeded(&dir);
    let old = plant_legacy(&dir, v, 7, 42, &[("a", -0.0), ("b", 5.0)]);
    let observer = raw(&dir);
    let before = version(&observer);
    let holder = raw(&dir);
    holder.execute_batch("BEGIN IMMEDIATE").unwrap();
    let started = Instant::now();
    open_repo(&dir).unwrap();
    let waited = started.elapsed();
    holder.execute_batch("ROLLBACK").unwrap();
    assert!(
        waited < Duration::from_millis(1000),
        "open waited {waited:?}"
    );
    assert_eq!(version(&observer), before);
    assert_eq!(ids(&dir), vec![old.to_hex()]);
}

#[test]
fn a_read_of_healthy_trials_does_not_take_the_write_lock() {
    let dir = repo("legacy-healthy");
    let v = seeded(&dir);
    let graph = open_repo(&dir).unwrap().graph;
    graph
        .insert_trial(&trial(v, 1, &[("a", 0.0), ("b", 2.0)]), 5)
        .unwrap();
    let holder = raw(&dir);
    holder.execute_batch("BEGIN IMMEDIATE").unwrap();
    let started = Instant::now();
    let stored = graph.trials_of(&v).unwrap();
    let waited = started.elapsed();
    holder.execute_batch("ROLLBACK").unwrap();
    assert_eq!(stored.len(), 1);
    assert!(
        waited < Duration::from_millis(1000),
        "read waited {waited:?}"
    );
}

#[test]
fn a_legacy_trial_an_old_binary_writes_later_mends_on_the_next_read() {
    let dir = repo("legacy-again");
    let v = seeded(&dir);
    plant_legacy(&dir, v, 1, 10, &[("a", -0.0), ("b", 1.0)]);
    let graph = open_repo(&dir).unwrap().graph;
    assert_eq!(graph.trials_of(&v).unwrap().len(), 1);
    plant_legacy(&dir, v, 2, 20, &[("a", 0.0), ("b", -0.0)]);
    let stored = graph.trials_of(&v).unwrap();
    assert_eq!(stored.len(), 2);
    for row in &stored {
        assert!(ids(&dir).contains(&row.trial.id().to_hex()));
    }
    assert_eq!(foreign_key_violations(&dir), 0);
}

#[test]
fn an_unexplained_mismatch_is_never_touched_and_does_not_suggest_a_repair() {
    let dir = repo("legacy-unexplained");
    let v = seeded(&dir);
    // The id was made from b = 6.0; the row says 5.0.
    let bad = old_id(v, 7, &[("a", -0.0), ("b", 6.0)]);
    plant(&dir, bad, v, 7, 42, &[("a", 0.0), ("b", 5.0)]);
    let graph = open_repo(&dir).unwrap().graph;
    let observer = raw(&dir);
    let before = version(&observer);
    let err = graph.trials_of(&v).unwrap_err();
    assert_eq!(err.code(), ErrorCode::IntegrityFailure);
    let text = format!("{err:?}");
    assert!(!text.contains("repair"), "{text}");
    assert_eq!(version(&observer), before);
    assert_eq!(ids(&dir), vec![bad.to_hex()]);
}

#[test]
fn a_legacy_trial_beside_an_unexplained_one_still_mends() {
    let dir = repo("legacy-mixed");
    let v = seeded(&dir);
    let bad = old_id(v, 8, &[("a", 0.0), ("b", 6.0)]);
    plant(&dir, bad, v, 8, 43, &[("a", 0.0), ("b", 5.0)]);
    let old = plant_legacy(&dir, v, 7, 42, &[("a", -0.0), ("b", 5.0)]);
    let graph = open_repo(&dir).unwrap().graph;
    let err = graph.trials_of(&v).unwrap_err();
    assert_eq!(err.code(), ErrorCode::IntegrityFailure);
    let now = ids(&dir);
    assert!(now.contains(&bad.to_hex()));
    assert!(!now.contains(&old.to_hex()));
    assert_eq!(now.len(), 2);
}

#[test]
fn a_legacy_trial_whose_canonical_id_is_held_by_an_identical_trial_merges_into_it() {
    let dir = repo("legacy-merge");
    let v = seeded(&dir);
    let graph = open_repo(&dir).unwrap().graph;
    let survivor = trial(v, 7, &[("a", 0.0), ("b", 5.0)]);
    graph.insert_trial(&survivor, 100).unwrap();
    plant_legacy(&dir, v, 7, 50, &[("a", -0.0), ("b", 5.0)]);
    let stored = graph.trials_of(&v).unwrap();
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0].created_at, 100);
    assert_eq!(stored[0].trial, survivor);
    assert_eq!(ids(&dir), vec![survivor.id().to_hex()]);
    let metrics: i64 = raw(&dir)
        .query_row("SELECT COUNT(*) FROM trial_metrics", [], |row| row.get(0))
        .unwrap();
    assert_eq!(metrics, 2);
    assert_eq!(foreign_key_violations(&dir), 0);
}

#[test]
fn two_legacy_trials_that_differ_only_in_the_sign_of_zero_become_one() {
    let dir = repo("legacy-twins");
    let v = seeded(&dir);
    plant_legacy(&dir, v, 7, 10, &[("a", -0.0), ("b", 0.0)]);
    plant_legacy(&dir, v, 7, 20, &[("a", 0.0), ("b", -0.0)]);
    let graph = open_repo(&dir).unwrap().graph;
    let stored = graph.trials_of(&v).unwrap();
    assert_eq!(stored.len(), 1);
    assert_eq!(ids(&dir).len(), 1);
    assert_eq!(foreign_key_violations(&dir), 0);
}

#[test]
fn a_keyed_legacy_row_is_not_merged() {
    let dir = repo("legacy-keyed");
    let v = seeded(&dir);
    let graph = open_repo(&dir).unwrap().graph;
    graph
        .insert_trial(&trial(v, 7, &[("a", 0.0), ("b", 5.0)]), 100)
        .unwrap();
    let old = plant_legacy(&dir, v, 7, 50, &[("a", -0.0), ("b", 5.0)]);
    raw(&dir)
        .execute(
            "UPDATE trials SET idem_key = 'k', metrics_digest = 'd' WHERE id = ?1",
            [old.to_hex()],
        )
        .unwrap();
    let err = graph.trials_of(&v).unwrap_err();
    assert_eq!(err.code(), ErrorCode::IntegrityFailure);
    assert_eq!(ids(&dir).len(), 2);
}

#[test]
fn a_failure_inside_the_repair_rolls_back_every_rewrite() {
    let dir = repo("legacy-rollback");
    let v = seeded(&dir);
    let first = plant_legacy(&dir, v, 1, 10, &[("a", -0.0), ("b", 1.0)]);
    let second = plant_legacy(&dir, v, 2, 20, &[("a", -0.0), ("b", 2.0)]);
    let canonical_second = trial(v, 2, &[("a", 0.0), ("b", 2.0)]).id();
    raw(&dir)
        .execute_batch(&format!(
            "CREATE TRIGGER boom BEFORE UPDATE ON trials WHEN NEW.id = '{}' BEGIN SELECT RAISE(ABORT, 'boom'); END;",
            canonical_second.to_hex()
        ))
        .unwrap();
    let graph = open_repo(&dir).unwrap().graph;
    let err = graph.trials_of(&v).unwrap_err();
    assert_eq!(err.code(), ErrorCode::Conflict, "{err:?}");
    let mut expect = vec![first.to_hex(), second.to_hex()];
    expect.sort();
    assert_eq!(ids(&dir), expect);
}

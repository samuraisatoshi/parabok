// Promotions only append and refuse off the frontier. obsidian-vault/12-Scope-Docs/CD-PRBK-24-promote-so-da-fronteira.md
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use parabok_domain::{
    Begun, CampaignStore, Direction, EdgeKind, ErrorCode, Hash, MetricSpec, Phase, Premise,
    PromotionKey, PromotionRequest, PromotionStore, Trial, TrialStore, Variant, VariantStore,
};
use parabok_store::{Graph, init_repo};
use rusqlite::Connection;

fn repo(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/parabok-tests")
        .join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

// Two metrics: more `a` is better, less `b` is better.
fn graph(dir: &Path) -> std::sync::Arc<Graph> {
    let opened = init_repo(dir).unwrap();
    let schema = [
        MetricSpec {
            name: "a".into(),
            direction: Direction::Higher,
        },
        MetricSpec {
            name: "b".into(),
            direction: Direction::Lower,
        },
    ];
    opened.graph.insert_campaign("c", &schema, 1).unwrap();
    opened.graph
}

fn variant(graph: &Graph, claim: &str) -> Hash {
    let variant = Variant {
        tree: Hash::tree(b"t"),
        parents: Vec::new(),
        edge: EdgeKind::Seed,
        premise: Premise {
            claim: claim.into(),
            assumptions: Vec::new(),
            revises: None,
        },
        intent: String::new(),
        agent: "agent".into(),
    };
    graph.insert_variant("c", &variant, 1).unwrap()
}

fn score(graph: &Graph, variant: Hash, nonce: u64, a: f64, b: f64) {
    let trial = Trial {
        variant,
        nonce,
        metrics: BTreeMap::from([("a".to_string(), a), ("b".to_string(), b)]),
    };
    graph.insert_trial(&trial, 2).unwrap();
}

fn key(variant: Hash, dest: &str) -> PromotionKey {
    PromotionKey {
        variant,
        dest: dest.into(),
        kind: parabok_domain::DestKind::Git,
    }
}

fn ask(variant: Hash, force: Option<&str>) -> PromotionRequest {
    PromotionRequest {
        key: key(variant, "/work"),
        force_reason: force.map(str::to_string),
    }
}

fn raw(dir: &Path) -> Connection {
    Connection::open(dir.join(".parabok/graph.sqlite")).unwrap()
}

#[test]
fn a_variant_on_the_frontier_begins() {
    let dir = repo("promo-frontier");
    let g = graph(&dir);
    let v = variant(&g, "good");
    score(&g, v, 1, 10.0, 5.0);
    let Begun::Fresh(view) = g.begin_promotion(&ask(v, None), 10).unwrap() else {
        panic!("expected a fresh promotion");
    };
    assert_eq!(view.status, "on_frontier");
    assert!(!view.forced);
    assert_eq!(view.phase, Phase::Pending);
}

#[test]
fn off_the_frontier_is_refused_naming_the_status() {
    let dir = repo("promo-refused");
    let g = graph(&dir);
    let best = variant(&g, "best");
    score(&g, best, 1, 10.0, 1.0);
    let beaten = variant(&g, "beaten");
    score(&g, beaten, 1, 5.0, 4.0);
    let blank = variant(&g, "blank");
    let rejected = variant(&g, "rejected");
    score(&g, rejected, 1, 99.0, 0.0);
    g.reject(&rejected, "bad", 3).unwrap();
    for (target, status) in [
        (beaten, "superseded"),
        (blank, "unmeasured"),
        (rejected, "rejected"),
    ] {
        let err = g.begin_promotion(&ask(target, None), 10).unwrap_err();
        assert_eq!(err.code(), ErrorCode::NotOnFrontier, "{err:?}");
        let context: BTreeMap<_, _> = err.context().iter().cloned().collect();
        assert_eq!(context["status"], status);
        assert_eq!(context["frontier"], best.to_hex());
    }
    let count: i64 = raw(&dir)
        .query_row("SELECT COUNT(*) FROM promotions", [], |row| row.get(0))
        .unwrap();
    assert_eq!(count, 0, "a refusal writes nothing");
}

#[test]
fn a_refusal_lists_at_most_twenty_frontier_ids() {
    let dir = repo("promo-twenty");
    let g = graph(&dir);
    for index in 0..25 {
        let v = variant(&g, &format!("claim {index}"));
        score(&g, v, 1, index as f64, index as f64);
    }
    let blank = variant(&g, "blank");
    let err = g.begin_promotion(&ask(blank, None), 10).unwrap_err();
    let context: BTreeMap<_, _> = err.context().iter().cloned().collect();
    assert_eq!(context["frontier"].split(',').count(), 20);
    assert_eq!(context["frontier_total"], "25");
}

#[test]
fn a_forced_promotion_keeps_the_reason_and_the_status_it_overrode() {
    let dir = repo("promo-forced");
    let g = graph(&dir);
    let best = variant(&g, "best");
    score(&g, best, 1, 10.0, 1.0);
    let beaten = variant(&g, "beaten");
    score(&g, beaten, 1, 5.0, 4.0);
    let begun = g
        .begin_promotion(&ask(beaten, Some("the human wants it")), 10)
        .unwrap();
    let Begun::Fresh(view) = begun else {
        panic!("expected a fresh promotion");
    };
    assert!(view.forced);
    assert_eq!(view.status, "superseded");
    let stored = g.promotions_of(&beaten).unwrap();
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0].reason.as_deref(), Some("the human wants it"));
    assert_eq!(stored[0].status, "superseded");
}

#[test]
fn a_reason_on_a_frontier_variant_is_not_a_force() {
    let dir = repo("promo-reason-on-frontier");
    let g = graph(&dir);
    let v = variant(&g, "good");
    score(&g, v, 1, 10.0, 5.0);
    let Begun::Fresh(view) = g
        .begin_promotion(&ask(v, Some("just in case")), 10)
        .unwrap()
    else {
        panic!("expected a fresh promotion");
    };
    assert!(!view.forced);
    assert_eq!(view.reason, None);
}

#[test]
fn the_decision_taken_at_the_start_survives_later_scores() {
    let dir = repo("promo-decision-stands");
    let g = graph(&dir);
    let v = variant(&g, "good");
    score(&g, v, 1, 10.0, 5.0);
    g.begin_promotion(&ask(v, None), 10).unwrap();
    let rival = variant(&g, "rival");
    score(&g, rival, 1, 20.0, 1.0);
    let Begun::Resume(view) = g.begin_promotion(&ask(v, None), 11).unwrap() else {
        panic!("expected a resume");
    };
    assert_eq!(view.status, "on_frontier");
    assert_eq!(view.at, 10);
}

#[test]
fn the_phases_run_in_order_and_a_finished_promotion_reports_done() {
    let dir = repo("promo-phases");
    let g = graph(&dir);
    let v = variant(&g, "good");
    score(&g, v, 1, 10.0, 5.0);
    let key = key(v, "/work");
    let err = g.record_commit(&key, "abc", 11).unwrap_err();
    assert_eq!(err.code(), ErrorCode::Conflict, "no commit before pending");
    g.begin_promotion(&ask(v, None), 10).unwrap();
    let err = g.finish_promotion(&key, 12).unwrap_err();
    assert_eq!(err.code(), ErrorCode::Conflict, "no done before the commit");
    g.record_commit(&key, "abc", 11).unwrap();
    g.record_commit(&key, "other", 11).unwrap();
    g.finish_promotion(&key, 12).unwrap();
    g.finish_promotion(&key, 13).unwrap();
    let Begun::Done(view) = g.begin_promotion(&ask(v, None), 14).unwrap() else {
        panic!("expected done");
    };
    assert_eq!(
        view.commit.as_deref(),
        Some("abc"),
        "the first commit stands"
    );
    assert_eq!(view.phase, Phase::Done);
    let count: i64 = raw(&dir)
        .query_row("SELECT COUNT(*) FROM promotions", [], |row| row.get(0))
        .unwrap();
    assert_eq!(count, 3, "pending, commit and done, once each");
}

#[test]
fn a_directory_promotion_needs_no_commit() {
    let dir = repo("promo-dir");
    let g = graph(&dir);
    let v = variant(&g, "good");
    score(&g, v, 1, 10.0, 5.0);
    let key = PromotionKey {
        variant: v,
        dest: "/out".into(),
        kind: parabok_domain::DestKind::Dir,
    };
    let request = PromotionRequest {
        key: key.clone(),
        force_reason: None,
    };
    g.begin_promotion(&request, 10).unwrap();
    g.finish_promotion(&key, 11).unwrap();
    assert!(matches!(
        g.begin_promotion(&request, 12).unwrap(),
        Begun::Done(_)
    ));
}

#[test]
fn another_destination_is_another_promotion() {
    let dir = repo("promo-two-dests");
    let g = graph(&dir);
    let v = variant(&g, "good");
    score(&g, v, 1, 10.0, 5.0);
    g.begin_promotion(&ask(v, None), 10).unwrap();
    let other = PromotionRequest {
        key: key(v, "/elsewhere"),
        force_reason: None,
    };
    assert!(matches!(
        g.begin_promotion(&other, 11).unwrap(),
        Begun::Fresh(_)
    ));
    assert_eq!(g.promotions_of(&v).unwrap().len(), 2);
}

#[test]
fn the_table_refuses_update_and_delete() {
    let dir = repo("promo-append-only");
    let g = graph(&dir);
    let v = variant(&g, "good");
    score(&g, v, 1, 10.0, 5.0);
    g.begin_promotion(&ask(v, None), 10).unwrap();
    let conn = raw(&dir);
    let update = conn.execute("UPDATE promotions SET status = 'x'", []);
    assert!(update.unwrap_err().to_string().contains("append-only"));
    let delete = conn.execute("DELETE FROM promotions", []);
    assert!(delete.unwrap_err().to_string().contains("append-only"));
}

#[test]
fn an_unknown_variant_is_not_found() {
    let dir = repo("promo-unknown");
    let g = graph(&dir);
    let err = g
        .begin_promotion(&ask(Hash::blob(b"nope"), None), 10)
        .unwrap_err();
    assert_eq!(err.code(), ErrorCode::VariantNotFound);
}

// The id 0.1.2 gave a trial scored as -0.0: the metric bytes as scored.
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

#[test]
fn a_legacy_trial_in_the_campaign_does_not_stop_a_promotion() {
    let dir = repo("promo-legacy");
    let g = graph(&dir);
    let good = variant(&g, "good");
    score(&g, good, 1, 10.0, 5.0);
    let old = variant(&g, "old");
    let scored = [("a", -0.0), ("b", 9.0)];
    let id = old_id(old, 7, &scored);
    let conn = raw(&dir);
    conn.execute(
        "INSERT INTO trials(id, variant, nonce, created_at) VALUES (?1, ?2, 7, 2)",
        rusqlite::params![id.to_hex(), old.to_hex()],
    )
    .unwrap();
    for (name, value) in scored {
        conn.execute(
            "INSERT INTO trial_metrics(trial, name, value) VALUES (?1, ?2, ?3)",
            rusqlite::params![id.to_hex(), name, value],
        )
        .unwrap();
    }
    let begun = g.begin_promotion(&ask(good, None), 10).unwrap();
    assert!(matches!(begun, Begun::Fresh(_)), "{begun:?}");
}

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use parabok_app::{RecordRequest, SeedRequest};
use parabok_cli::init_at;
use parabok_domain::{Direction, EdgeKind, IdemKey, MetricSpec, ScoreRelation};

fn scratch(name: &str) -> PathBuf {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/parabok-tests")
        .join(name);
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).unwrap();
    path
}

#[test]
fn agent_loop_scores_variants_without_rewriting_siblings() {
    let root = scratch("loop");
    let repo = root.join("repo");
    let source = root.join("source");
    let workspace = root.join("ws");
    let promoted = root.join("promoted");
    let git_dest = root.join("git-dest");
    fs::create_dir_all(source.join("a")).unwrap();
    fs::create_dir_all(source.join("b")).unwrap();
    fs::write(source.join("a/one.txt"), "one-v0").unwrap();
    fs::write(source.join("b/two.txt"), "two").unwrap();

    let app = init_at(&repo).unwrap();
    app.create_campaign(
        "search",
        &[
            MetricSpec {
                name: "tests_passed".into(),
                direction: Direction::Higher,
            },
            MetricSpec {
                name: "latency_ms".into(),
                direction: Direction::Lower,
            },
        ],
    )
    .unwrap();
    let seeded = app
        .seed(SeedRequest {
            campaign: "search".into(),
            path: source.clone(),
            claim: "base cache".into(),
            assumptions: vec!["disk is local".into()],
            intent: "seed".into(),
            agent: "agent".into(),
        })
        .unwrap();
    let seeded_here = app.status(&source).unwrap();
    assert_eq!(seeded_here.clean, 2);
    assert!(seeded_here.dirty.is_empty());
    assert_eq!(seeded_here.hashed, 0);
    let sibling = app
        .read_tree(&seeded.tree)
        .unwrap()
        .into_iter()
        .find(|entry| entry.name == "b")
        .unwrap()
        .hash;
    app.materialize(&seeded.variant, &workspace).unwrap();

    let one = workspace.join("a/one.txt");
    set_unix_mode(&one, 0o000);
    let clean = app.status(&workspace).unwrap();
    assert_eq!(clean.hashed, 0);
    assert!(clean.dirty.is_empty());
    assert_eq!(clean.clean, 2);
    set_unix_mode(&one, 0o644);

    fs::write(&one, "one-v1").unwrap();
    let dirty = app.status(&workspace).unwrap();
    assert_eq!(dirty.hashed, 0);
    assert_eq!(dirty.dirty, vec!["a/one.txt".to_string()]);

    let faster = record(&app, &workspace, "faster cache");
    assert_eq!(faster.hashed, 1);
    assert_eq!(faster.reused, 1);
    let new_sibling = app
        .read_tree(&faster.tree)
        .unwrap()
        .into_iter()
        .find(|entry| entry.name == "b")
        .unwrap()
        .hash;
    assert_eq!(new_sibling, sibling);
    app.score(
        &faster.variant,
        &IdemKey::parse("k1").unwrap(),
        &scores(10.0, 40.0),
    )
    .unwrap();

    fs::write(&one, "one-v2").unwrap();
    let slower = record(&app, &workspace, "slower cache");
    assert_eq!(slower.hashed, 1);
    assert_eq!(slower.reused, 1);
    app.score(
        &slower.variant,
        &IdemKey::parse("k2").unwrap(),
        &scores(10.0, 50.0),
    )
    .unwrap();

    let frontier = app.frontier("search").unwrap();
    assert_eq!(frontier.len(), 1);
    assert_eq!(frontier[0].variant, faster.variant);
    assert!(
        app.recall("search", "faster")
            .unwrap()
            .iter()
            .any(|hit| hit.variant == faster.variant)
    );
    assert_eq!(
        app.why(&faster.variant).unwrap().parents,
        vec![seeded.variant]
    );
    assert_eq!(
        app.backtrack(&faster.variant, None).unwrap().parent,
        Some(seeded.variant)
    );
    let compared = app.compare(&faster.variant, &slower.variant).unwrap();
    assert_eq!(compared.dominance, ScoreRelation::LeftDominates);
    assert!(
        compared
            .diff
            .modified
            .iter()
            .any(|path| path == "a/one.txt")
    );

    app.promote_dest(&faster.variant, &promoted, None).unwrap();
    assert_eq!(
        fs::read_to_string(promoted.join("a/one.txt")).unwrap(),
        "one-v1"
    );
    assert!(
        Command::new("git")
            .arg("init")
            .arg(&git_dest)
            .status()
            .unwrap()
            .success()
    );
    app.promote_git(&faster.variant, &git_dest, None).unwrap();
    let log = Command::new("git")
        .arg("-C")
        .arg(&git_dest)
        .args(["log", "-1", "--format=%s"])
        .output()
        .unwrap();
    assert!(
        String::from_utf8(log.stdout)
            .unwrap()
            .contains("faster cache")
    );
}

fn record(app: &parabok_app::App, workspace: &Path, claim: &str) -> parabok_app::RecordReport {
    app.record(RecordRequest {
        workspace: workspace.to_path_buf(),
        edge: EdgeKind::Mutate,
        claim: claim.into(),
        assumptions: Vec::new(),
        revises: None,
        intent: claim.into(),
        agent: "agent".into(),
        parents: Vec::new(),
    })
    .unwrap()
}

#[test]
fn incomparable_trials_of_one_hypothesis_both_stay_on_the_frontier() {
    let root = scratch("frontier-trials");
    let source = root.join("source");
    fs::create_dir_all(&source).unwrap();
    fs::write(source.join("note.txt"), b"hi").unwrap();
    let app = init_at(&root.join("repo")).unwrap();
    app.create_campaign(
        "trade",
        &[
            MetricSpec {
                name: "tests_passed".into(),
                direction: Direction::Higher,
            },
            MetricSpec {
                name: "latency_ms".into(),
                direction: Direction::Lower,
            },
        ],
    )
    .unwrap();
    let seeded = app
        .seed(SeedRequest {
            campaign: "trade".into(),
            path: source,
            claim: "um nó, dois ensaios".into(),
            assumptions: Vec::new(),
            intent: "seed".into(),
            agent: "agent".into(),
        })
        .unwrap();
    let id = seeded.variant;
    app.score(&id, &IdemKey::parse("k3").unwrap(), &scores(10.0, 10.0))
        .unwrap();
    app.score(&id, &IdemKey::parse("k4").unwrap(), &scores(1.0, 1.0))
        .unwrap();
    app.score(&id, &IdemKey::parse("k5").unwrap(), &scores(0.0, 20.0))
        .unwrap();
    assert_eq!(app.resolve(&id.to_string()).unwrap(), id);
    let rows = app.frontier("trade").unwrap();
    let mine: Vec<_> = rows.iter().filter(|row| row.variant == id).collect();
    assert_eq!(mine.len(), 2, "{rows:?}");
    assert!(
        mine.iter()
            .any(|row| row.metrics.get("tests_passed") == Some(&10.0))
    );
    assert!(
        mine.iter()
            .any(|row| row.metrics.get("latency_ms") == Some(&1.0))
    );
    assert!(
        mine.iter()
            .all(|row| row.metrics.get("tests_passed") != Some(&0.0))
    );
    assert_eq!(app.why(&id).unwrap().trials.len(), 3);
}

#[test]
fn domination_leaves_the_motive_unrecorded() {
    let root = scratch("motive");
    let source = root.join("source");
    let workspace = root.join("ws");
    fs::create_dir_all(&source).unwrap();
    fs::write(source.join("note.txt"), b"hi").unwrap();
    let app = init_at(&root.join("repo")).unwrap();
    app.create_campaign(
        "trade",
        &[MetricSpec {
            name: "tests_passed".into(),
            direction: Direction::Higher,
        }],
    )
    .unwrap();
    let seeded = app
        .seed(SeedRequest {
            campaign: "trade".into(),
            path: source,
            claim: "base".into(),
            assumptions: Vec::new(),
            intent: "seed".into(),
            agent: "agent".into(),
        })
        .unwrap();
    app.materialize(&seeded.variant, &workspace).unwrap();
    fs::write(workspace.join("note.txt"), b"bye").unwrap();
    let child = record(&app, &workspace, "pior");
    let mut better = BTreeMap::new();
    better.insert("tests_passed".into(), 2.0);
    let mut worse = BTreeMap::new();
    worse.insert("tests_passed".into(), 1.0);
    app.score(&seeded.variant, &IdemKey::parse("k6").unwrap(), &better)
        .unwrap();
    app.score(&child.variant, &IdemKey::parse("k7").unwrap(), &worse)
        .unwrap();
    let reading = app.why(&child.variant).unwrap();
    assert!(reading.rejection.is_none());
    assert!(!reading.on_frontier);
    assert_eq!(reading.beaten_by.len(), 1);
    assert_eq!(reading.beaten_by[0].claim, "base");
    assert_eq!(reading.beaten_by[0].gaps[0].name, "tests_passed");
    assert!(app.why(&seeded.variant).unwrap().rejection.is_none());
}

#[test]
fn seed_reports_what_entered_and_what_weighed_more() {
    let root = scratch("seed-weight");
    let source = root.join("source");
    fs::create_dir_all(source.join("lab/reports")).unwrap();
    fs::write(source.join("lab/reports/shot.png"), vec![0; 40]).unwrap();
    fs::write(source.join("note.txt"), b"hi").unwrap();
    fs::write(source.join(".parabokignore"), b"lab/reports\n").unwrap();
    let app = init_at(&root.join("repo")).unwrap();
    app.create_campaign(
        "tree",
        &[MetricSpec {
            name: "n".into(),
            direction: Direction::Higher,
        }],
    )
    .unwrap();
    let seeded = app
        .seed(SeedRequest {
            campaign: "tree".into(),
            path: source,
            claim: "so a nota".into(),
            assumptions: Vec::new(),
            intent: "seed".into(),
            agent: "agent".into(),
        })
        .unwrap();
    assert_eq!(seeded.files, 1);
    assert_eq!(seeded.heaviest.len(), 1);
    assert_eq!(seeded.heaviest[0].path, "note.txt");
    assert_eq!(seeded.heaviest[0].bytes, 2);
}

fn scores(tests_passed: f64, latency_ms: f64) -> BTreeMap<String, f64> {
    BTreeMap::from([
        ("tests_passed".into(), tests_passed),
        ("latency_ms".into(), latency_ms),
    ])
}

#[cfg(unix)]
fn set_unix_mode(path: &Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    let mut perms = fs::metadata(path).unwrap().permissions();
    perms.set_mode(mode);
    fs::set_permissions(path, perms).unwrap();
}

#[cfg(not(unix))]
fn set_unix_mode(_path: &Path, _mode: u32) {}

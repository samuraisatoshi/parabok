// A score of -0.0 must not poison the store: obsidian-vault/13-Formal-Specs/CD-PRBK-23/review/REVIEW.md
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

use parabok_app::SeedRequest;
use parabok_cli::init_at;
use parabok_domain::{Direction, MetricSpec};
use serde_json::Value;

fn run(repo: &PathBuf, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_parabok"))
        .arg("--repo")
        .arg(repo)
        .args(args)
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

#[test]
fn a_negative_zero_score_reads_back_through_why_and_frontier() {
    let root =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/parabok-tests/negative-zero");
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
    let variant = seeded.variant.to_hex();

    let scored = run(
        &repo,
        &[
            "score",
            "--variant",
            &variant,
            "--key",
            "zero",
            "--metric",
            "m=-0.0",
        ],
    );
    assert!(
        scored.status.success(),
        "{}",
        String::from_utf8_lossy(&scored.stderr)
    );

    let why = run(&repo, &["why", &variant]);
    assert!(
        why.status.success(),
        "{}",
        String::from_utf8_lossy(&why.stderr)
    );
    assert!(json(&why).get("error").is_none(), "{}", json(&why));

    let frontier = run(&repo, &["frontier", "--campaign", "search"]);
    assert!(
        frontier.status.success(),
        "{}",
        String::from_utf8_lossy(&frontier.stderr)
    );
    let body = json(&frontier);
    assert!(body.get("error").is_none(), "{body}");
    let value = body["variants"][0]["metrics"]["m"].as_f64().unwrap();
    assert_eq!(
        value.to_bits(),
        0.0f64.to_bits(),
        "stored value is {value:?}"
    );
}

// Verifies multi-trial dominance in `compare` and `why` (`beaten_by`).
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

fn cli(repo: &Path, args: &[&str]) -> Value {
    let out = Command::new(env!("CARGO_BIN_EXE_parabok"))
        .arg("--repo")
        .arg(repo)
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "args={args:?} stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout).unwrap()
}

#[test]
fn why_lists_every_frontier_winner_across_all_undominated_trials() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/parabok-tests/multi-trial-views");
    let _ = fs::remove_dir_all(&root);
    let repo = root.join("repo");
    let work = root.join("work");
    fs::create_dir_all(&work).unwrap();
    fs::write(work.join("a.txt"), "v0").unwrap();

    cli(&repo, &["init"]);
    cli(
        &repo,
        &[
            "campaign",
            "create",
            "tradeoff",
            "--metric",
            "speed:higher",
            "--metric",
            "accuracy:higher",
        ],
    );

    // Multi-trial loser: two incomparable trials (10, 2) and (2, 10).
    let loser = cli(
        &repo,
        &[
            "seed",
            "--path",
            work.to_str().unwrap(),
            "--premise",
            "multi-trial loser",
        ],
    )["variant"]
        .as_str()
        .unwrap()
        .to_string();
    cli(
        &repo,
        &[
            "score",
            "--variant",
            &loser,
            "--key",
            "t1",
            "--metric",
            "speed=10",
            "--metric",
            "accuracy=2",
        ],
    );
    cli(
        &repo,
        &[
            "score",
            "--variant",
            &loser,
            "--key",
            "t2",
            "--metric",
            "speed=2",
            "--metric",
            "accuracy=10",
        ],
    );

    // Winner A dominates trial t1 (speed=20, accuracy=3), not t2.
    fs::write(work.join("a.txt"), "v1").unwrap();
    let win_a = cli(
        &repo,
        &[
            "record",
            "--workspace",
            work.to_str().unwrap(),
            "--premise",
            "winner-speed",
        ],
    )["variant"]
        .as_str()
        .unwrap()
        .to_string();
    cli(
        &repo,
        &[
            "score",
            "--variant",
            &win_a,
            "--key",
            "ka",
            "--metric",
            "speed=20",
            "--metric",
            "accuracy=3",
        ],
    );

    // Winner B dominates trial t2 (speed=3, accuracy=20), not t1.
    fs::write(work.join("a.txt"), "v2").unwrap();
    let win_b = cli(
        &repo,
        &[
            "record",
            "--workspace",
            work.to_str().unwrap(),
            "--premise",
            "winner-accuracy",
        ],
    )["variant"]
        .as_str()
        .unwrap()
        .to_string();
    cli(
        &repo,
        &[
            "score",
            "--variant",
            &win_b,
            "--key",
            "kb",
            "--metric",
            "speed=3",
            "--metric",
            "accuracy=20",
        ],
    );

    let why = cli(&repo, &["why", &loser]);
    assert_eq!(why["on_frontier"], false, "{why}");
    let winners: Vec<&str> = why["beaten_by"]
        .as_array()
        .unwrap()
        .iter()
        .map(|w| w["claim"].as_str().unwrap())
        .collect();
    assert_eq!(winners, vec!["winner-accuracy", "winner-speed"]);

    // Winner A beats only one of loser's two undominated trials -> incomparable as sets.
    let cmp = cli(&repo, &["compare", &win_a, &loser]);
    assert_eq!(cmp["dominance"], "incomparable", "{cmp}");
}

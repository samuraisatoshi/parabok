// Contract tests for `--ref key=value` correlation tags and `parabok export`.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{Value, json};

fn temp_lab(name: &str) -> (PathBuf, PathBuf) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/parabok-tests/refs-export")
        .join(name);
    let _ = fs::remove_dir_all(&root);
    let work = root.join("work");
    fs::create_dir_all(&work).unwrap();
    fs::write(work.join("a.txt"), "baseline").unwrap();
    (root.join("repo"), work)
}

fn cli(repo: &Path, args: &[&str]) -> String {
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
    String::from_utf8(out.stdout).unwrap()
}

fn cli_json(repo: &Path, args: &[&str]) -> Value {
    serde_json::from_str(&cli(repo, args)).unwrap()
}

#[test]
fn refs_do_not_change_hypothesis_identity_hash() {
    let (repo_plain, work_plain) = temp_lab("hash-plain");
    let (repo_tagged, work_tagged) = temp_lab("hash-tagged");
    for repo in [&repo_plain, &repo_tagged] {
        cli_json(repo, &["init"]);
        cli_json(repo, &["campaign", "create", "c", "--metric", "s:higher"]);
    }
    let plain = cli_json(
        &repo_plain,
        &[
            "seed",
            "--path",
            work_plain.to_str().unwrap(),
            "--premise",
            "same premise",
        ],
    );
    let tagged = cli_json(
        &repo_tagged,
        &[
            "seed",
            "--path",
            work_tagged.to_str().unwrap(),
            "--premise",
            "same premise",
            "--ref",
            "card=CD-101",
            "--ref",
            "epic=EP-PRBK-02",
        ],
    );
    assert_eq!(plain["variant"], tagged["variant"]);

    let why_plain = cli_json(&repo_plain, &["why", plain["variant"].as_str().unwrap()]);
    assert!(why_plain.get("refs").is_none(), "{why_plain}");

    let why_tagged = cli_json(&repo_tagged, &["why", tagged["variant"].as_str().unwrap()]);
    assert_eq!(
        why_tagged["refs"],
        json!([
            {"key": "card", "value": "CD-101"},
            {"key": "epic", "value": "EP-PRBK-02"}
        ])
    );
}

#[test]
fn export_emits_filtered_json_and_tsv_for_frontier_rejections_promotions_and_spends() {
    let (repo, work) = temp_lab("full-export");
    cli_json(&repo, &["init"]);
    cli_json(
        &repo,
        &["campaign", "create", "perf", "--metric", "ms:lower"],
    );

    let v1 = cli_json(
        &repo,
        &[
            "seed",
            "--path",
            work.to_str().unwrap(),
            "--premise",
            "baseline",
            "--ref",
            "card=CD-1",
        ],
    )["variant"]
        .as_str()
        .unwrap()
        .to_string();
    cli_json(
        &repo,
        &[
            "score",
            "--variant",
            &v1,
            "--key",
            "k1",
            "--metric",
            "ms=10",
        ],
    );

    fs::write(work.join("a.txt"), "dead-end").unwrap();
    let v2 = cli_json(
        &repo,
        &[
            "record",
            "--workspace",
            work.to_str().unwrap(),
            "--premise",
            "bad idea",
            "--ref",
            "card=CD-2",
        ],
    )["variant"]
        .as_str()
        .unwrap()
        .to_string();
    cli_json(
        &repo,
        &[
            "reject",
            "--variant",
            &v2,
            "--reason",
            "breaks invariant",
            "--ref",
            "session=ses-9",
        ],
    );

    let dest = repo.parent().unwrap().join("promoted");
    cli_json(
        &repo,
        &[
            "promote",
            "--variant",
            &v1,
            "--dest",
            dest.to_str().unwrap(),
            "--ref",
            "release=v1.1",
        ],
    );
    cli_json(
        &repo,
        &[
            "spend",
            "--tokens",
            "500",
            "--note",
            "benchmark",
            "--ref",
            "card=CD-1",
        ],
    );

    let exported = cli_json(&repo, &["export"]);
    assert_eq!(exported["campaigns"], json!(["perf"]));
    assert_eq!(exported["frontier"].as_array().unwrap().len(), 1);
    assert_eq!(exported["rejections"].as_array().unwrap().len(), 1);
    assert_eq!(exported["promotions"].as_array().unwrap().len(), 1);
    assert_eq!(exported["spends"].as_array().unwrap().len(), 1);
    assert_eq!(
        exported["rejections"][0]["refs"],
        json!([
            {"key": "card", "value": "CD-2"},
            {"key": "session", "value": "ses-9"}
        ])
    );

    let only_cd1 = cli_json(&repo, &["export", "--ref", "card=CD-1"]);
    assert_eq!(only_cd1["frontier"].as_array().unwrap().len(), 1);
    assert_eq!(only_cd1["rejections"].as_array().unwrap().len(), 0);
    assert_eq!(only_cd1["promotions"].as_array().unwrap().len(), 1);
    assert_eq!(only_cd1["spends"].as_array().unwrap().len(), 1);

    let future = cli_json(&repo, &["export", "--since", "2099-01-01T00:00:00Z"]);
    assert_eq!(future["rejections"].as_array().unwrap().len(), 0);
    assert_eq!(future["spends"].as_array().unwrap().len(), 0);

    let tsv = cli(&repo, &["export", "--layout", "tsv"]);
    let lines: Vec<&str> = tsv.lines().collect();
    assert_eq!(lines[0], "kind\tcampaign\tid\tcreated_at\tdetail\trefs");
    assert!(
        lines
            .iter()
            .any(|l| l.starts_with("frontier\tperf\t") && l.contains("card=CD-1"))
    );
    assert!(
        lines
            .iter()
            .any(|l| l.starts_with("rejection\tperf\t") && l.contains("session=ses-9"))
    );
    assert!(
        lines
            .iter()
            .any(|l| l.starts_with("promotion\tperf\t") && l.contains("release=v1.1"))
    );
    assert!(
        lines
            .iter()
            .any(|l| l.starts_with("spend\tperf\t") && l.contains("card=CD-1"))
    );
}

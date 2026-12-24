// A store on a network or synced folder warns: obsidian-vault/12-Scope-Docs/CD-PRBK-30-store-compartilhado.md
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use parabok_app::SeedRequest;
use parabok_cli::init_at;
use parabok_domain::{Direction, Hash, MetricSpec};
use serde_json::Value;

fn scratch(name: &str) -> PathBuf {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/parabok-tests")
        .join(name);
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).unwrap();
    path
}

fn store_in(folder: &Path) -> (PathBuf, Hash) {
    let repo = folder.join("repo");
    let source = folder.join("source");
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

fn run(repo: &Path, args: &[&str]) -> Output {
    let out = Command::new(env!("CARGO_BIN_EXE_parabok"))
        .arg("--repo")
        .arg(repo)
        .args(args)
        .env("LC_ALL", "en_US.UTF-8")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    out
}

fn json(out: &Output) -> Value {
    serde_json::from_slice(&out.stdout).unwrap()
}

#[test]
fn a_store_in_a_synced_folder_warns_in_json_and_in_text() {
    let root = scratch("shared-synced");
    let (repo, _) = store_in(&root.join("Dropbox"));

    let value = json(&run(&repo, &["frontier", "--campaign", "search"]));
    let warning = &value["warnings"][0];
    assert_eq!(warning["code"], "shared_folder");
    assert_eq!(warning["kind"], "synced");
    assert_eq!(warning["detail"], "Dropbox");
    assert!(warning["path"].as_str().unwrap().ends_with("repo"));

    let out = run(
        &repo,
        &["--format", "text", "frontier", "--campaign", "search"],
    );
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.contains("synced folder (Dropbox)"), "{text}");
}

#[test]
fn the_text_warning_follows_the_language_of_the_computer() {
    let root = scratch("shared-pt");
    let (repo, _) = store_in(&root.join("OneDrive"));
    let out = Command::new(env!("CARGO_BIN_EXE_parabok"))
        .arg("--repo")
        .arg(&repo)
        .args(["--format", "text", "frontier", "--campaign", "search"])
        .env("LC_ALL", "pt_BR.UTF-8")
        .output()
        .unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.contains("pasta sincronizada"), "{text}");
}

#[test]
fn a_store_on_a_local_folder_has_no_warning() {
    let root = scratch("shared-local");
    let (repo, _) = store_in(&root.join("work"));
    let value = json(&run(&repo, &["frontier", "--campaign", "search"]));
    assert!(value.get("warnings").is_none(), "{value}");
    let out = run(
        &repo,
        &["--format", "text", "frontier", "--campaign", "search"],
    );
    assert!(!String::from_utf8(out.stdout).unwrap().contains("synced"));
    assert!(out.stderr.is_empty());
}

#[test]
fn a_list_result_keeps_its_shape_and_the_warning_goes_to_stderr() {
    let root = scratch("shared-list");
    let (repo, variant) = store_in(&root.join("Dropbox"));
    let id = variant.to_hex();
    let out = run(&repo, &["why", &id, &id]);
    assert!(json(&out).is_array());
    let aside: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(aside["warnings"][0]["code"], "shared_folder");
}

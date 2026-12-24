// Budgeted context views: obsidian-vault/12-Scope-Docs/CD-PRBK-11-context-com-orcamento.md
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use parabok_app::{RecordRequest, SeedRequest};
use parabok_cli::{init_at, open_at};
use parabok_domain::{Direction, EdgeKind, IdemKey, MetricSpec};
use serde_json::Value;

fn scratch(name: &str) -> PathBuf {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/parabok-tests")
        .join(name);
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).unwrap();
    path
}

/// One seed, `children` siblings with real-sized premises, every fifth rejected, every seventh unmeasured.
fn campaign(root: &Path, children: usize) -> PathBuf {
    let repo = root.join("repo");
    let work = root.join("work");
    fs::create_dir_all(&work).unwrap();
    fs::write(work.join("a.txt"), "seed").unwrap();
    let app = init_at(&repo).unwrap();
    app.create_campaign(
        "engine",
        &[MetricSpec {
            name: "tests_passed".into(),
            direction: Direction::Higher,
        }],
    )
    .unwrap();
    let seeded = app
        .seed(SeedRequest {
            campaign: "engine".into(),
            path: work.clone(),
            claim: "the engine skips the cache when a key is missing and this costs time".into(),
            assumptions: vec!["keys are always present".into()],
            intent: String::new(),
            agent: "researcher".into(),
        })
        .unwrap();
    let app = open_at(&repo).unwrap();
    for index in 1..=children {
        fs::write(work.join("a.txt"), format!("change {index}")).unwrap();
        let child = app
            .record(RecordRequest {
                workspace: work.clone(),
                edge: EdgeKind::Mutate,
                claim: format!(
                    "hypothesis {index}: rebuild the cache index before the lookup so a missing key is repaired in place and later reads stay cheap"
                ),
                assumptions: vec![format!("assumption {index}")],
                revises: None,
                intent: String::new(),
                agent: "researcher".into(),
                parents: vec![seeded.variant],
            })
            .unwrap();
        if index % 7 != 0 {
            let key = IdemKey::parse(&format!("k{index}")).unwrap();
            let metrics = BTreeMap::from([("tests_passed".into(), (index % 11) as f64)]);
            app.score(&child.variant, &key, &metrics).unwrap();
        }
        if index % 5 == 0 {
            app.reject(
                &child.variant,
                "the rebuild is slower than the miss it repairs",
            )
            .unwrap();
        }
    }
    repo
}

fn run(repo: &Path, args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_parabok"))
        .arg("--repo")
        .arg(repo)
        .args(args)
        .env("LC_ALL", "en_US.UTF-8")
        .output()
        .unwrap()
}

fn json(repo: &Path, args: &[&str]) -> Value {
    let out = run(repo, args);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout).unwrap()
}

fn bytes(repo: &Path, args: &[&str]) -> usize {
    let out = run(repo, args);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    out.stdout.len()
}

#[test]
fn the_summary_fits_the_budget_at_thirty_and_at_five_hundred_hypotheses() {
    let small = campaign(&scratch("brief-30"), 30);
    let summary = bytes(&small, &["context", "--view", "summary"]);
    let full = bytes(&small, &["context"]);
    assert!(summary <= 8 * 1024, "summary is {summary} bytes");
    assert!(summary * 5 < full, "summary {summary} against full {full}");

    let large = campaign(&scratch("brief-500"), 500);
    let summary = bytes(&large, &["context", "--view", "summary"]);
    assert!(summary <= 16 * 1024, "summary is {summary} bytes at 500");
}

#[test]
fn the_summary_says_what_competes_what_died_and_what_to_measure() {
    let repo = campaign(&scratch("brief-shape"), 30);
    let value = json(&repo, &["context", "--view", "summary"]);
    assert_eq!(value["view"], "summary");
    assert_eq!(value["ids"], "short");
    assert_eq!(value["metrics"][0], "tests_passed:higher");
    let counts = &value["counts"];
    assert_eq!(counts["variants"], 31);
    assert_eq!(counts["rejected"], 6);
    assert_eq!(counts["unmeasured"], 5);
    assert_eq!(
        counts["frontier"].as_u64().unwrap()
            + counts["superseded"].as_u64().unwrap()
            + counts["rejected"].as_u64().unwrap()
            + counts["unmeasured"].as_u64().unwrap(),
        31
    );
    let rejected = &value["rejected"];
    assert_eq!(rejected["cols"][2], "reason");
    assert_eq!(rejected["n"], 6);
    assert_eq!(rejected["rows"].as_array().unwrap().len(), 6);
    assert!(rejected.get("omitted").is_none());
    assert!(rejected["rows"][0][2].as_str().unwrap().contains("slower"));
    let next = value["next"].as_array().unwrap();
    assert_eq!(next.len(), 3);
    assert_eq!(next[0]["do"], "score");
    assert_eq!(next[0]["metrics"][0], "tests_passed");
}

#[test]
fn a_cut_table_declares_its_true_length() {
    let repo = campaign(&scratch("brief-cut"), 30);
    let value = json(&repo, &["context", "--view", "summary", "--limit", "2"]);
    let table = &value["unmeasured"];
    assert_eq!(table["n"], 5);
    assert_eq!(table["omitted"], 3);
    assert_eq!(table["rows"].as_array().unwrap().len(), 2);
    let text = String::from_utf8(
        run(
            &repo,
            &[
                "--format", "text", "context", "--view", "summary", "--limit", "2",
            ],
        )
        .stdout,
    )
    .unwrap();
    assert!(text.contains("more not shown; raise --limit"), "{text}");
}

#[test]
fn every_short_id_is_unique_and_resolves_to_its_hypothesis() {
    let repo = campaign(&scratch("brief-ids"), 30);
    let tree = json(&repo, &["context", "--view", "tree", "--limit", "100"]);
    let rows = tree["hypotheses"]["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 31);
    let mut seen = BTreeSet::new();
    for row in rows {
        let id = row[0].as_str().unwrap();
        assert!(id.len() >= 12 && id.len() < 64, "{id}");
        assert!(seen.insert(id.to_string()), "duplicate {id}");
        let why = json(&repo, &["why", id]);
        assert!(why["variant"].as_str().unwrap().starts_with(id));
    }
    let full = json(
        &repo,
        &[
            "context", "--view", "tree", "--ids", "full", "--limit", "100",
        ],
    );
    assert_eq!(full["ids"], "full");
    assert_eq!(full["hypotheses"]["rows"][0][0].as_str().unwrap().len(), 64);
}

#[test]
fn the_tree_view_links_children_to_parents_and_honors_depth() {
    let repo = campaign(&scratch("brief-tree"), 6);
    let tree = json(&repo, &["context", "--view", "tree", "--limit", "50"]);
    let cols: Vec<&str> = tree["hypotheses"]["cols"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c.as_str().unwrap())
        .collect();
    assert_eq!(
        cols,
        [
            "id",
            "parent",
            "status",
            "edge",
            "tests_passed",
            "by",
            "claim"
        ]
    );
    let rows = tree["hypotheses"]["rows"].as_array().unwrap();
    assert_eq!(rows[0][1], "");
    assert_eq!(rows[0][3], "seed");
    assert_eq!(rows[1][1], rows[0][0]);
    let origin = json(&repo, &["context", "--view", "tree", "--depth", "0"]);
    assert_eq!(origin["hypotheses"]["n"], 1);
}

#[test]
fn the_default_view_is_still_the_full_map() {
    let repo = campaign(&scratch("brief-full"), 3);
    let value = json(&repo, &["context"]);
    assert!(value["graph"].is_array());
    assert!(value.get("view").is_none());
}

#[test]
fn an_option_that_the_view_ignores_is_an_error() {
    let repo = campaign(&scratch("brief-stray"), 2);
    for args in [
        &["context", "--limit", "3"][..],
        &["context", "--view", "summary", "--depth", "1"][..],
        &["context", "--ids", "full"][..],
    ] {
        let out = run(&repo, args);
        assert!(!out.status.success(), "{args:?}");
        let body: Value = serde_json::from_slice(&out.stderr).unwrap();
        assert_eq!(body["code"], "invalid_usage");
        assert!(body["context"]["valid_for"].is_string());
    }
}

#[test]
fn the_text_summary_speaks_the_language_of_the_computer() {
    let repo = campaign(&scratch("brief-text"), 8);
    let out = Command::new(env!("CARGO_BIN_EXE_parabok"))
        .arg("--repo")
        .arg(&repo)
        .args(["--format", "text", "context", "--view", "summary"])
        .env("LC_ALL", "pt_BR.UTF-8")
        .output()
        .unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.contains("na fronteira"), "{text}");
    assert!(text.contains("Próximo: medir"), "{text}");
}

#[test]
fn the_guide_carries_the_summary_of_the_repository_not_the_full_map() {
    let repo = campaign(&scratch("brief-guide"), 30);
    let guide = json(&repo, &["guide"]);
    assert_eq!(guide["read_first"], "context --view summary");
    assert_eq!(guide["this_repo"][0]["view"], "summary");
    assert!(bytes(&repo, &["guide"]) < 16 * 1024);
}

fn mcp_context(repo: &Path, arguments: Value) -> Value {
    use std::io::{BufRead, BufReader, Write};
    use std::process::Stdio;

    let mut child = Command::new(env!("CARGO_BIN_EXE_parabok"))
        .arg("mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = BufReader::new(child.stdout.take().unwrap());
    let mut arguments = arguments;
    arguments["repo"] = Value::String(repo.display().to_string());
    let call = serde_json::json!({
        "jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": {"name": "context", "arguments": arguments}
    });
    writeln!(stdin, "{call}").unwrap();
    stdin.flush().unwrap();
    let mut line = String::new();
    stdout.read_line(&mut line).unwrap();
    let _ = child.kill();
    let _ = child.wait();
    serde_json::from_str(line.trim()).unwrap()
}

#[test]
fn the_mcp_context_tool_answers_with_the_summary_unless_asked_for_more() {
    let repo = campaign(&scratch("brief-mcp"), 12);
    let reply = mcp_context(&repo, serde_json::json!({}));
    assert_eq!(reply["result"]["isError"], false, "{reply}");
    let body: Value =
        serde_json::from_str(reply["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(body["view"], "summary");

    let tree = mcp_context(
        &repo,
        serde_json::json!({"view": "tree", "limit": 3, "depth": 1}),
    );
    let body: Value =
        serde_json::from_str(tree["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(body["hypotheses"]["rows"].as_array().unwrap().len(), 3);

    let full = mcp_context(&repo, serde_json::json!({"view": "full"}));
    let body: Value =
        serde_json::from_str(full["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert!(body["graph"].is_array());

    let wrong = mcp_context(&repo, serde_json::json!({"view": "brief"}));
    assert_eq!(
        wrong["error"]["data"]["code"], "invalid_arguments",
        "{wrong}"
    );
    assert_eq!(
        wrong["error"]["data"]["context"]["valid"],
        "summary tree full"
    );
    let text = mcp_context(&repo, serde_json::json!({"limit": "three"}));
    assert_eq!(text["error"]["data"]["code"], "invalid_arguments", "{text}");
}

// Promote refuses off the frontier and survives a stop. obsidian-vault/12-Scope-Docs/CD-PRBK-24-promote-so-da-fronteira.md
use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::thread;

use parabok_app::{App, RecordRequest, SeedRequest};
use parabok_cli::{init_at, open_at};
use parabok_domain::{Direction, EdgeKind, Hash, IdemKey, MetricSpec};
use rusqlite::Connection;
use serde_json::{Value, json};

fn scratch(name: &str) -> PathBuf {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/parabok-tests")
        .join(name);
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).unwrap();
    path
}

struct Lab {
    repo: PathBuf,
    git: PathBuf,
    best: Hash,
    beaten: Hash,
    rejected: Hash,
    unmeasured: Hash,
}

fn scores(t: f64, ms: f64) -> BTreeMap<String, f64> {
    BTreeMap::from([("t".to_string(), t), ("ms".to_string(), ms)])
}

fn child(app: &App, parent: &Hash, workspace: &Path, text: &str) -> Hash {
    app.materialize(parent, workspace).unwrap();
    fs::write(workspace.join("one.txt"), text).unwrap();
    app.record(RecordRequest {
        workspace: workspace.to_path_buf(),
        edge: EdgeKind::Mutate,
        claim: format!("claim {text}"),
        assumptions: Vec::new(),
        revises: None,
        intent: text.into(),
        agent: "agent".into(),
        parents: Vec::new(),
    })
    .unwrap()
    .variant
}

fn lab(name: &str) -> Lab {
    let root = scratch(name);
    let repo = root.join("repo");
    let app = init_at(&repo).unwrap();
    app.create_campaign(
        "search",
        &[
            MetricSpec {
                name: "t".into(),
                direction: Direction::Higher,
            },
            MetricSpec {
                name: "ms".into(),
                direction: Direction::Lower,
            },
        ],
    )
    .unwrap();
    let source = root.join("source");
    fs::create_dir_all(&source).unwrap();
    fs::write(source.join("one.txt"), "seed").unwrap();
    let seeded = app
        .seed(SeedRequest {
            campaign: "search".into(),
            path: source,
            claim: "seed".into(),
            assumptions: Vec::new(),
            intent: "seed".into(),
            agent: "agent".into(),
        })
        .unwrap()
        .variant;
    let best = child(&app, &seeded, &root.join("w1"), "best");
    let beaten = child(&app, &seeded, &root.join("w2"), "beaten");
    let rejected = child(&app, &seeded, &root.join("w3"), "rejected");
    let unmeasured = child(&app, &seeded, &root.join("w4"), "unmeasured");
    app.score(&seeded, &IdemKey::parse("k0").unwrap(), &scores(1.0, 90.0))
        .unwrap();
    app.score(&best, &IdemKey::parse("k1").unwrap(), &scores(10.0, 10.0))
        .unwrap();
    app.score(&beaten, &IdemKey::parse("k2").unwrap(), &scores(5.0, 20.0))
        .unwrap();
    app.score(
        &rejected,
        &IdemKey::parse("k3").unwrap(),
        &scores(4.0, 30.0),
    )
    .unwrap();
    app.reject(&rejected, "broke the build").unwrap();
    let git = root.join("git-dest");
    assert!(
        Command::new("git")
            .arg("init")
            .arg(&git)
            .output()
            .unwrap()
            .status
            .success()
    );
    Lab {
        repo,
        git,
        best,
        beaten,
        rejected,
        unmeasured,
    }
}

fn run_env(repo: &Path, envs: &[(&str, &str)], args: &[&str]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_parabok"));
    command
        .arg("--repo")
        .arg(repo)
        .args(args)
        .env_remove("PARABOK_FORCE_PROMOTE")
        .stdin(Stdio::null());
    for (key, value) in envs {
        command.env(key, value);
    }
    command.output().unwrap()
}

fn run(repo: &Path, args: &[&str]) -> Output {
    run_env(repo, &[], args)
}

fn body(out: &Output) -> Value {
    let raw = if out.status.success() {
        &out.stdout
    } else {
        &out.stderr
    };
    serde_json::from_slice(raw).unwrap_or_else(|_| {
        panic!(
            "not json: {} / {}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        )
    })
}

fn promote_git(lab: &Lab, variant: &Hash, extra: &[&str], envs: &[(&str, &str)]) -> Output {
    let id = variant.to_hex();
    let git = lab.git.to_string_lossy().to_string();
    let mut args = vec!["promote", "--variant", id.as_str(), "--git", git.as_str()];
    args.extend_from_slice(extra);
    run_env(&lab.repo, envs, &args)
}

fn commits(git: &Path) -> usize {
    let out = Command::new("git")
        .arg("-C")
        .arg(git)
        .args(["log", "--format=%H", "--all"])
        .output()
        .unwrap();
    String::from_utf8_lossy(&out.stdout).lines().count()
}

fn rows(repo: &Path) -> usize {
    let conn = Connection::open(repo.join(".parabok/graph.sqlite")).unwrap();
    conn.query_row("SELECT COUNT(*) FROM promotions", [], |row| {
        row.get::<_, i64>(0)
    })
    .unwrap() as usize
}

#[test]
fn promote_refuses_every_status_off_the_frontier_and_touches_nothing() {
    let lab = lab("pf-refuse");
    for (variant, status) in [
        (&lab.beaten, "superseded"),
        (&lab.rejected, "rejected"),
        (&lab.unmeasured, "unmeasured"),
    ] {
        let git = promote_git(&lab, variant, &[], &[]);
        assert_eq!(git.status.code(), Some(1));
        let err = body(&git);
        assert_eq!(err["code"], "not_on_frontier", "{err}");
        assert_eq!(err["context"]["status"], status, "{err}");
        assert!(
            err["context"]["frontier"]
                .as_str()
                .unwrap()
                .contains(&lab.best.to_hex()),
            "{err}"
        );
        let dest = lab.git.with_file_name(format!("dir-{status}"));
        let dir = run(
            &lab.repo,
            &[
                "promote",
                "--variant",
                &variant.to_hex(),
                "--dest",
                &dest.to_string_lossy(),
            ],
        );
        assert_eq!(body(&dir)["code"], "not_on_frontier");
        assert!(!dest.join("one.txt").exists());
    }
    assert_eq!(commits(&lab.git), 0);
    assert!(!lab.git.join("one.txt").exists());
    assert_eq!(rows(&lab.repo), 0);
}

#[test]
fn force_needs_a_reason_and_a_policy_that_allows_it() {
    let lab = lab("pf-policy");
    let no_reason = promote_git(
        &lab,
        &lab.beaten,
        &["--force"],
        &[("PARABOK_FORCE_PROMOTE", "allow")],
    );
    assert_eq!(body(&no_reason)["code"], "invalid_input");
    let blank = promote_git(
        &lab,
        &lab.beaten,
        &["--force", "--reason", "   "],
        &[("PARABOK_FORCE_PROMOTE", "allow")],
    );
    assert_eq!(body(&blank)["code"], "invalid_input");
    let reason_alone = promote_git(&lab, &lab.beaten, &["--reason", "because"], &[]);
    assert_eq!(body(&reason_alone)["code"], "invalid_input");

    let denied = promote_git(&lab, &lab.beaten, &["--force", "--reason", "need it"], &[]);
    assert_eq!(body(&denied)["code"], "force_denied");
    let explicit = promote_git(
        &lab,
        &lab.beaten,
        &["--force", "--reason", "need it"],
        &[("PARABOK_FORCE_PROMOTE", "deny")],
    );
    assert_eq!(body(&explicit)["code"], "force_denied");
    let no_tty = promote_git(
        &lab,
        &lab.beaten,
        &["--force", "--reason", "need it"],
        &[("PARABOK_FORCE_PROMOTE", "tty")],
    );
    assert_eq!(body(&no_tty)["code"], "force_denied");
    let unknown = promote_git(
        &lab,
        &lab.beaten,
        &["--force", "--reason", "need it"],
        &[("PARABOK_FORCE_PROMOTE", "maybe")],
    );
    assert_eq!(body(&unknown)["code"], "invalid_input");

    assert_eq!(commits(&lab.git), 0);
    assert_eq!(rows(&lab.repo), 0);
}

#[test]
fn an_allowed_force_promotes_and_why_keeps_the_reason_and_the_status_overridden() {
    let lab = lab("pf-force");
    let out = promote_git(
        &lab,
        &lab.beaten,
        &["--force", "--reason", "customer asked for it"],
        &[("PARABOK_FORCE_PROMOTE", "allow")],
    );
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let done = body(&out);
    assert_eq!(done["forced"], true);
    assert_eq!(done["status"], "superseded");
    assert_eq!(done["reason"], "customer asked for it");
    assert_eq!(done["already_promoted"], false);
    assert_eq!(commits(&lab.git), 1);

    let why = body(&run(&lab.repo, &["why", &lab.beaten.to_hex()]));
    let promotions = why["promotions"].as_array().unwrap();
    assert_eq!(promotions.len(), 1, "{why}");
    assert_eq!(promotions[0]["forced"], true);
    assert_eq!(promotions[0]["status"], "superseded");
    assert_eq!(promotions[0]["reason"], "customer asked for it");
    assert_eq!(promotions[0]["phase"], "done");

    let frontier = promote_git(
        &lab,
        &lab.best,
        &["--force", "--reason", "not needed"],
        &[("PARABOK_FORCE_PROMOTE", "allow")],
    );
    let on_frontier = body(&frontier);
    assert_eq!(on_frontier["forced"], false);
    assert_eq!(on_frontier["status"], "on_frontier");
    assert!(on_frontier["reason"].is_null(), "{on_frontier}");
}

#[test]
fn a_repeated_promote_says_already_promoted_and_writes_nothing() {
    let lab = lab("pf-again");
    let first = body(&promote_git(&lab, &lab.best, &[], &[]));
    assert_eq!(first["already_promoted"], false);
    assert!(first["commit"].is_string(), "{first}");
    let again = body(&promote_git(&lab, &lab.best, &[], &[]));
    assert_eq!(again["already_promoted"], true);
    assert_eq!(again["commit"], first["commit"]);
    assert_eq!(commits(&lab.git), 1);
    assert_eq!(rows(&lab.repo), 3);

    let dest = lab.git.with_file_name("dir-dest");
    let id = lab.best.to_hex();
    let args = [
        "promote",
        "--variant",
        id.as_str(),
        "--dest",
        &dest.to_string_lossy(),
    ];
    let one = body(&run(&lab.repo, &args));
    assert_eq!(one["already_promoted"], false);
    fs::write(dest.join("one.txt"), "edited after").unwrap();
    let two = body(&run(&lab.repo, &args));
    assert_eq!(two["already_promoted"], true);
    assert_eq!(
        fs::read_to_string(dest.join("one.txt")).unwrap(),
        "edited after"
    );
}

#[cfg(unix)]
#[test]
fn a_commit_that_fails_leaves_the_promotion_pending_and_the_next_promote_makes_one_commit() {
    use std::os::unix::fs::PermissionsExt;
    let lab = lab("pf-hook");
    let hook = lab.git.join(".git/hooks/pre-commit");
    fs::create_dir_all(hook.parent().unwrap()).unwrap();
    fs::write(&hook, "#!/bin/sh\nexit 1\n").unwrap();
    fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).unwrap();

    let failed = promote_git(&lab, &lab.best, &[], &[]);
    assert!(!failed.status.success());
    assert_eq!(commits(&lab.git), 0);
    let why = body(&run(&lab.repo, &["why", &lab.best.to_hex()]));
    assert_eq!(why["promotions"][0]["phase"], "pending", "{why}");

    fs::remove_file(&hook).unwrap();
    let done = body(&promote_git(&lab, &lab.best, &[], &[]));
    assert_eq!(done["already_promoted"], false);
    assert_eq!(commits(&lab.git), 1);
    let again = body(&promote_git(&lab, &lab.best, &[], &[]));
    assert_eq!(again["already_promoted"], true);
    assert_eq!(commits(&lab.git), 1);
}

#[test]
fn a_stop_after_the_commit_finds_it_by_its_trailer_and_does_not_commit_twice() {
    let lab = lab("pf-stop");
    let first = body(&promote_git(&lab, &lab.best, &[], &[]));
    let commit = first["commit"].as_str().unwrap().to_string();
    {
        // Put the rows back as they were when the process stopped after the commit.
        let conn = Connection::open(lab.repo.join(".parabok/graph.sqlite")).unwrap();
        conn.execute_batch(
            "DROP TRIGGER promotions_no_delete; DELETE FROM promotions WHERE phase <> 'pending';",
        )
        .unwrap();
    }
    assert_eq!(rows(&lab.repo), 1);
    let resumed = body(&promote_git(&lab, &lab.best, &[], &[]));
    assert_eq!(resumed["already_promoted"], false);
    assert_eq!(resumed["commit"], commit.as_str());
    assert_eq!(commits(&lab.git), 1);
    assert_eq!(
        body(&promote_git(&lab, &lab.best, &[], &[]))["already_promoted"],
        true
    );
}

#[test]
fn processes_promoting_one_variant_leave_one_commit() {
    let lab = lab("pf-race");
    let repo = lab.repo.clone();
    let git = lab.git.clone();
    let id = lab.best;
    let handles: Vec<_> = (0..6)
        .map(|_| {
            let repo = repo.clone();
            let git = git.clone();
            thread::spawn(move || {
                run(
                    &repo,
                    &[
                        "promote",
                        "--variant",
                        &id.to_hex(),
                        "--git",
                        &git.to_string_lossy(),
                    ],
                )
            })
        })
        .collect();
    let outs: Vec<Output> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    assert!(outs.iter().any(|out| out.status.success()));
    let trailer = Command::new("git")
        .arg("-C")
        .arg(&lab.git)
        .args(["log", "--format=%H", "--grep", &format!("^variant {id}$")])
        .output()
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&trailer.stdout).lines().count(), 1);
    assert_eq!(commits(&lab.git), 1);
    let last = body(&promote_git(&lab, &lab.best, &[], &[]));
    assert_eq!(last["already_promoted"], true);
}

#[test]
fn why_takes_several_ids_in_order_and_one_id_keeps_its_shape() {
    let lab = lab("pf-why");
    let one = body(&run(&lab.repo, &["why", &lab.best.to_hex()]));
    assert!(one.is_object(), "{one}");
    let many = body(&run(
        &lab.repo,
        &["why", &lab.beaten.to_hex(), &lab.best.to_hex()],
    ));
    let list = many.as_array().unwrap();
    assert_eq!(list.len(), 2);
    assert_eq!(list[0]["variant"], lab.beaten.to_hex());
    assert_eq!(list[1]["variant"], lab.best.to_hex());
    assert_eq!(list[1], one);
}

fn mcp_session(envs: &[(&str, &str)], calls: &[Value]) -> Vec<Value> {
    let mut command = Command::new(env!("CARGO_BIN_EXE_parabok"));
    command
        .arg("mcp")
        .env_remove("PARABOK_FORCE_PROMOTE")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    for (key, value) in envs {
        command.env(key, value);
    }
    let mut child = command.spawn().unwrap();
    {
        let mut stdin = child.stdin.take().unwrap();
        for (index, call) in calls.iter().enumerate() {
            let mut frame = call.clone();
            frame["jsonrpc"] = json!("2.0");
            frame["id"] = json!(index + 1);
            writeln!(stdin, "{frame}").unwrap();
        }
    }
    let out = child.wait_with_output().unwrap();
    String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

#[test]
fn mcp_promote_has_no_force_and_refuses_off_the_frontier_even_when_the_policy_allows() {
    let lab = lab("pf-mcp");
    let answers = mcp_session(
        &[("PARABOK_FORCE_PROMOTE", "allow")],
        &[
            json!({"method": "tools/list", "params": {}}),
            json!({"method": "tools/call", "params": {"name": "promote", "arguments": {
                "repo": lab.repo,
                "variant": lab.beaten.to_hex(),
                "git": lab.git,
                "force": true,
                "reason": "agent wants it"
            }}}),
            json!({"method": "tools/call", "params": {"name": "promote", "arguments": {
                "repo": lab.repo,
                "variant": lab.beaten.to_hex(),
                "git": lab.git
            }}}),
        ],
    );
    let tools = answers[0]["result"]["tools"].as_array().unwrap();
    let promote = tools.iter().find(|tool| tool["name"] == "promote").unwrap();
    let properties = promote["inputSchema"]["properties"].as_object().unwrap();
    assert!(!properties.contains_key("force"), "{properties:?}");
    assert!(!properties.contains_key("reason"), "{properties:?}");
    let refused = &answers[1];
    assert_eq!(refused["error"]["data"]["code"], "invalid_arguments", "{refused}");
    assert_eq!(refused["error"]["data"]["context"]["field"], "force", "{refused}");
    let call = &answers[2]["result"];
    assert_eq!(call["isError"], true, "{call}");
    let text = call["content"][0]["text"].as_str().unwrap();
    let error: Value = serde_json::from_str(text.trim()).unwrap();
    assert_eq!(error["code"], "not_on_frontier", "{text}");
    assert_eq!(commits(&lab.git), 0);
    assert_eq!(rows(&lab.repo), 0);
    let _ = open_at(&lab.repo).unwrap();
}

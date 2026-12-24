// Replays the documented session against golden/session.json (0.1.2, score steps updated by CD-PRBK-23).
// Regenerate: PARABOK_GOLDEN_WRITE=1 [PARABOK_GOLDEN_BIN=path] cargo test -p parabok-cli --test golden_session; keep 0.1.2 error shapes.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{Map, Value, json};

const ERROR_FIELDS_ADDED_AFTER_0_1_2: &[&str] = &["code", "hint", "retryable"];
// Added by CD-PRBK-24 (why, promote) and CD-PRBK-10 (record, score, reject); every 0.1.2 field keeps its value.
const STDOUT_FIELDS_ADDED_AFTER_0_1_2: &[&str] = &[
    "promotions",
    "already_promoted",
    "status",
    "forced",
    "reason",
    "commit",
    "entered",
    "beat",
    "next",
];

struct Session {
    bin: PathBuf,
    dir: PathBuf,
    trials: Vec<String>,
    steps: Vec<Value>,
}

impl Session {
    fn run(&mut self, args: &[&str]) -> Value {
        let out = Command::new(&self.bin)
            .args(args)
            .current_dir(&self.dir)
            .envs(git_identity())
            .output()
            .unwrap();
        let stdout = parse(&out.stdout);
        if let Some(trial) = stdout.get("trial").and_then(Value::as_str) {
            self.trials.push(trial.to_string());
        }
        let step = json!({
            "args": args,
            "exit": out.status.code(),
            "stdout": stdout,
            "stderr": parse(&out.stderr),
        });
        self.steps.push(step.clone());
        step
    }

    fn git(&mut self, args: &[&str]) -> String {
        let out = Command::new("git")
            .args(args)
            .current_dir(&self.dir)
            .envs(git_identity())
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?} failed");
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }
}

fn git_identity() -> Vec<(&'static str, &'static str)> {
    vec![
        ("GIT_AUTHOR_NAME", "golden"),
        ("GIT_AUTHOR_EMAIL", "golden@example.com"),
        ("GIT_COMMITTER_NAME", "golden"),
        ("GIT_COMMITTER_EMAIL", "golden@example.com"),
        ("GIT_AUTHOR_DATE", "2026-01-01T00:00:00Z"),
        ("GIT_COMMITTER_DATE", "2026-01-01T00:00:00Z"),
        ("NO_COLOR", "1"),
    ]
}

fn parse(bytes: &[u8]) -> Value {
    let text = String::from_utf8_lossy(bytes).trim().to_string();
    if text.is_empty() {
        return Value::Null;
    }
    serde_json::from_str(&text).unwrap_or(Value::String(text))
}

fn variant(step: &Value) -> String {
    step["stdout"]["variant"].as_str().unwrap().to_string()
}

fn replay(bin: PathBuf) -> Vec<Value> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/parabok-tests/golden");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("hypothesis")).unwrap();
    let mut s = Session {
        bin,
        dir: dir.clone(),
        trials: Vec::new(),
        steps: Vec::new(),
    };
    s.git(&["init", "-q", "."]);
    s.git(&["config", "commit.gpgsign", "false"]);
    s.git(&["commit", "-q", "--allow-empty", "-m", "init"]);
    fs::write(dir.join("hypothesis/a.txt"), "v1\n").unwrap();
    fs::write(dir.join("hypothesis/b.txt"), "keep\n").unwrap();
    let meta = |premise: &'static str| {
        [
            "--premise",
            premise,
            "--assumption",
            "local disk",
            "--intent",
            "faster",
            "--agent",
            "researcher",
        ]
    };

    s.run(&["init", "--repo", "."]);
    s.run(&[
        "campaign",
        "create",
        "search",
        "--metric",
        "tests_passed:higher",
        "--metric",
        "latency_ms:lower",
    ]);
    let mut seed = vec![
        "seed",
        "--repo",
        ".",
        "--campaign",
        "search",
        "--path",
        "./hypothesis",
    ];
    seed.extend(meta("the cache fits on disk"));
    let seed = variant(&s.run(&seed));
    fs::write(dir.join("hypothesis/a.txt"), "v2\n").unwrap();
    let mut rec = vec![
        "record",
        "--repo",
        ".",
        "--workspace",
        "./hypothesis",
        "--parent",
        &seed,
        "--edge",
        "mutate",
    ];
    rec.extend(meta("the index is a tree"));
    let tree = variant(&s.run(&rec));
    s.run(&[
        "materialize",
        "--repo",
        ".",
        "--variant",
        &seed,
        "--into",
        "./hypothesis",
    ]);
    s.run(&[
        "materialize",
        "--repo",
        ".",
        "--variant",
        &seed,
        "--into",
        "./sibling",
    ]);
    fs::write(dir.join("sibling/a.txt"), "v3\n").unwrap();
    let mut rec = vec![
        "record",
        "--repo",
        ".",
        "--workspace",
        "./sibling",
        "--parent",
        &seed,
        "--edge",
        "mutate",
    ];
    rec.extend(meta("the index is a hash"));
    let hash = variant(&s.run(&rec));

    s.run(&[
        "score",
        "--repo",
        ".",
        "--key",
        "golden-1",
        "--variant",
        &seed,
        "--metric",
        "tests_passed=10",
        "--metric",
        "latency_ms=10",
    ]);
    s.run(&[
        "score",
        "--repo",
        ".",
        "--key",
        "golden-2",
        "--variant",
        &tree,
        "--metric",
        "tests_passed=16",
        "--metric",
        "latency_ms=4",
    ]);
    s.run(&[
        "score",
        "--repo",
        ".",
        "--key",
        "golden-3",
        "--variant",
        &hash,
        "--metric",
        "tests_passed=20",
        "--metric",
        "latency_ms=8",
    ]);
    s.run(&["frontier", "--repo", ".", "--campaign", "search"]);
    s.run(&["why", "--repo", ".", &seed]);
    s.run(&["compare", "--repo", ".", &tree, &hash]);
    s.run(&[
        "recall",
        "--repo",
        ".",
        "--campaign",
        "search",
        "--query",
        "tree",
    ]);
    s.run(&[
        "reject",
        "--repo",
        ".",
        "--variant",
        &hash,
        "--reason",
        "hash breaks ordering",
    ]);
    s.run(&["frontier", "--repo", ".", "--campaign", "search"]);
    s.run(&[
        "spend",
        "--repo",
        ".",
        "--campaign",
        "search",
        "--tokens",
        "15000",
        "--note",
        "session",
        "--agent",
        "researcher",
    ]);
    s.run(&["context", "--repo", ".", "--campaign", "search"]);
    s.run(&[
        "promote",
        "--repo",
        ".",
        "--variant",
        &tree,
        "--dest",
        "./dest",
    ]);
    s.run(&["promote", "--repo", ".", "--variant", &tree, "--git", "."]);
    let promoted = json!({
        "dest_a": fs::read_to_string(dir.join("dest/a.txt")).unwrap(),
        "git_head_a": s.git(&["show", "HEAD:a.txt"]),
        "git_commits": s.git(&["rev-list", "--count", "HEAD"]),
    });
    s.steps
        .push(json!({"args": ["(promoted files)"], "observed": promoted}));

    s.run(&[
        "score",
        "--repo",
        ".",
        "--key",
        "golden-4",
        "--variant",
        "ffffffffffff",
        "--metric",
        "tests_passed=1",
        "--metric",
        "latency_ms=1",
    ]);
    s.run(&[
        "campaign",
        "create",
        "search",
        "--metric",
        "tests_passed:higher",
    ]);
    s.run(&[
        "score",
        "--repo",
        ".",
        "--key",
        "golden-5",
        "--variant",
        &tree,
        "--metric",
        "tests_passed=abc",
    ]);
    s.run(&["why", "--repo", ".", "zz"]);
    s.run(&["frontier", "--repo", ".", "--campaign", "nope"]);
    s.run(&[
        "materialize",
        "--repo",
        ".",
        "--variant",
        &seed,
        "--dest",
        "./x",
    ]);

    let trials = s.trials.clone();
    s.steps
        .iter()
        .map(|step| normalize(step, &trials))
        .collect()
}

fn normalize(value: &Value, trials: &[String]) -> Value {
    match value {
        Value::Object(map) => {
            let mut out = Map::new();
            for (key, item) in map {
                let item = match key.as_str() {
                    "created_at" | "opened_at" => json!(0),
                    "open_for" => json!("OPEN_FOR"),
                    _ => normalize(item, trials),
                };
                out.insert(key.clone(), item);
            }
            Value::Object(out)
        }
        Value::Array(items) => Value::Array(items.iter().map(|i| normalize(i, trials)).collect()),
        Value::String(text) => match trials.iter().position(|t| t == text) {
            Some(n) => json!(format!("trial#{n}")),
            None => value.clone(),
        },
        _ => value.clone(),
    }
}

fn error_matches(golden: &Value, current: &Value) -> bool {
    matches_but_for(golden, current, ERROR_FIELDS_ADDED_AFTER_0_1_2)
}

fn matches_but_for(golden: &Value, current: &Value, added: &[&str]) -> bool {
    let (Some(old), Some(new)) = (golden.as_object(), current.as_object()) else {
        return golden == current;
    };
    old.iter().all(|(k, v)| new.get(k) == Some(v))
        && new
            .keys()
            .all(|k| old.contains_key(k) || added.contains(&k.as_str()))
}

fn golden_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/session.json")
}

#[test]
fn documented_session_matches_the_0_1_2_transcript() {
    let bin = std::env::var("PARABOK_GOLDEN_BIN")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(env!("CARGO_BIN_EXE_parabok")));
    let current = replay(bin);
    if std::env::var("PARABOK_GOLDEN_WRITE").is_ok() {
        fs::create_dir_all(golden_path().parent().unwrap()).unwrap();
        fs::write(
            golden_path(),
            serde_json::to_string_pretty(&current).unwrap() + "\n",
        )
        .unwrap();
        return;
    }
    let golden: Vec<Value> =
        serde_json::from_str(&fs::read_to_string(golden_path()).unwrap()).unwrap();
    assert_eq!(golden.len(), current.len(), "number of steps changed");
    for (old, new) in golden.iter().zip(&current) {
        let label = old["args"].to_string();
        assert_eq!(old["args"], new["args"], "step order changed at {label}");
        assert_eq!(old["exit"], new["exit"], "exit code changed at {label}");
        assert!(
            matches_but_for(
                &old["stdout"],
                &new["stdout"],
                STDOUT_FIELDS_ADDED_AFTER_0_1_2
            ),
            "stdout changed at {label}:\n0.1.2: {}\nnow:   {}",
            old["stdout"],
            new["stdout"]
        );
        assert_eq!(
            old["observed"], new["observed"],
            "promoted files changed at {label}"
        );
        assert!(
            error_matches(&old["stderr"], &new["stderr"]),
            "stderr changed at {label}:\n0.1.2: {}\nnow:   {}",
            old["stderr"],
            new["stderr"]
        );
    }
}

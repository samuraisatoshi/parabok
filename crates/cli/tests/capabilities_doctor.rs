// Contract tests for `parabok capabilities` and `parabok doctor`.
use std::fs;
use std::path::PathBuf;
use std::process::Command;

use serde_json::Value;

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_parabok"))
}

fn temp_dir(name: &str) -> PathBuf {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/parabok-tests")
        .join(name);
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).unwrap();
    path
}

fn run_json(args: &[&str]) -> Value {
    let out = bin().args(args).output().unwrap();
    assert!(
        out.status.success(),
        "args={args:?} stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout).unwrap()
}

#[test]
fn capabilities_reports_version_schema_tools_and_transports() {
    let body = run_json(&["capabilities"]);
    assert_eq!(body["name"], "parabok");
    assert_eq!(body["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(body["store_schema_version"], 2);
    assert_eq!(body["transports"][0], "stdio");
    let tools = body["tools"].as_array().unwrap();
    assert!(tools.iter().any(|t| t == "capabilities"));
    assert!(tools.iter().any(|t| t == "doctor"));
    assert!(tools.iter().any(|t| t == "frontier"));
    let cli_only = body["cli_only"].as_array().unwrap();
    assert!(cli_only.iter().any(|t| t == "mcp"));
    assert!(cli_only.iter().any(|t| t == "setup"));
}

#[test]
fn doctor_passes_on_a_healthy_repository() {
    let repo = temp_dir("doctor-healthy");
    let repo_str = repo.to_str().unwrap();
    run_json(&["--repo", repo_str, "init"]);
    let report = run_json(&["--repo", repo_str, "doctor"]);
    assert_eq!(report["ok"], true, "{report}");
    let checks = report["checks"].as_array().unwrap();
    for expected in [
        "repo_dir",
        "sqlite",
        "object_log",
        "object_lock",
        "shared_folder",
    ] {
        assert!(
            checks
                .iter()
                .any(|c| c["name"] == expected && c["status"] == "ok"),
            "missing ok check {expected}: {report}"
        );
    }
}

#[test]
fn doctor_reports_missing_repo_without_crashing() {
    let empty = temp_dir("doctor-missing");
    let report = run_json(&["--repo", empty.to_str().unwrap(), "doctor"]);
    assert_eq!(report["ok"], false, "{report}");
    assert_eq!(report["checks"][0]["name"], "repo_dir");
    assert_eq!(report["checks"][0]["status"], "fail");
}

#[test]
fn doctor_detects_corrupted_sqlite_and_truncated_object_log_read_only() {
    let repo = temp_dir("doctor-corrupt-log");
    let repo_str = repo.to_str().unwrap();
    run_json(&["--repo", repo_str, "init"]);
    let log = repo.join(".parabok/objects.log");
    let mut bytes = fs::read(&log).unwrap();
    bytes.extend_from_slice(&[0u8, 50, 0, 0, 0, 0, 0, 0, 0, b'x']);
    fs::write(&log, &bytes).unwrap();
    let len_before = fs::metadata(&log).unwrap().len();

    let report = run_json(&["--repo", repo_str, "doctor"]);
    assert_eq!(report["ok"], false, "{report}");
    let log_check = report["checks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == "object_log")
        .unwrap();
    assert_eq!(log_check["status"], "fail", "{report}");
    // Read-only invariant: doctor must not truncate or heal objects.log.
    assert_eq!(fs::metadata(&log).unwrap().len(), len_before);

    let db_repo = temp_dir("doctor-corrupt-sqlite");
    let db_str = db_repo.to_str().unwrap();
    run_json(&["--repo", db_str, "init"]);
    fs::write(db_repo.join(".parabok/graph.sqlite"), b"not sqlite bytes").unwrap();
    let report = run_json(&["--repo", db_str, "doctor"]);
    assert_eq!(report["ok"], false, "{report}");
    let sql_check = report["checks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == "sqlite")
        .unwrap();
    assert_eq!(sql_check["status"], "fail", "{report}");
}

#[cfg(not(any(feature = "web", feature = "tui")))]
#[test]
fn headless_build_reports_headless_feature_and_omits_web_and_tui() {
    let body = run_json(&["capabilities"]);
    let features = body["features"].as_array().unwrap();
    assert!(features.iter().any(|f| f == "headless"), "{body}");
    let cli_only = body["cli_only"].as_array().unwrap();
    assert!(!cli_only.iter().any(|c| c == "web"), "{body}");
    assert!(!cli_only.iter().any(|c| c == "tui"), "{body}");
    let web = bin().arg("web").output().unwrap();
    assert!(!web.status.success(), "headless build must omit `web`");
}

// Read-only repository health diagnostics for CLI and MCP.
use std::path::{Path, PathBuf};

use parabok_domain::{coded, ErrorCode, Result, IO_FAILURE};
use parabok_store::{doctor, find_repo, HealthReport};
use serde_json::{json, Value};

pub fn run(repo: Option<&Path>) -> Result<(Value, String)> {
    let target = resolve(repo)?;
    let report = doctor(&target);
    Ok(render(&report))
}

fn resolve(repo: Option<&Path>) -> Result<PathBuf> {
    if let Some(path) = repo {
        return Ok(path.to_path_buf());
    }
    if let Some(env_path) = crate::mcp_roots::env_repo() {
        return Ok(env_path);
    }
    match find_repo(Path::new(".")) {
        Ok(found) => Ok(found),
        Err(err) if err.code() == ErrorCode::RepoNotFound => std::env::current_dir()
            .map_err(|io| coded(&IO_FAILURE, io.to_string()).ctx("op", "cwd")),
        Err(err) => Err(err),
    }
}

fn render(report: &HealthReport) -> (Value, String) {
    let checks: Vec<Value> = report
        .checks
        .iter()
        .map(|item| {
            json!({
                "name": item.name,
                "status": item.status.as_str(),
                "detail": item.detail,
            })
        })
        .collect();
    let value = json!({
        "ok": report.ok,
        "repo": report.repo.display().to_string(),
        "checks": checks,
    });
    let mut lines = vec![format!(
        "doctor {} ({})",
        if report.ok { "ok" } else { "fail" },
        report.repo.display()
    )];
    for item in &report.checks {
        lines.push(format!(
            "  [{}] {}: {}",
            item.status.as_str(),
            item.name,
            item.detail
        ));
    }
    (value, lines.join("\n"))
}

// Drift guard ensuring docs/contracts/ matches live `parabok capabilities`.
use std::fs;
use std::path::PathBuf;
use std::process::Command;

use serde_json::Value;

const CONTRACT_FILES: [&str; 3] = [
    "docs/contracts/plugin-cli-contract.md",
    "docs/contracts/mcp-transport-and-workspace-contract.md",
    "docs/contracts/governance-export-and-refs-contract.md",
];

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn capabilities() -> Value {
    let out = Command::new(env!("CARGO_BIN_EXE_parabok"))
        .arg("capabilities")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "capabilities failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout).unwrap()
}

fn assert_all_listed(combined: &str, key: &str, items: &Value) {
    let list = items
        .as_array()
        .unwrap_or_else(|| panic!("{key} must be an array"));
    assert!(!list.is_empty(), "{key} must not be empty");
    for item in list {
        let name = item
            .as_str()
            .unwrap_or_else(|| panic!("{key} entry must be string"));
        assert!(
            combined.contains(name),
            "canonical contracts omit {key} entry `{name}`"
        );
    }
}

#[test]
fn canonical_contracts_exist_with_h2_sections_and_cover_capabilities() {
    let root = repo_root();
    let mut combined = String::new();
    for rel in CONTRACT_FILES {
        let path = root.join(rel);
        let text =
            fs::read_to_string(&path).unwrap_or_else(|err| panic!("missing contract {rel}: {err}"));
        assert!(
            text.lines().any(|line| line.starts_with("## ")),
            "{rel} must contain H2 (##) sections for contract indexing"
        );
        combined.push_str(&text);
        combined.push('\n');
    }

    let caps = capabilities();
    let schema = caps["store_schema_version"].as_u64().unwrap();
    assert!(
        combined.contains(&format!("\"store_schema_version\": {schema}")),
        "canonical contracts omit store_schema_version {schema}"
    );
    let protocol = caps["mcp_protocol_version"].as_str().unwrap();
    assert!(
        combined.contains(protocol),
        "canonical contracts omit mcp_protocol_version {protocol}"
    );
    for key in [
        "transports",
        "cli_only",
        "harnesses",
        "features",
        "tools",
        "resources",
        "prompts",
    ] {
        assert_all_listed(&combined, key, &caps[key]);
    }
}

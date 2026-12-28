// Machine-readable self-description of this Parabok binary.
use serde_json::{json, Value};

use crate::{exposure, mcp_prompts, mcp_tools};

pub const MCP_PROTOCOL_VERSION: &str = "2024-11-05";

pub fn document() -> (Value, String) {
    let version = env!("CARGO_PKG_VERSION");
    let tools = mcp_tools::names();
    let resources = [
        "parabok://contract",
        "parabok://contract/{part}",
        "parabok://campaign/{campaign}/frontier",
        "parabok://campaign/{campaign}/frontier?repo={repo}",
    ];
    let prompts = [mcp_prompts::NAME];
    let harnesses = [
        "claude-code",
        "opencode",
        "antigravity",
        "cursor",
        "grok",
        "codex",
    ];
    let transports = ["stdio", "http"];
    #[cfg_attr(any(feature = "web", feature = "tui"), allow(unused_mut))]
    let mut features = vec![
        "capabilities",
        "doctor",
        "multi_workspace_roots",
        "six_harnesses",
        "refs",
        "export",
        "streamable_http",
    ];
    #[cfg(not(any(feature = "web", feature = "tui")))]
    features.push("headless");
    let value = json!({
        "name": "parabok",
        "version": version,
        "store_schema_version": parabok_store::SCHEMA_VERSION,
        "mcp_protocol_version": MCP_PROTOCOL_VERSION,
        "transports": transports,
        "cli_only": exposure::CLI_ONLY,
        "tools": tools,
        "resources": resources,
        "prompts": prompts,
        "harnesses": harnesses,
        "features": features,
    });
    let text = format!(
        "parabok {version} (schema v{}, mcp {}, {} tools, transports: {})",
        parabok_store::SCHEMA_VERSION,
        MCP_PROTOCOL_VERSION,
        tools.len(),
        transports.join(", "),
    );
    (value, text)
}

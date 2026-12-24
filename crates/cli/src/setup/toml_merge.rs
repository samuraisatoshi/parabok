// Idempotent managed-block merge for Codex `.codex/config.toml`.
use std::fs;
use std::path::Path;

use parabok_domain::{CONFLICT, IO_FAILURE, Result, coded};

const BEGIN: &str = "# BEGIN PARABOK-MCP MANAGED";
const END: &str = "# END PARABOK-MCP MANAGED";

pub fn render_stdio(command: &str) -> String {
    let escaped = escape_toml(command);
    format!("{BEGIN}\n[mcp_servers.parabok]\ncommand = \"{escaped}\"\nargs = [\"mcp\"]\n{END}\n")
}

pub fn render_http(url: &str) -> String {
    let escaped = escape_toml(url);
    format!("{BEGIN}\n[mcp_servers.parabok]\nurl = \"{escaped}\"\n{END}\n")
}

pub fn merge_file(path: &Path, block: &str) -> Result<String> {
    let existing = if path.exists() {
        fs::read_to_string(path).map_err(|err| {
            coded(&IO_FAILURE, err.to_string())
                .ctx("op", "read config")
                .ctx("path", path.display().to_string())
        })?
    } else {
        String::new()
    };
    merge_text(path, &existing, block)
}

pub fn merge_text(path: &Path, existing: &str, block: &str) -> Result<String> {
    let block_trimmed = block.trim_end_matches('\n');
    let begin_pos = existing.find(BEGIN);
    let end_pos = existing.find(END);
    match (begin_pos, end_pos) {
        (Some(start), Some(end)) if start < end => {
            let after_end = end + END.len();
            let after_end = existing[after_end..]
                .strip_prefix("\r\n")
                .or_else(|| existing[after_end..].strip_prefix('\n'))
                .map_or(after_end, |rest| existing.len() - rest.len());
            let mut out = String::with_capacity(existing.len() + block.len());
            out.push_str(&existing[..start]);
            out.push_str(block_trimmed);
            out.push('\n');
            out.push_str(&existing[after_end..]);
            Ok(out)
        }
        (Some(_), _) | (_, Some(_)) => Err(coded(
            &CONFLICT,
            "the config has an incomplete PARABOK-MCP managed block; nothing was written",
        )
        .ctx("path", path.display().to_string())),
        (None, None) => {
            if has_unmanaged_parabok_table(existing) {
                return Err(coded(
                    &CONFLICT,
                    "the config already defines mcp_servers.parabok outside the managed block; nothing was written",
                )
                .ctx("path", path.display().to_string()));
            }
            if existing.trim().is_empty() {
                return Ok(format!("{block_trimmed}\n"));
            }
            let mut out = existing.trim_end_matches('\n').to_string();
            out.push_str("\n\n");
            out.push_str(block_trimmed);
            out.push('\n');
            Ok(out)
        }
    }
}

fn has_unmanaged_parabok_table(text: &str) -> bool {
    text.lines().any(|line| {
        let trimmed = line.trim();
        trimmed == "[mcp_servers.parabok]" || trimmed == "[mcp_servers.\"parabok\"]"
    })
}

fn escape_toml(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other => out.push(other),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_idempotently_and_keeps_ukar_block_intact() {
        let existing = "# BEGIN UKAR-MCP MANAGED\n[mcp_servers.\"ukar-code\"]\nurl = \"http://127.0.0.1:6583/mcp/code\"\n# END UKAR-MCP MANAGED\n";
        let block = render_stdio("parabok");
        let first = merge_text(Path::new(".codex/config.toml"), existing, &block).unwrap();
        assert!(first.contains("ukar-code"), "{first}");
        assert!(first.contains("[mcp_servers.parabok]"), "{first}");
        let second = merge_text(Path::new(".codex/config.toml"), &first, &block).unwrap();
        assert_eq!(first, second);
    }

    #[test]
    fn refuses_unmanaged_parabok_section() {
        let existing = "[mcp_servers.parabok]\ncommand = \"custom\"\n";
        let err = merge_text(
            Path::new(".codex/config.toml"),
            existing,
            &render_stdio("parabok"),
        )
        .unwrap_err();
        assert_eq!(err.code(), parabok_domain::ErrorCode::Conflict);
    }
}

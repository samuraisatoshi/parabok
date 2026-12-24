// In-process execution of MCP tool calls without spawning a subprocess per call.
use clap::Parser;
use parabok_domain::{INVALID_ARGUMENTS, Result, UNKNOWN_TOOL, coded};
use serde_json::{Value, json};

use crate::args::{Cli, Format};
use crate::exposure::{self, Exposure};
use crate::mcp_tools::Outcome;

/// Runs a validated tool call in-process and captures its structured JSON result.
pub fn run(tool_name: &str, repo: Option<&str>, argv: &[String]) -> Result<Outcome> {
    let mut words = Vec::with_capacity(argv.len() + 3);
    words.push("parabok".to_string());
    if let Some(repo) = repo {
        words.push("--repo".to_string());
        words.push(repo.to_string());
    }
    words.extend(argv.iter().cloned());

    let mut cli = match Cli::try_parse_from(&words) {
        Ok(cli) => cli,
        Err(_) => {
            let err =
                coded(&INVALID_ARGUMENTS, "the tool arguments were refused").ctx("tool", tool_name);
            return Ok(Outcome {
                failed: true,
                text: crate::error_body::body(&err).to_string(),
                structured: None,
            });
        }
    };
    cli.format = Format::Json;
    if exposure::of(&cli.command) == Exposure::CliOnly {
        let err = coded(
            &UNKNOWN_TOOL,
            "tool is CLI-only; a person runs it in a terminal",
        )
        .ctx("tool", tool_name)
        .ctx("reason", "cli_only");
        return Ok(Outcome {
            failed: true,
            text: crate::error_body::body(&err).to_string(),
            structured: None,
        });
    }

    match crate::present::capture(|| crate::dispatch::dispatch(cli)) {
        Ok(Some(value)) => Ok(wrap_value(value)),
        Ok(None) => Ok(Outcome {
            failed: false,
            text: "{}".to_string(),
            structured: Some(json!({})),
        }),
        Err(err) => Ok(Outcome {
            failed: true,
            text: crate::error_body::body(&err).to_string(),
            structured: None,
        }),
    }
}

/// An object result is its own structured content; an array is wrapped as `{"items": [...]}`.
pub fn wrap_value(value: Value) -> Outcome {
    match value {
        Value::Array(items) => {
            let wrapped = json!({ "items": items });
            Outcome {
                failed: false,
                text: wrapped.to_string(),
                structured: Some(wrapped),
            }
        }
        object @ Value::Object(_) => Outcome {
            failed: false,
            text: object.to_string(),
            structured: Some(object),
        },
        other => Outcome {
            failed: false,
            text: other.to_string(),
            structured: None,
        },
    }
}

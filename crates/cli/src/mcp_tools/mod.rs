// MCP tools are the CLI commands an agent may run.
use std::process::Command;

use parabok_domain::{INTERNAL, INVALID_ARGUMENTS, IO_FAILURE, Result, UNKNOWN_TOOL, coded};
use serde_json::{Map, Value, json};

mod argv;
mod catalog;
mod catalog_read;
mod model;
mod outputs;
mod schema;

use model::Tool;

/// What one tools/call answers: the text block, and the same JSON as an object when it parses.
pub struct Outcome {
    pub failed: bool,
    pub text: String,
    pub structured: Option<Value>,
}

fn tools() -> impl Iterator<Item = &'static Tool> {
    catalog_read::TOOLS.iter().chain(catalog::TOOLS.iter())
}

pub fn names() -> Vec<&'static str> {
    tools().map(|tool| tool.name).collect()
}

pub fn list_tools() -> Value {
    json!({ "tools": tools().map(schema::of).collect::<Vec<_>>() })
}

pub fn call(name: &str, arguments: &Value) -> Result<Outcome> {
    if crate::exposure::CLI_ONLY.contains(&name) {
        eprintln!("parabok mcp: refused `{name}`: it is CLI-only");
        let err = coded(
            &UNKNOWN_TOOL,
            "tool is CLI-only; a person runs it in a terminal",
        )
        .ctx("tool", name)
        .ctx("reason", "cli_only");
        return Ok(failed(crate::error_body::body(&err).to_string()));
    }
    let tool = tools()
        .find(|tool| tool.name == name)
        .ok_or_else(|| coded(&UNKNOWN_TOOL, "unknown tool").ctx("tool", name))?;
    let input = match arguments {
        Value::Object(map) => map,
        Value::Null => &Map::new(),
        _ => {
            return Err(
                coded(&INVALID_ARGUMENTS, "tool arguments must be an object").ctx("tool", name),
            );
        }
    };
    let call = argv::build(tool, input)?;
    let exe = std::env::current_exe()
        .map_err(|err| coded(&IO_FAILURE, err.to_string()).ctx("op", "exe"))?;
    let mut command = Command::new(exe);
    command.env(crate::exposure::MCP_ENV, "1");
    if let Some(repo) = call.repo {
        command.arg("--repo").arg(repo);
    }
    command.args(call.argv);
    let output = command.output().map_err(|err| {
        coded(&IO_FAILURE, err.to_string())
            .ctx("op", "spawn")
            .ctx("tool", name)
    })?;
    if output.status.success() {
        return Ok(answer(&String::from_utf8_lossy(&output.stdout)));
    }
    let stderr = String::from_utf8_lossy(&output.stderr);
    Ok(failed(failure_text(name, &output.status, stderr.trim())))
}

fn failed(text: String) -> Outcome {
    Outcome {
        failed: true,
        text,
        structured: None,
    }
}

/// An object result is its own structured content; an array is wrapped as `{"items": [...]}` in both.
fn answer(stdout: &str) -> Outcome {
    match serde_json::from_str::<Value>(stdout) {
        Ok(Value::Array(items)) => {
            let wrapped = json!({ "items": items });
            Outcome {
                failed: false,
                text: wrapped.to_string(),
                structured: Some(wrapped),
            }
        }
        Ok(object @ Value::Object(_)) => Outcome {
            failed: false,
            text: stdout.to_string(),
            structured: Some(object),
        },
        _ => Outcome {
            failed: false,
            text: stdout.to_string(),
            structured: None,
        },
    }
}

/// A child failure is always a coded body; text from the command-line parser never reaches the agent.
fn failure_text(tool: &str, status: &std::process::ExitStatus, stderr: &str) -> String {
    let body = serde_json::from_str::<Value>(stderr)
        .ok()
        .filter(|body| body.get("code").is_some_and(Value::is_string));
    match body {
        Some(body) if body["code"] != "invalid_usage" => stderr.to_string(),
        Some(_) => {
            let err =
                coded(&INVALID_ARGUMENTS, "the tool arguments were refused").ctx("tool", tool);
            crate::error_body::body(&err).to_string()
        }
        None => {
            let err = coded(&INTERNAL, "tool process failed")
                .ctx("tool", tool)
                .ctx("status", status)
                .ctx("stderr", stderr);
            crate::error_body::body(&err).to_string()
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    use std::os::unix::process::ExitStatusExt;
    use std::process::ExitStatus;

    use super::*;

    #[test]
    fn child_failure_text_is_always_a_coded_body() {
        let status = ExitStatus::from_raw(256);
        let coded_body = r#"{"code":"campaign_not_found","error":"campaign not found"}"#;
        assert_eq!(failure_text("frontier", &status, coded_body), coded_body);

        let body: Value =
            serde_json::from_str(&failure_text("frontier", &status, "thread panicked")).unwrap();
        assert_eq!(body["code"], "internal");
        assert_eq!(body["context"]["tool"], "frontier");
        assert_eq!(body["context"]["stderr"], "thread panicked");
    }

    #[test]
    fn parser_text_is_replaced_by_a_coded_refusal() {
        let status = ExitStatus::from_raw(512);
        let parser = r#"{"code":"invalid_usage","error":"error: unexpected argument"}"#;
        let body: Value = serde_json::from_str(&failure_text("score", &status, parser)).unwrap();
        assert_eq!(body["code"], "invalid_arguments");
        assert_eq!(body["context"]["tool"], "score");
        assert!(!body.to_string().contains("unexpected argument"));
    }

    #[test]
    fn arrays_are_wrapped_so_structured_content_is_an_object() {
        let wrapped = answer("[{\"a\":1}]");
        assert_eq!(wrapped.structured.as_ref().unwrap()["items"][0]["a"], 1);
        assert_eq!(
            serde_json::from_str::<Value>(&wrapped.text).unwrap(),
            wrapped.structured.unwrap()
        );
        assert!(answer("not json").structured.is_none());
    }

    #[test]
    fn every_field_name_is_unique_and_every_unless_names_a_field() {
        for tool in tools() {
            let mut seen = std::collections::BTreeSet::new();
            for field in tool.fields {
                assert!(
                    seen.insert(field.name),
                    "{} repeats {}",
                    tool.name,
                    field.name
                );
                if let model::Need::Unless(other) = field.need {
                    assert!(tool.fields.iter().any(|f| f.name == other), "{}", tool.name);
                }
            }
        }
    }
}

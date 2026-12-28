// MCP tools are the CLI commands an agent may run.
use parabok_domain::{INVALID_ARGUMENTS, Result, UNKNOWN_TOOL, coded};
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
    if crate::exposure::MCP_CLI_ONLY.contains(&name) {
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
    crate::mcp_dispatch::run(name, call.repo.as_deref(), &call.argv)
}

fn failed(text: String) -> Outcome {
    Outcome {
        failed: true,
        text,
        structured: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrays_are_wrapped_so_structured_content_is_an_object() {
        let wrapped = crate::mcp_dispatch::wrap_value(json!([{"a": 1}]));
        assert_eq!(wrapped.structured.as_ref().unwrap()["items"][0]["a"], 1);
        assert_eq!(
            serde_json::from_str::<Value>(&wrapped.text).unwrap(),
            wrapped.structured.unwrap()
        );
        assert!(
            crate::mcp_dispatch::wrap_value(json!("not object"))
                .structured
                .is_none()
        );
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

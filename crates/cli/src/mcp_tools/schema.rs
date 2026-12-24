// What tools/list publishes for one tool.
use serde_json::{Map, Value, json};

use super::model::{Field, Kind, Need, Tool};
use super::outputs;

const REPO_ABOUT: &str = "Path of the Parabok repository. Omit it to use the repository found from the server's working folder.";

pub fn of(tool: &Tool) -> Value {
    let mut properties = Map::new();
    properties.insert(
        "repo".into(),
        json!({"type": "string", "description": REPO_ABOUT}),
    );
    let mut required = Vec::new();
    let mut unless = Vec::new();
    let mut other = None;
    for field in tool.fields {
        properties.insert(field.name.into(), property(field));
        match field.need {
            Need::Always => required.push(field.name),
            Need::Unless(name) => {
                unless.push(field.name);
                other = Some(name);
            }
            Need::No => {}
        }
    }
    let mut input = json!({
        "type": "object",
        "properties": properties,
        "required": required,
        "additionalProperties": false,
    });
    if let Some(other) = other {
        input["anyOf"] = json!([{"required": unless}, {"required": [other]}]);
    }
    let mut listed = json!({
        "name": tool.name,
        "description": tool.about,
        "inputSchema": input,
        "annotations": {
            "readOnlyHint": tool.notes.read_only,
            "destructiveHint": tool.notes.destructive,
            "idempotentHint": tool.notes.idempotent,
            "openWorldHint": tool.notes.open_world,
        },
    });
    if let Some(output) = outputs::of(tool.name) {
        listed["outputSchema"] = output;
    }
    listed
}

fn property(field: &Field) -> Value {
    let mut spec = match &field.kind {
        Kind::Text => json!({"type": "string"}),
        Kind::Prefix => json!({"type": "string", "pattern": "^[0-9a-fA-F]{8,64}$"}),
        Kind::Hash => json!({"type": "string", "pattern": "^[0-9a-fA-F]{64}$"}),
        Kind::Texts => json!({"type": "array", "items": {"type": "string"}}),
        Kind::Prefixes => {
            json!({"type": "array", "items": {"type": "string", "pattern": "^[0-9a-fA-F]{8,64}$"}})
        }
        Kind::Choice(choices, default) => {
            let mut spec = json!({"type": "string", "enum": choices});
            if let Some(default) = default {
                spec["default"] = json!(default);
            }
            spec
        }
        Kind::Whole => json!({"type": "integer", "minimum": 0}),
    };
    if field.need == Need::Always && matches!(field.kind, Kind::Texts | Kind::Prefixes) {
        spec["minItems"] = json!(1);
    }
    spec["description"] = json!(field.about);
    spec
}

// Checks a call against the tool before any process starts.
use parabok_domain::{INVALID_ARGUMENTS, Result, coded};
use serde_json::{Map, Value};

use super::model::{Field, Kind, Need, Tool};

pub struct Call {
    pub repo: Option<String>,
    pub argv: Vec<String>,
}

pub fn build(tool: &Tool, input: &Map<String, Value>) -> Result<Call> {
    for key in input.keys() {
        if key != "repo" && !tool.fields.iter().any(|field| field.name == key) {
            return Err(refuse(tool, key, "unknown field").ctx("valid", valid_names(tool)));
        }
    }
    let mut argv: Vec<String> = tool
        .command
        .iter()
        .map(|part| (*part).to_string())
        .collect();
    for field in tool.fields {
        let given = given(tool, field, input)?;
        if given.is_empty() {
            missing(tool, field, input)?;
            continue;
        }
        let repeated = matches!(field.kind, Kind::Texts | Kind::Prefixes);
        for value in given {
            if !field.positional() {
                argv.push(field.flag.to_string());
            }
            argv.push(value);
            if !repeated {
                break;
            }
        }
    }
    Ok(Call {
        repo: text_of(tool, "repo", input.get("repo"))?,
        argv,
    })
}

fn valid_names(tool: &Tool) -> String {
    let mut names = vec!["repo"];
    names.extend(tool.fields.iter().map(|field| field.name));
    names.join(" ")
}

fn refuse(tool: &Tool, field: &str, message: &str) -> parabok_domain::Error {
    coded(&INVALID_ARGUMENTS, message)
        .ctx("tool", tool.name)
        .ctx("field", field)
}

fn missing(tool: &Tool, field: &Field, input: &Map<String, Value>) -> Result<()> {
    match field.need {
        Need::No => Ok(()),
        Need::Always => Err(refuse(tool, field.name, "missing required argument")),
        Need::Unless(other) if is_absent(input.get(other)) => {
            Err(refuse(tool, field.name, "missing required argument").ctx("or", other))
        }
        Need::Unless(_) => Ok(()),
    }
}

fn is_absent(value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null) => true,
        Some(Value::Array(items)) => items.is_empty(),
        Some(_) => false,
    }
}

/// The values of one field as command-line words; empty when the field is absent.
fn given(tool: &Tool, field: &Field, input: &Map<String, Value>) -> Result<Vec<String>> {
    let value = input.get(field.name).filter(|value| !value.is_null());
    match (&field.kind, value) {
        (Kind::Choice(_, Some(default)), None) => Ok(vec![(*default).to_string()]),
        (_, None) => Ok(Vec::new()),
        (Kind::Text, value) => Ok(text_of(tool, field.name, value)?.into_iter().collect()),
        (Kind::Prefix, value) => {
            let text = text_of(tool, field.name, value)?.unwrap_or_default();
            check_prefix(tool, field, &text)?;
            Ok(vec![text])
        }
        (Kind::Hash, value) => {
            let text = text_of(tool, field.name, value)?.unwrap_or_default();
            check_hash(tool, field, &text)?;
            Ok(vec![text])
        }
        (Kind::Texts, Some(value)) => list_of(tool, field, value),
        (Kind::Prefixes, Some(value)) => {
            let items = list_of(tool, field, value)?;
            for item in &items {
                check_prefix(tool, field, item)?;
            }
            Ok(items)
        }
        (Kind::Choice(choices, _), Some(value)) => {
            let text = text_of(tool, field.name, Some(value))?.unwrap_or_default();
            if !choices.contains(&text.as_str()) {
                return Err(refuse(tool, field.name, "value is not one of the choices")
                    .ctx("valid", choices.join(" ")));
            }
            Ok(vec![text])
        }
        (Kind::Whole, Some(value)) => whole_of(tool, field, value).map(|count| vec![count]),
    }
}

fn text_of(tool: &Tool, name: &str, value: Option<&Value>) -> Result<Option<String>> {
    match value {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) => Ok(Some(text.clone())),
        Some(_) => Err(refuse(tool, name, "argument must be a string")),
    }
}

fn list_of(tool: &Tool, field: &Field, value: &Value) -> Result<Vec<String>> {
    let Value::Array(items) = value else {
        return Err(refuse(
            tool,
            field.name,
            "argument must be an array of strings",
        ));
    };
    items
        .iter()
        .map(|item| match item {
            Value::String(text) => Ok(text.clone()),
            _ => Err(refuse(
                tool,
                field.name,
                "argument must be an array of strings",
            )),
        })
        .collect()
}

fn whole_of(tool: &Tool, field: &Field, value: &Value) -> Result<String> {
    let digits = match value {
        Value::Number(number) => number.as_u64().map(|count| count.to_string()),
        Value::String(text) if !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit()) => {
            Some(text.clone())
        }
        _ => None,
    };
    digits.ok_or_else(|| refuse(tool, field.name, "argument must be a whole number"))
}

pub fn is_prefix(text: &str) -> bool {
    (8..=64).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_hexdigit())
}

fn check_prefix(tool: &Tool, field: &Field, text: &str) -> Result<()> {
    if is_prefix(text) {
        return Ok(());
    }
    Err(
        refuse(tool, field.name, "value is not a hypothesis id prefix")
            .ctx("pattern", "8 to 64 hex characters"),
    )
}

fn check_hash(tool: &Tool, field: &Field, text: &str) -> Result<()> {
    if text.len() == 64 && text.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Ok(());
    }
    Err(
        refuse(tool, field.name, "value is not a full hypothesis id")
            .ctx("pattern", "64 hex characters"),
    )
}

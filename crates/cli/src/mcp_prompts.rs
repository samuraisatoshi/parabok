// The research loop as an MCP prompt.
use parabok_domain::{INVALID_ARGUMENTS, Result, UNKNOWN_PROMPT, coded, validate_campaign_name};
use serde_json::{Map, Value, json};

pub const NAME: &str = "research_loop";

/// The documents of the assistant contract that the prompt carries after its first lines.
const PARTS: [&str; 2] = ["como-usar", "boas-praticas"];

const ABOUT: &str = "Start the Parabok research loop: read the campaign, record one hypothesis, score it, then reject it or build on it. The text is the Parabok contract in the language of this computer.";
const CAMPAIGN_ABOUT: &str = "Campaign name. Omit it when the repository has one campaign.";
const REPO_ABOUT: &str =
    "Optional path of the Parabok repository when working across multiple workspaces.";

pub fn list() -> Value {
    json!({ "prompts": [{
        "name": NAME,
        "description": ABOUT,
        "arguments": [
            {"name": "campaign", "description": CAMPAIGN_ABOUT, "required": false},
            {"name": "repo", "description": REPO_ABOUT, "required": false},
        ],
    }] })
}

pub fn get(name: &str, arguments: &Value) -> Result<Value> {
    if name != NAME {
        return Err(coded(&UNKNOWN_PROMPT, "unknown prompt").ctx("prompt", name));
    }
    let (campaign, repo) = args_of(arguments)?;
    Ok(json!({
        "description": ABOUT,
        "messages": [{"role": "user", "content": {"type": "text", "text": text(campaign.as_deref(), repo.as_deref())}}],
    }))
}

fn args_of(arguments: &Value) -> Result<(Option<String>, Option<String>)> {
    let empty = Map::new();
    let given = match arguments {
        Value::Null => &empty,
        Value::Object(map) => map,
        _ => return Err(refuse("arguments", "prompt arguments must be an object")),
    };
    if let Some(key) = given
        .keys()
        .find(|key| *key != "campaign" && *key != "repo")
    {
        return Err(refuse(key, "unknown argument").ctx("valid", "campaign repo"));
    }
    let campaign = match given.get("campaign") {
        None | Some(Value::Null) => None,
        Some(Value::String(name)) => {
            validate_campaign_name(name).map_err(|_| {
                refuse("campaign", "invalid campaign name")
                    .ctx("pattern", "1 to 64 characters of A-Za-z0-9._-")
            })?;
            Some(name.clone())
        }
        Some(_) => return Err(refuse("campaign", "argument must be a string")),
    };
    let repo = match given.get("repo") {
        None | Some(Value::Null) => None,
        Some(Value::String(path)) if !path.trim().is_empty() => Some(path.clone()),
        Some(_) => return Err(refuse("repo", "argument must be a non-empty string")),
    };
    Ok((campaign, repo))
}

fn refuse(field: &str, message: &str) -> parabok_domain::Error {
    coded(&INVALID_ARGUMENTS, message)
        .ctx("prompt", NAME)
        .ctx("field", field)
}

/// The first lines come from the locale; the rest is the assistant contract, not a copy of it.
fn text(campaign: Option<&str>, repo: Option<&str>) -> String {
    let mut text = match campaign {
        Some(name) => parabok_text::fill("research_loop_intro", &[("campaign", name)]),
        None => parabok_text::tr("research_loop_intro_any").to_string(),
    };
    if let Some(path) = repo {
        text.push_str(&format!("\nRepository: {path}"));
    }
    for part in PARTS {
        text.push_str("\n\n");
        text.push_str(crate::assistant::part_text(part).trim_end());
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_prompt_carries_the_campaign_and_the_contract() {
        let reply = get(NAME, &json!({"campaign": "engine"})).unwrap();
        let text = reply["messages"][0]["content"]["text"].as_str().unwrap();
        assert!(text.contains("engine"), "{text}");
        for part in PARTS {
            assert!(text.contains(crate::assistant::part_text(part).trim_end()));
        }
    }

    #[test]
    fn a_bad_argument_or_name_is_refused_with_a_code() {
        let unknown = get("other", &Value::Null).unwrap_err();
        assert_eq!(unknown.code(), parabok_domain::ErrorCode::UnknownPrompt);
        for bad in [
            json!({"campaign": "a b"}),
            json!({"campaign": 3}),
            json!({"campain": "x"}),
            json!([1]),
        ] {
            let err = get(NAME, &bad).unwrap_err();
            assert_eq!(
                err.code(),
                parabok_domain::ErrorCode::InvalidArguments,
                "{bad}"
            );
        }
    }
}

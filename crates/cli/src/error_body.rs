//! Error body shared by CLI stderr, the web API and MCP data.
//! Fields are additive: `error` and `context` keep their old meaning.

use parabok_domain::Error;
use serde_json::{Map, Value, json};

pub fn body(err: &Error) -> Value {
    let mut context = Map::new();
    for (key, value) in err.context() {
        context.insert(key.clone(), Value::String(value.clone()));
    }
    json!({
        "error": err.message(),
        "code": err.code().id(),
        "hint": err.hint(),
        "retryable": err.retryable(),
        "context": context,
    })
}

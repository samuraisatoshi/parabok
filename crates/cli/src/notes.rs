// Warnings raised while a store opens ride out with the next result.
use std::cell::RefCell;
use std::path::Path;

use parabok_store::{SharedKind, shared_folder};
use serde_json::{Value, json};

thread_local! {
    static PENDING: RefCell<Vec<Value>> = const { RefCell::new(Vec::new()) };
}

/// Called when a store opens; a store on a network or synced folder leaves a warning.
pub fn store_opened(repo: &Path) {
    let Some(shared) = shared_folder(repo) else {
        return;
    };
    let warning = json!({
        "code": "shared_folder",
        "kind": shared.kind.as_str(),
        "detail": shared.detail,
        "path": shared.path.display().to_string(),
    });
    PENDING.with(|cell| {
        let mut pending = cell.borrow_mut();
        if !pending.contains(&warning) {
            pending.push(warning);
        }
    });
}

/// Hands out what is pending on this thread, once.
pub fn take() -> Vec<Value> {
    PENDING.with(|cell| std::mem::take(&mut *cell.borrow_mut()))
}

/// An object result gains `warnings`; any other shape keeps itself and the warnings go aside.
pub fn attach(value: Value, warnings: &[Value]) -> (Value, Option<Value>) {
    if warnings.is_empty() {
        return (value, None);
    }
    match value {
        Value::Object(mut object) => {
            object.insert("warnings".to_string(), Value::Array(warnings.to_vec()));
            (Value::Object(object), None)
        }
        other => (other, Some(json!({ "warnings": warnings }))),
    }
}

/// The line a person reads, in the language of the computer.
pub fn line(warning: &Value) -> String {
    let field = |name: &str| warning[name].as_str().unwrap_or_default().to_string();
    let key = if warning["kind"] == SharedKind::Network.as_str() {
        "warn_shared_network"
    } else {
        "warn_shared_synced"
    };
    parabok_text::fill(
        key,
        &[("detail", &field("detail")), ("path", &field("path"))],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_object_gains_the_array_and_a_list_keeps_its_shape() {
        let warnings = vec![json!({"code": "shared_folder"})];
        let (object, aside) = attach(json!({"a": 1}), &warnings);
        assert_eq!(object["warnings"], json!(warnings));
        assert!(aside.is_none());
        let (list, aside) = attach(json!([1, 2]), &warnings);
        assert_eq!(list, json!([1, 2]));
        assert_eq!(aside.unwrap()["warnings"], json!(warnings));
        assert_eq!(attach(json!({"a": 1}), &[]), (json!({"a": 1}), None));
    }
}

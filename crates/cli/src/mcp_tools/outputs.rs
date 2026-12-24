// The result each read tool returns, as JSON Schema: obsidian-vault/12-Scope-Docs/CD-PRBK-26-mcp-resultado-estruturado.md
// Properties stay open: a later release may add fields.
use serde_json::{Value, json};

const STATUS: [&str; 4] = ["on_frontier", "superseded", "rejected", "unmeasured"];

pub fn of(tool: &str) -> Option<Value> {
    Some(match tool {
        "campaign_list" => campaign_list(),
        "frontier" => frontier(),
        "recall" => recall(),
        "why" => why(),
        "compare" => compare(),
        "context" => context(),
        "spend" => spend(),
        _ => return None,
    })
}

fn text() -> Value {
    json!({"type": "string"})
}

fn metrics() -> Value {
    json!({"type": "object", "additionalProperties": {"type": "number"}})
}

fn list(items: Value) -> Value {
    json!({"type": "array", "items": items})
}

fn object(required: &[&str], properties: Value) -> Value {
    json!({"type": "object", "required": required, "properties": properties})
}

fn campaign_list() -> Value {
    let metric = object(
        &["name", "direction"],
        json!({"name": text(), "direction": {"type": "string", "enum": ["higher", "lower"]}}),
    );
    object(
        &["campaigns", "schemas"],
        json!({
            "campaigns": list(text()),
            "schemas": list(object(&["campaign", "metrics"], json!({"campaign": text(), "metrics": list(metric)}))),
        }),
    )
}

fn frontier() -> Value {
    let row = object(
        &["variant", "claim", "metrics"],
        json!({"variant": text(), "claim": text(), "metrics": metrics()}),
    );
    object(
        &["campaign", "variants"],
        json!({"campaign": text(), "variants": list(row)}),
    )
}

fn recall() -> Value {
    let parent = object(
        &["variant", "claim"],
        json!({"variant": text(), "claim": text()}),
    );
    let hit = object(
        &["variant", "claim", "status", "parents"],
        json!({
            "variant": text(),
            "claim": text(),
            "status": {"type": "string", "enum": STATUS},
            "parents": list(parent),
        }),
    );
    object(&["hits"], json!({"hits": list(hit)}))
}

fn one_why() -> Value {
    let trial = object(
        &["id", "metrics"],
        json!({"id": text(), "metrics": metrics()}),
    );
    object(
        &[
            "variant",
            "campaign",
            "claim",
            "on_frontier",
            "trials",
            "beaten_by",
            "parents",
        ],
        json!({
            "variant": text(),
            "campaign": text(),
            "claim": text(),
            "edge": text(),
            "assumptions": list(text()),
            "parents": list(text()),
            "children": list(text()),
            "on_frontier": {"type": "boolean"},
            "trials": list(trial),
            "beaten_by": {"type": "array"},
            "rejection": {},
            "promotions": {"type": "array"},
        }),
    )
}

/// One hypothesis gives the object itself; several give `items`, one object each.
fn why() -> Value {
    json!({
        "type": "object",
        "anyOf": [one_why(), object(&["items"], json!({"items": list(one_why())}))],
    })
}

fn compare() -> Value {
    let delta = object(
        &["name", "direction"],
        json!({"name": text(), "direction": text(), "left": {"type": ["number", "null"]}, "right": {"type": ["number", "null"]}}),
    );
    object(
        &[
            "left",
            "right",
            "dominance",
            "metrics",
            "added",
            "removed",
            "modified",
        ],
        json!({
            "left": text(),
            "right": text(),
            "left_claim": text(),
            "right_claim": text(),
            "dominance": text(),
            "metrics": list(delta),
            "added": {"type": "array"},
            "removed": {"type": "array"},
            "modified": {"type": "array"},
        }),
    )
}

fn table() -> Value {
    object(
        &["cols", "n", "rows"],
        json!({"cols": list(text()), "n": {"type": "integer"}, "omitted": {"type": "integer"}, "rows": list(list(json!({})))}),
    )
}

/// The three views answer in different shapes; `view` tells which.
fn context() -> Value {
    let summary = object(
        &["campaign", "view", "problem", "counts", "frontier", "next"],
        json!({
            "campaign": text(),
            "view": {"const": "summary"},
            "problem": text(),
            "metrics": list(text()),
            "counts": {"type": "object"},
            "frontier": table(),
            "rejected": table(),
            "unmeasured": table(),
            "next": list(json!({"type": "object", "required": ["do"], "properties": {"do": {"type": "string", "enum": ["seed", "score", "record"]}}})),
        }),
    );
    let tree = object(
        &["campaign", "view", "hypotheses"],
        json!({"campaign": text(), "view": {"const": "tree"}, "hypotheses": table()}),
    );
    let full = object(
        &["campaign", "graph", "schema", "problem"],
        json!({"campaign": text(), "graph": {"type": "array"}, "schema": {"type": "array"}, "problem": text()}),
    );
    json!({"type": "object", "anyOf": [summary, tree, full]})
}

fn spend() -> Value {
    object(
        &["campaign", "tokens", "agent"],
        json!({"campaign": text(), "tokens": {"type": "integer"}, "agent": text()}),
    )
}

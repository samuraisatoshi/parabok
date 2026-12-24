// The result each read tool returns, as JSON Schema.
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
        "status" => status(),
        "file_diff" => file_diff(),
        "guide" => guide(),
        "capabilities" => capabilities(),
        "doctor" => doctor(),
        "export" => export(),
        "assistant" => assistant(),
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

fn status() -> Value {
    object(
        &[
            "campaign",
            "variant",
            "claim",
            "edge",
            "metrics",
            "on_frontier",
            "clean",
            "added",
            "deleted",
            "dirty",
            "hashed",
        ],
        json!({
            "campaign": text(),
            "variant": text(),
            "claim": text(),
            "edge": text(),
            "metrics": metrics(),
            "on_frontier": {"type": "boolean"},
            "clean": {"type": "integer"},
            "added": list(text()),
            "deleted": list(text()),
            "dirty": list(text()),
            "hashed": {"type": "integer"},
        }),
    )
}

fn file_diff() -> Value {
    object(
        &["left", "right", "path", "diff"],
        json!({"left": text(), "right": text(), "path": text(), "diff": text()}),
    )
}

fn guide() -> Value {
    object(
        &["tool", "read_first", "assistant", "example", "commands", "status"],
        json!({
            "tool": text(),
            "read_first": text(),
            "assistant": text(),
            "example": text(),
            "commands": list(object(&["name", "when"], json!({"name": text(), "when": text()}))),
            "status": {"type": "object", "additionalProperties": text()},
            "this_repo": {"type": "array"},
        }),
    )
}

fn capabilities() -> Value {
    object(
        &[
            "name",
            "version",
            "store_schema_version",
            "mcp_protocol_version",
            "transports",
            "cli_only",
            "tools",
            "resources",
            "prompts",
            "harnesses",
            "features",
        ],
        json!({
            "name": text(),
            "version": text(),
            "store_schema_version": {"type": "integer"},
            "mcp_protocol_version": text(),
            "transports": list(text()),
            "cli_only": list(text()),
            "tools": list(text()),
            "resources": list(text()),
            "prompts": list(text()),
            "harnesses": list(text()),
            "features": list(text()),
        }),
    )
}

fn doctor() -> Value {
    let check = object(
        &["name", "status", "detail"],
        json!({
            "name": text(),
            "status": {"type": "string", "enum": ["ok", "warn", "fail"]},
            "detail": text(),
        }),
    );
    object(
        &["ok", "repo", "checks"],
        json!({
            "ok": {"type": "boolean"},
            "repo": text(),
            "checks": list(check),
        }),
    )
}

fn export() -> Value {
    object(
        &[
            "schema_version",
            "repo",
            "campaigns",
            "frontier",
            "rejections",
            "promotions",
            "spends",
        ],
        json!({
            "schema_version": {"type": "integer"},
            "repo": text(),
            "campaigns": list(text()),
            "frontier": {"type": "array"},
            "rejections": {"type": "array"},
            "promotions": {"type": "array"},
            "spends": {"type": "array"},
        }),
    )
}

fn assistant() -> Value {
    let doc = object(
        &["id", "source", "text", "metadata"],
        json!({"id": text(), "source": text(), "text": text(), "metadata": {"type": "object"}}),
    );
    object(
        &["lang", "index", "documents"],
        json!({
            "lang": text(),
            "index": object(&["mcp", "tool", "search", "instruction"], json!({"mcp": text(), "tool": text(), "search": text(), "instruction": text()})),
            "documents": list(doc),
        }),
    )
}

fn spend() -> Value {
    object(
        &["campaign", "tokens", "agent"],
        json!({"campaign": text(), "tokens": {"type": "integer"}, "agent": text()}),
    )
}

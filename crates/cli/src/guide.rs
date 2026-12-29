use serde_json::{Value, json};

pub fn document() -> (Value, String) {
    let mut commands = vec![
        json!({"name": "context", "when": parabok_text::tr("when_context")}),
        json!({"name": "guide", "when": parabok_text::tr("when_guide")}),
        json!({"name": "assistant", "when": parabok_text::tr("when_assistant")}),
        json!({"name": "frontier", "when": parabok_text::tr("when_frontier")}),
        json!({"name": "why", "when": parabok_text::tr("when_why")}),
        json!({"name": "recall", "when": parabok_text::tr("when_recall")}),
        json!({"name": "seed", "when": parabok_text::tr("when_seed")}),
        json!({"name": "record", "when": parabok_text::tr("when_record")}),
        json!({"name": "score", "when": parabok_text::tr("when_score")}),
        json!({"name": "reject", "when": parabok_text::tr("when_reject")}),
        json!({"name": "spend", "when": parabok_text::tr("when_spend")}),
        json!({"name": "compare", "when": parabok_text::tr("when_compare")}),
    ];
    #[cfg(feature = "web")]
    commands.push(json!({"name": "web", "when": parabok_text::tr("when_web")}));
    commands.push(json!({"name": "obsidian", "when": parabok_text::tr("when_obsidian")}));
    let value = json!({
        "tool": "parabok",
        "read_first": "context --view summary",
        "assistant": parabok_text::tr("assistant_pack"),
        "example": parabok_text::tr("guide_example"),
        "commands": commands,
        "status": {
            "on_frontier": parabok_text::tr("status_frontier_why"),
            "superseded": parabok_text::tr("status_beaten_why"),
            "rejected": parabok_text::tr("status_rejected_why"),
            "unmeasured": parabok_text::tr("status_unmeasured_why")
        }
    });
    (
        value,
        format!(
            "{}\n{}",
            parabok_text::tr("guide_text"),
            parabok_text::tr("assistant_pack")
        ),
    )
}

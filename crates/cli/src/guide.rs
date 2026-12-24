use serde_json::{Value, json};

pub fn document() -> (Value, String) {
    let value = json!({
        "tool": "parabok",
        "read_first": "context --view summary",
        "assistant": parabok_text::tr("assistant_pack"),
        "example": parabok_text::tr("guide_example"),
        "commands": [
            {"name": "context", "when": parabok_text::tr("when_context")},
            {"name": "guide", "when": parabok_text::tr("when_guide")},
            {"name": "assistant", "when": parabok_text::tr("when_assistant")},
            {"name": "frontier", "when": parabok_text::tr("when_frontier")},
            {"name": "why", "when": parabok_text::tr("when_why")},
            {"name": "recall", "when": parabok_text::tr("when_recall")},
            {"name": "seed", "when": parabok_text::tr("when_seed")},
            {"name": "record", "when": parabok_text::tr("when_record")},
            {"name": "score", "when": parabok_text::tr("when_score")},
            {"name": "reject", "when": parabok_text::tr("when_reject")},
            {"name": "spend", "when": parabok_text::tr("when_spend")},
            {"name": "compare", "when": parabok_text::tr("when_compare")},
            {"name": "web", "when": parabok_text::tr("when_web")},
            {"name": "obsidian", "when": parabok_text::tr("when_obsidian")}
        ],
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

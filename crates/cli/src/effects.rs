// What a write changed and the one next call: obsidian-vault/12-Scope-Docs/CD-PRBK-10-respostas-com-mudanca.md
use std::fmt::Write;

use parabok_app::{App, Effect, Next, RecordReport, Standing};
use parabok_domain::{Hash, Result};
use serde_json::{Value, json};

/// Adds `status` and `next` (and `entered`, `beat` after a score) to a write response.
pub fn extend(
    app: &App,
    reply: &mut (Value, String),
    status: &str,
    effect: Option<&Effect>,
    next: Option<&Next>,
) -> Result<()> {
    let (value, text) = reply;
    let Some(fields) = value.as_object_mut() else {
        return Err(parabok_domain::coded(
            &parabok_domain::INTERNAL,
            "write response is not an object",
        ));
    };
    fields.insert("status".into(), json!(status));
    let _ = write!(
        text,
        "\n{}",
        parabok_text::fill("effect_status", &[("status", status)])
    );
    if let Some(effect) = effect {
        fields.insert("entered".into(), json!(effect.entered));
        if effect.entered {
            let _ = write!(text, "\n{}", parabok_text::tr("effect_entered"));
        }
        if !effect.beat.is_empty() {
            let ids = effect
                .beat
                .iter()
                .map(|id| app.short_id(id))
                .collect::<Result<Vec<_>>>()?;
            let _ = write!(
                text,
                "\n{}",
                parabok_text::fill("effect_beat", &[("ids", &ids.join(", "))])
            );
            fields.insert("beat".into(), json!(ids));
        }
    }
    let mut steps = Vec::new();
    if let Some(step) = next {
        let (json_step, line) = render(app, step)?;
        let _ = write!(text, "\n{line}");
        steps.push(json_step);
    }
    fields.insert("next".into(), Value::Array(steps));
    Ok(())
}

/// A new hypothesis is unmeasured; the campaign's metrics say what to score.
pub fn after_record(app: &App, reply: &mut (Value, String), report: &RecordReport) -> Result<()> {
    let metrics = app
        .schema(&report.campaign)?
        .iter()
        .map(|spec| spec.name.clone())
        .collect();
    let next = Next::Score {
        variant: report.variant,
        metrics,
    };
    extend(app, reply, parabok_domain::UNMEASURED, None, Some(&next))
}

pub fn after_score(
    app: &App,
    reply: &mut (Value, String),
    variant: &Hash,
    before: &Standing,
    after: &Standing,
) -> Result<()> {
    let effect = after.effect_since(before, variant);
    extend(
        app,
        reply,
        after.status,
        Some(&effect),
        after.next(variant).as_ref(),
    )
}

fn render(app: &App, step: &Next) -> Result<(Value, String)> {
    Ok(match step {
        Next::Score { variant, metrics } => {
            let id = app.short_id(variant)?;
            let line = parabok_text::fill(
                "brief_next_score",
                &[("id", &id), ("metrics", &metrics.join(", "))],
            );
            (
                json!({"do": "score", "variant": id, "metrics": metrics}),
                line,
            )
        }
        Next::Record { parent } => {
            let id = app.short_id(parent)?;
            let line = parabok_text::fill("next_record", &[("id", &id)]);
            (json!({"do": "record", "parent": id}), line)
        }
    })
}

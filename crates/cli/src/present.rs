use std::cell::RefCell;

use parabok_app::{
    BacktrackReport, MaterializeReport, PromoteReport, RecordReport, ScoreReport, SeedReport,
    StatusReport, TransferReport,
};
use parabok_domain::{Direction, EdgeKind, Hash, PackReport, Phase, PromotionView, Result};
use serde_json::{Value, json};

use crate::args::Format;

pub use crate::present_analysis::{compare, file_diff, frontier, recall, why};
pub(crate) use crate::present_analysis::{beaten_json, beaten_line};

thread_local! {
    static CAPTURED: RefCell<Option<Option<Value>>> = const { RefCell::new(None) };
}

/// Captures the JSON value emitted on the current thread instead of writing to stdout.
pub fn capture(body: impl FnOnce() -> Result<()>) -> Result<Option<Value>> {
    let _ = crate::notes::take();
    CAPTURED.with(|cell| *cell.borrow_mut() = Some(None));
    let outcome = body();
    let value = CAPTURED.with(|cell| cell.borrow_mut().take().flatten());
    let _ = crate::notes::take();
    outcome.map(|()| value)
}

pub fn emit(format: Format, value: Value, text: String) {
    let warnings = crate::notes::take();
    let captured = CAPTURED.with(|cell| {
        let mut guard = cell.borrow_mut();
        if let Some(slot) = guard.as_mut() {
            let (attached, aside) = crate::notes::attach(value.clone(), &warnings);
            if let Some(aside) = aside {
                eprintln!("{aside}");
            }
            *slot = Some(attached);
            true
        } else {
            false
        }
    });
    if captured {
        return;
    }
    match format {
        Format::Json => {
            let (value, aside) = crate::notes::attach(value, &warnings);
            println!("{value}");
            if let Some(aside) = aside {
                eprintln!("{aside}");
            }
        }
        Format::Text => {
            println!("{text}");
            for warning in &warnings {
                println!("{}", crate::notes::line(warning));
            }
        }
    }
}

pub fn hex(hash: &Hash) -> String {
    hash.to_hex()
}

pub(crate) fn edge(kind: EdgeKind) -> &'static str {
    kind.as_str()
}

pub fn seed(report: &SeedReport) -> (Value, String) {
    let heaviest: Vec<Value> = report
        .heaviest
        .iter()
        .map(|item| json!({ "path": item.path, "bytes": item.bytes }))
        .collect();
    let value = json!({
        "variant": hex(&report.variant),
        "tree": hex(&report.tree),
        "files": report.files,
        "hashed": report.hashed,
        "heaviest": heaviest,
    });
    let mut text = format!(
        "variant {}\nfiles {} hashed {}",
        hex(&report.variant),
        report.files,
        report.hashed
    );
    for item in &report.heaviest {
        text.push_str(&format!(
            "\n{}",
            parabok_text::fill(
                "weighed",
                &[
                    ("path", item.path.as_str()),
                    ("bytes", &item.bytes.to_string())
                ]
            )
        ));
    }
    (value, text)
}

pub fn status(report: &StatusReport) -> (Value, String) {
    let value = json!({
        "campaign": report.campaign,
        "variant": hex(&report.variant),
        "claim": report.claim,
        "edge": edge(report.edge),
        "metrics": report.metrics,
        "on_frontier": report.on_frontier,
        "clean": report.clean,
        "added": report.added,
        "deleted": report.deleted,
        "dirty": report.dirty,
        "hashed": report.hashed,
    });
    (
        value,
        format!(
            "{}\nclean {} dirty {} added {} deleted {}",
            report.claim,
            report.clean,
            report.dirty.len(),
            report.added.len(),
            report.deleted.len()
        ),
    )
}

pub fn record(report: &RecordReport) -> (Value, String) {
    let value = json!({ "variant": hex(&report.variant), "tree": hex(&report.tree), "hashed": report.hashed, "reused": report.reused, "edge": edge(report.edge) });
    (
        value,
        format!(
            "variant {}\nhashed {} reused {}",
            hex(&report.variant),
            report.hashed,
            report.reused
        ),
    )
}

pub fn score(report: &ScoreReport) -> (Value, String) {
    let value = json!({
        "trial": hex(&report.trial),
        "variant": hex(&report.variant),
        "duplicate": report.duplicate,
        "created_at": report.created_at,
        "metrics": report.metrics,
    });
    let text = if report.duplicate {
        format!(
            "duplicate of trial {} stored at {}",
            hex(&report.trial),
            report.created_at
        )
    } else {
        format!("trial {}", hex(&report.trial))
    };
    (value, text)
}

pub fn materialize(report: &MaterializeReport) -> (Value, String) {
    let value =
        json!({ "variant": hex(&report.variant), "dest": report.dest, "files": report.files });
    (
        value,
        format!(
            "materialized {} files into {}",
            report.files,
            report.dest.display()
        ),
    )
}

pub(crate) fn count(value: f64) -> String {
    if value.fract() == 0.0 && value.abs() < 1e15 {
        format!("{}", value as i64)
    } else {
        value.to_string()
    }
}

pub(crate) fn sense(direction: Direction) -> &'static str {
    match direction {
        Direction::Higher => parabok_text::tr("higher_better"),
        Direction::Lower => parabok_text::tr("lower_better"),
    }
}

pub fn backtrack(report: &BacktrackReport) -> (Value, String) {
    let value = json!({
        "from": hex(&report.from),
        "parent": report.parent.as_ref().map(hex),
        "parents": report.parents.iter().map(hex).collect::<Vec<_>>(),
        "edge": edge(report.edge),
        "claim": report.claim,
        "rejection": report.rejection,
        "materialized": report.materialized,
    });
    (
        value,
        format!(
            "parent {}",
            report
                .parent
                .as_ref()
                .map(hex)
                .unwrap_or_else(|| "none".into())
        ),
    )
}

pub fn listening(addr: &str) -> (Value, String) {
    (json!({ "listening": addr }), format!("listening {addr}"))
}

pub fn transfer(report: &TransferReport) -> (Value, String) {
    let value = json!({
        "variant": hex(&report.variant),
        "objects_sent": report.objects_sent,
        "objects_skipped": report.objects_skipped,
        "payload_bytes": report.payload_bytes,
        "graph": report.graph,
    });
    (
        value,
        format!(
            "variant {} sent {} skipped {}",
            hex(&report.variant),
            report.objects_sent,
            report.objects_skipped
        ),
    )
}

pub fn pack(report: &PackReport) -> (Value, String) {
    let value = json!({
        "objects": report.objects,
        "raw_bytes": report.raw_bytes,
        "packed_bytes": report.packed_bytes,
    });
    (value, format!("packed {} objects", report.objects))
}

pub(crate) fn promotion_json(view: &PromotionView) -> Value {
    json!({
        "dest": view.key.dest,
        "kind": view.key.kind.as_str(),
        "phase": view.phase.as_str(),
        "status": view.status,
        "forced": view.forced,
        "reason": view.reason,
        "commit": view.commit,
        "at": view.at,
    })
}

pub(crate) fn promotion_line(view: &PromotionView) -> String {
    let status = parabok_text::status_label(&view.status);
    if view.phase != Phase::Done {
        return parabok_text::fill("promotion_pending", &[("dest", &view.key.dest)]);
    }
    match (&view.reason, view.forced) {
        (Some(reason), true) => parabok_text::fill(
            "promotion_forced",
            &[
                ("dest", &view.key.dest),
                ("status", &status),
                ("reason", reason),
            ],
        ),
        _ => parabok_text::fill(
            "promotion",
            &[("dest", &view.key.dest), ("status", &status)],
        ),
    }
}

pub fn promote(report: &PromoteReport) -> (Value, String) {
    let value = json!({
        "variant": hex(&report.variant),
        "dest": report.dest,
        "files": report.files,
        "git": report.git,
        "already_promoted": report.already_promoted,
        "status": report.status,
        "forced": report.forced,
        "reason": report.reason,
        "commit": report.commit,
    });
    let dest = report.dest.display().to_string();
    let mut text = if report.already_promoted {
        parabok_text::fill("promoted_already", &[("dest", &dest)])
    } else {
        parabok_text::fill(
            "promoted",
            &[("files", &report.files.to_string()), ("dest", &dest)],
        )
    };
    if report.forced && !report.already_promoted {
        text.push('\n');
        text.push_str(&parabok_text::fill(
            "promoted_forced",
            &[
                ("status", &parabok_text::status_label(&report.status)),
                ("reason", report.reason.as_deref().unwrap_or_default()),
            ],
        ));
    }
    (value, text)
}

/// One report as it is; several as a list in the order given.
pub fn together(mut shown: Vec<(Value, String)>) -> (Value, String) {
    if shown.len() == 1 {
        return shown.remove(0);
    }
    let text = shown
        .iter()
        .map(|(_, text)| text.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    let value = Value::Array(shown.into_iter().map(|(value, _)| value).collect());
    (value, text)
}

#[cfg(test)]
#[path = "present_text_test.rs"]
mod present_text_test;

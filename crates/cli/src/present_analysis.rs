use std::cmp::Ordering;
use std::fmt::Write;

use parabok_app::{BeatenBy, CompareReport, FrontierRow, RecallHit, WhyReport};
use parabok_domain::{Direction, Hash, MetricSpec, ScoreRelation};
use serde_json::{Value, json};

use crate::present::{count, edge, hex, promotion_json, promotion_line, sense};

fn relation(relation: ScoreRelation) -> &'static str {
    match relation {
        ScoreRelation::LeftDominates => "left",
        ScoreRelation::RightDominates => "right",
        ScoreRelation::Tie => "tie",
        ScoreRelation::Incomparable => "incomparable",
        ScoreRelation::Incomplete => "incomplete",
    }
}

pub fn frontier(campaign: &str, rows: &[FrontierRow], schema: &[MetricSpec]) -> (Value, String) {
    let variants: Vec<Value> = rows.iter().map(|row| json!({ "variant": hex(&row.variant), "claim": row.claim, "metrics": row.metrics })).collect();
    let value = json!({ "campaign": campaign, "variants": variants });
    let text = if rows.is_empty() {
        parabok_text::tr("no_frontier").to_string()
    } else {
        rows.iter()
            .map(|row| format!("{}\n{}", row.claim, metric_line(&row.metrics, schema)))
            .collect::<Vec<_>>()
            .join("\n")
    };
    (value, text)
}

pub fn recall(hits: &[RecallHit]) -> (Value, String) {
    let items: Vec<Value> = hits
        .iter()
        .map(|hit| {
            json!({
                "variant": hex(&hit.variant),
                "claim": hit.claim,
                "status": hit.status,
                "parents": hit.parents.iter().map(|parent| json!({
                    "variant": hex(&parent.variant),
                    "claim": parent.claim,
                })).collect::<Vec<_>>(),
            })
        })
        .collect();
    let value = json!({ "hits": items });
    let text = if hits.is_empty() {
        parabok_text::tr("no_recall").to_string()
    } else {
        hits.iter()
            .map(|hit| {
                let from = if hit.parents.is_empty() {
                    parabok_text::tr("opened_campaign").to_string()
                } else {
                    parabok_text::fill(
                        "came_from",
                        &[(
                            "names",
                            &hit.parents
                                .iter()
                                .map(|parent| parent.claim.as_str())
                                .collect::<Vec<_>>()
                                .join("; "),
                        )],
                    )
                };
                format!(
                    "{}\n{}\n{from}",
                    hit.claim,
                    parabok_text::status_label(&hit.status)
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    };
    (value, text)
}

pub fn compare(report: &CompareReport) -> (Value, String) {
    let value = json!({
        "left": hex(&report.left),
        "right": hex(&report.right),
        "added": report.diff.added,
        "removed": report.diff.removed,
        "modified": report.diff.modified,
        "metrics": report.metrics.iter().map(|delta| json!({ "name": delta.name, "direction": delta.direction.as_str(), "left": delta.left, "right": delta.right })).collect::<Vec<_>>(),
        "left_claim": report.left_claim,
        "right_claim": report.right_claim,
        "dominance": relation(report.dominance),
    });
    let verdict = match report.dominance {
        ScoreRelation::LeftDominates => format!(
            "{} {}",
            parabok_text::fill("stays", &[("claim", report.left_claim.as_str())]),
            decided(true, report)
        ),
        ScoreRelation::RightDominates => format!(
            "{} {}",
            parabok_text::fill("stays", &[("claim", report.right_claim.as_str())]),
            decided(false, report)
        ),
        ScoreRelation::Tie => parabok_text::fill(
            "tie_both",
            &[
                ("left", report.left_claim.as_str()),
                ("right", report.right_claim.as_str()),
            ],
        ),
        ScoreRelation::Incomparable => format!(
            "{} {}",
            parabok_text::tr("none_stays"),
            report
                .metrics
                .iter()
                .map(|delta| {
                    parabok_text::fill(
                        "against",
                        &[
                            ("name", delta.name.as_str()),
                            ("loser", &number(delta.left)),
                            ("winner", &number(delta.right)),
                            ("sense", sense(delta.direction)),
                        ],
                    )
                })
                .collect::<Vec<_>>()
                .join("; ")
        ),
        ScoreRelation::Incomplete => parabok_text::tr("missing_measure").to_string(),
    };
    (
        value,
        format!(
            "{verdict}\n{}",
            parabok_text::fill(
                "different_files",
                &[("count", &report.diff.modified.len().to_string())]
            )
        ),
    )
}

fn decided(left_wins: bool, report: &CompareReport) -> String {
    report
        .metrics
        .iter()
        .filter_map(|delta| {
            let (win, lose) = if left_wins {
                (delta.left, delta.right)
            } else {
                (delta.right, delta.left)
            };
            let (Some(win), Some(lose)) = (win, lose) else {
                return None;
            };
            let better = match delta.direction {
                Direction::Higher => win.partial_cmp(&lose) == Some(Ordering::Greater),
                Direction::Lower => lose.partial_cmp(&win) == Some(Ordering::Greater),
            };
            better.then(|| {
                parabok_text::fill(
                    "against",
                    &[
                        ("name", delta.name.as_str()),
                        ("loser", &number(Some(lose))),
                        ("winner", &number(Some(win))),
                        ("sense", sense(delta.direction)),
                    ],
                )
            })
        })
        .collect::<Vec<_>>()
        .join("; ")
}

fn number(value: Option<f64>) -> String {
    value
        .map(count)
        .unwrap_or_else(|| parabok_text::tr("no_measurement").to_string())
}

fn metric_line(metrics: &std::collections::BTreeMap<String, f64>, schema: &[MetricSpec]) -> String {
    if metrics.is_empty() {
        return parabok_text::tr("no_measurement").to_string();
    }
    metrics
        .iter()
        .map(|(name, value)| {
            let direction = schema
                .iter()
                .find(|spec| spec.name == *name)
                .map(|spec| sense(spec.direction))
                .unwrap_or(parabok_text::tr("metric_of_campaign"));
            format!("{name} {} ({direction})", count(*value))
        })
        .collect::<Vec<_>>()
        .join("; ")
}

pub fn file_diff(left: &Hash, right: &Hash, path: &str, diff: &str) -> (Value, String) {
    (
        json!({ "left": hex(left), "right": hex(right), "path": path, "diff": diff }),
        diff.to_string(),
    )
}

pub fn why(report: &WhyReport) -> (Value, String) {
    let mut value = json!({
        "variant": hex(&report.variant),
        "campaign": report.campaign,
        "edge": edge(report.edge),
        "claim": report.claim,
        "assumptions": report.assumptions,
        "intent": report.intent,
        "agent": report.agent,
        "parents": report.parents.iter().map(hex).collect::<Vec<_>>(),
        "children": report.children.iter().map(hex).collect::<Vec<_>>(),
        "trials": report.trials.iter().map(|trial| json!({ "id": hex(&trial.id), "metrics": trial.metrics })).collect::<Vec<_>>(),
        "rejection": report.rejection,
        "on_frontier": report.on_frontier,
        "beaten_by": report.beaten_by.iter().map(beaten_json).collect::<Vec<_>>(),
        "parent_claims": report.parent_claims,
        "child_claims": report.child_claims,
        "promotions": report.promotions.iter().map(promotion_json).collect::<Vec<_>>(),
    });
    if !report.refs.is_empty()
        && let Some(obj) = value.as_object_mut()
    {
        obj.insert(
            "refs".to_string(),
            json!(
                report
                    .refs
                    .iter()
                    .map(|tag| json!({"key": tag.key, "value": tag.value}))
                    .collect::<Vec<_>>()
            ),
        );
    }
    let mut text = format!("{}\n", report.claim);
    if !report.assumptions.is_empty() {
        let _ = writeln!(
            text,
            "{}",
            parabok_text::fill("cause", &[("items", &report.assumptions.join(" · "))])
        );
    }
    if !report.intent.is_empty() {
        let _ = writeln!(
            text,
            "{}",
            parabok_text::fill("intent", &[("intent", report.intent.as_str())])
        );
    }
    let measured = report.trials.first().map(|trial| {
        trial
            .metrics
            .iter()
            .map(|(name, value)| format!("{name} {}", count(*value)))
            .collect::<Vec<_>>()
            .join("; ")
    });
    let _ = writeln!(
        text,
        "{}",
        parabok_text::fill(
            "measurement",
            &[(
                "text",
                &measured.unwrap_or_else(|| parabok_text::tr("no_measurement").to_string()),
            )]
        )
    );
    if let Some(reason) = &report.rejection {
        let _ = writeln!(
            text,
            "{}",
            parabok_text::fill("rejected", &[("reason", reason.as_str())])
        );
    } else if report.on_frontier {
        let _ = writeln!(text, "{}", parabok_text::tr("on_frontier"));
    } else {
        let _ = writeln!(text, "{}", parabok_text::tr("motive_unrecorded"));
    }
    for winner in &report.beaten_by {
        let _ = writeln!(text, "{}", beaten_line(winner));
    }
    if report.parent_claims.is_empty() {
        let _ = writeln!(text, "{}", parabok_text::tr("opened_campaign"));
    } else {
        let _ = writeln!(
            text,
            "{}",
            parabok_text::fill("came_from", &[("names", &report.parent_claims.join("; "))])
        );
    }
    for line in report.promotions.iter().map(promotion_line) {
        let _ = writeln!(text, "{line}");
    }
    let _ = writeln!(
        text,
        "{}",
        parabok_text::fill("agent", &[("agent", report.agent.as_str())])
    );
    (value, text)
}

pub(crate) fn beaten_json(winner: &BeatenBy) -> Value {
    json!({
        "variant": hex(&winner.variant),
        "claim": winner.claim,
        "gaps": winner.gaps.iter().map(|gap| json!({
            "name": gap.name,
            "direction": gap.direction.as_str(),
            "winner": gap.winner,
            "loser": gap.loser,
        })).collect::<Vec<_>>(),
    })
}

pub(crate) fn beaten_line(winner: &BeatenBy) -> String {
    let gaps = winner
        .gaps
        .iter()
        .map(|gap| {
            parabok_text::fill(
                "against",
                &[
                    ("name", gap.name.as_str()),
                    ("loser", &count(gap.loser)),
                    ("winner", &count(gap.winner)),
                    ("sense", sense(gap.direction)),
                ],
            )
        })
        .collect::<Vec<_>>()
        .join("; ");
    format!(
        "{} {gaps}",
        parabok_text::fill("beaten_by", &[("claim", winner.claim.as_str())])
    )
}

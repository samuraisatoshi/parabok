use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};

use super::fmt::{agent_name, beaten_sentence, count_label, number, number_opt, origin, verdict};
use super::theme;
use crate::model::Model;

pub fn campaigns(model: &Model) -> Vec<Line<'static>> {
    if model.campaigns.is_empty() {
        return vec![Line::from(parabok_text::tr("no_campaigns"))];
    }
    model
        .campaigns
        .iter()
        .enumerate()
        .map(|(index, item)| marked(index == model.campaign_idx, item.clone()))
        .collect()
}

pub fn lineage(model: &Model) -> Vec<Line<'static>> {
    let Some(detail) = &model.detail else {
        return vec![Line::from(parabok_text::tr("open_lineage"))];
    };
    if detail.parents.is_empty() && detail.children.is_empty() {
        return vec![
            Line::from(parabok_text::tr("opened_campaign")),
            Line::from(parabok_text::tr("no_before_after")),
        ];
    }
    let mut lines = Vec::new();
    for (index, claim) in detail.parent_claims.iter().enumerate() {
        lines.push(marked(
            index == model.lineage_idx,
            parabok_text::fill("came_from_short", &[("claim", claim.as_str())]),
        ));
    }
    for (index, claim) in detail.child_claims.iter().enumerate() {
        let slot = detail.parent_claims.len() + index;
        lines.push(marked(
            slot == model.lineage_idx,
            parabok_text::fill("then_short", &[("claim", claim.as_str())]),
        ));
    }
    lines
}

pub fn detail(model: &Model) -> Vec<Line<'static>> {
    let Some(detail) = &model.detail else {
        return vec![Line::from(parabok_text::tr("open_hypothesis"))];
    };
    let mut lines = vec![
        Line::from(Span::styled(
            detail.claim.clone(),
            Style::default().add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(origin(detail.edge)),
        Line::from(parabok_text::fill("agent_gap", &[("agent", agent_name(&detail.agent))])),
    ];
    if !detail.intent.is_empty() {
        lines.push(Line::from(parabok_text::fill(
            "intent_gap",
            &[("intent", detail.intent.as_str())],
        )));
    }
    if !detail.assumptions.is_empty() {
        lines.push(Line::from(parabok_text::fill(
            "assumptions_gap",
            &[("items", &detail.assumptions.join("; "))],
        )));
    }
    if let Some(reason) = &detail.rejection {
        lines.push(colored(
            parabok_text::fill("rejected_gap", &[("reason", reason.as_str())]),
            parabok_domain::REJECTED,
        ));
    } else if detail.on_frontier {
        lines.push(colored(parabok_text::tr("on_frontier").to_string(), parabok_domain::ON_FRONTIER));
    } else {
        lines.push(Line::from(parabok_text::tr("motive_unrecorded")));
    }
    for beaten in &detail.beaten_by {
        lines.push(colored(beaten_sentence(beaten), parabok_domain::SUPERSEDED));
    }
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        parabok_text::tr("score_heading"),
        Style::default().fg(theme::ACCENT),
    )));
    if detail.trials.is_empty() {
        lines.push(colored(parabok_text::tr("still_unmeasured").to_string(), parabok_domain::UNMEASURED));
    }
    let several = detail.trials.len() > 1;
    for (index, trial) in detail.trials.iter().enumerate() {
        if several {
            lines.push(Line::from(Span::styled(
                format!("  #{}", index + 1),
                Style::default().fg(theme::MUTED),
            )));
        }
        for (name, value) in &trial.metrics {
            lines.push(Line::from(format!("    {name} {}", number(*value))));
        }
    }
    lines.push(Line::from(""));
    lines.push(Line::from(parabok_text::fill(
        "came_then",
        &[
            ("from", &count_label(detail.parents.len())),
            ("after", &count_label(detail.children.len())),
        ],
    )));
    lines
}

pub fn diff(model: &Model) -> Vec<Line<'static>> {
    let Some(compare) = &model.compare else {
        return vec![
            Line::from(parabok_text::tr("nothing_compared")),
            Line::from(parabok_text::tr("frontier_hint")),
        ];
    };
    let mut lines = vec![
        Line::from(Span::styled(
            verdict(compare),
            Style::default().fg(theme::ACCENT).add_modifier(Modifier::BOLD),
        )),
        Line::from(compare.left_claim.clone()),
        Line::from(compare.right_claim.clone()),
    ];
    for delta in &compare.metrics {
        lines.push(Line::from(format!(
            "{}  {} → {}",
            delta.name,
            number_opt(delta.left),
            number_opt(delta.right)
        )));
    }
    for (index, path) in model.diff_paths.iter().enumerate() {
        lines.push(marked(index == model.diff_idx, path.clone()));
    }
    if !model.file_text.is_empty() {
        lines.push(Line::from(""));
        lines.extend(model.file_text.lines().map(diff_line));
    }
    lines
}

fn diff_line(line: &str) -> Line<'static> {
    let color = if line.starts_with("@@") {
        Some(theme::ACCENT)
    } else if line.starts_with('+') {
        Some(theme::FRONTIER)
    } else if line.starts_with('-') {
        Some(theme::REJECTED)
    } else {
        None
    };
    match color {
        Some(color) => Line::from(Span::styled(line.to_string(), Style::default().fg(color))),
        None => Line::from(line.to_string()),
    }
}

pub fn recall(model: &Model) -> Vec<Line<'static>> {
    let mut query = parabok_text::fill("search_label", &[("query", model.recall_query.as_str())]);
    if model.typing {
        query.push('▌');
    }
    let mut lines = vec![Line::from(query)];
    if model.recall_hits.is_empty() {
        lines.push(Line::from(parabok_text::tr("recall_prompt")));
        return lines;
    }
    for (index, hit) in model.recall_hits.iter().enumerate() {
        lines.push(marked(index == model.recall_idx, hit.claim.clone()));
        let origin = hit
            .parents
            .first()
            .map(|parent| parabok_text::fill("came_from_one", &[("claim", parent.claim.as_str())]))
            .unwrap_or_else(|| parabok_text::tr("opened_short").to_string());
        lines.push(Line::from(vec![
            Span::raw("    "),
            Span::styled(
                format!("● {}", parabok_text::status_label(&hit.status)),
                Style::default().fg(theme::status_color(&hit.status)),
            ),
            Span::raw(format!("  {origin}")),
        ]));
    }
    lines
}

fn colored(text: String, status: &str) -> Line<'static> {
    Line::from(Span::styled(text, Style::default().fg(theme::status_color(status))))
}

fn marked(selected: bool, text: String) -> Line<'static> {
    let style = if selected { theme::selected() } else { Style::default() };
    Line::from(Span::styled(format!(" {text} "), style))
}

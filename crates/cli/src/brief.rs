// Budgeted views of the campaign map: obsidian-vault/12-Scope-Docs/CD-PRBK-11-context-com-orcamento.md
use std::collections::BTreeMap;
use std::fmt::Write;

use parabok_app::{App, ContextNode, ContextReport};
use parabok_domain::{Hash, ON_FRONTIER, REJECTED, Result, SUPERSEDED, UNMEASURED};
use serde_json::{Map, Value, json};

use crate::args::Ids;
use crate::consult::{need_of, problem_of};
use crate::present::count;

/// Longest claim or reason a row carries; `why` has the rest.
const CLIP: usize = 120;
/// Unmeasured hypotheses named in `next`.
const NEXT_SCORES: usize = 3;

struct Flat<'a> {
    node: &'a ContextNode,
    parents: Vec<Hash>,
    generation: usize,
}

struct Ctx<'a> {
    app: &'a App,
    ids: Ids,
    seen: BTreeMap<Hash, String>,
}

impl Ctx<'_> {
    fn id(&mut self, hash: &Hash) -> Result<String> {
        if let Some(known) = self.seen.get(hash) {
            return Ok(known.clone());
        }
        let text = match self.ids {
            Ids::Short => self.app.short_id(hash)?,
            Ids::Full => hash.to_hex(),
        };
        self.seen.insert(*hash, text.clone());
        Ok(text)
    }
}

/// Every hypothesis once, parents before children; a merge keeps all its parents.
fn flatten(graph: &[ContextNode]) -> Vec<Flat<'_>> {
    fn walk<'a>(
        nodes: &'a [ContextNode],
        parent: Option<Hash>,
        generation: usize,
        order: &mut Vec<Flat<'a>>,
        at: &mut BTreeMap<Hash, usize>,
    ) {
        for node in nodes {
            if let Some(&index) = at.get(&node.variant) {
                order[index].parents.extend(parent);
                continue;
            }
            at.insert(node.variant, order.len());
            order.push(Flat {
                node,
                parents: parent.into_iter().collect(),
                generation,
            });
            walk(
                &node.children,
                Some(node.variant),
                generation + 1,
                order,
                at,
            );
        }
    }
    let mut order = Vec::new();
    walk(graph, None, 0, &mut order, &mut BTreeMap::new());
    order
}

fn clip(text: &str) -> String {
    let mut chars = text.chars();
    let head: String = chars.by_ref().take(CLIP).collect();
    if chars.next().is_some() {
        format!("{head}…")
    } else {
        head
    }
}

fn number(value: f64) -> Value {
    if value.fract() == 0.0 && value.abs() < 1e15 {
        json!(value as i64)
    } else {
        json!(value)
    }
}

/// Columns once, one array per row; `n` is the true length, so a cut list says so.
fn table(cols: Vec<String>, total: usize, rows: Vec<Vec<Value>>) -> Value {
    let mut out = Map::new();
    out.insert("n".into(), json!(total));
    if rows.len() < total {
        out.insert("omitted".into(), json!(total - rows.len()));
    }
    out.insert("cols".into(), json!(cols));
    out.insert(
        "rows".into(),
        Value::Array(rows.into_iter().map(Value::Array).collect()),
    );
    Value::Object(out)
}

fn metric_cells(node: &ContextNode, names: &[String]) -> Vec<Value> {
    names
        .iter()
        .map(|name| node.metrics.get(name).map_or(Value::Null, |v| number(*v)))
        .collect()
}

fn metric_text(node: &ContextNode, names: &[String]) -> String {
    names
        .iter()
        .filter_map(|name| {
            node.metrics
                .get(name)
                .map(|v| format!("{name} {}", count(*v)))
        })
        .collect::<Vec<_>>()
        .join(", ")
}

fn names_of(report: &ContextReport) -> Vec<String> {
    report.schema.iter().map(|spec| spec.name.clone()).collect()
}

fn schema_of(report: &ContextReport) -> Vec<String> {
    report
        .schema
        .iter()
        .map(|spec| format!("{}:{}", spec.name, spec.direction.as_str()))
        .collect()
}

fn header(report: &ContextReport, view: &str, ids: Ids) -> Map<String, Value> {
    let mut out = Map::new();
    out.insert("campaign".into(), json!(report.campaign));
    out.insert("view".into(), json!(view));
    out.insert("problem".into(), json!(problem_of(&report.graph)));
    let need = need_of(&report.graph);
    if !need.is_empty() {
        out.insert("need".into(), json!(need));
    }
    out.insert("metrics".into(), json!(schema_of(report)));
    let style = match ids {
        Ids::Short => "short",
        Ids::Full => "full",
    };
    out.insert("ids".into(), json!(style));
    out
}

fn head_text(report: &ContextReport, text: &mut String) {
    let _ = writeln!(
        text,
        "{}",
        parabok_text::fill("campaign_line", &[("name", report.campaign.as_str())])
    );
    let _ = writeln!(
        text,
        "{}",
        parabok_text::fill("problem", &[("text", &problem_of(&report.graph))])
    );
}

/// Frontier first, then what died and what still needs a number, then what to do.
pub fn summary(
    app: &App,
    report: &ContextReport,
    limit: usize,
    ids: Ids,
) -> Result<(Value, String)> {
    let flat = flatten(&report.graph);
    let names = names_of(report);
    let mut ctx = Ctx {
        app,
        ids,
        seen: BTreeMap::new(),
    };
    let with = |status: &str| -> Vec<&Flat<'_>> {
        flat.iter()
            .filter(|row| row.node.status == status)
            .collect()
    };
    let frontier = with(ON_FRONTIER);
    let beaten = with(SUPERSEDED).len();
    let mut rejected = with(REJECTED);
    let mut unmeasured = with(UNMEASURED);
    rejected.sort_by_key(|row| std::cmp::Reverse(row.node.created_at));
    unmeasured.sort_by_key(|row| std::cmp::Reverse(row.node.created_at));

    let mut value = header(report, "summary", ids);
    value.insert(
        "counts".into(),
        json!({
            "variants": report.variants,
            "trials": report.trials,
            "frontier": frontier.len(),
            "superseded": beaten,
            "rejected": rejected.len(),
            "unmeasured": unmeasured.len(),
            "tokens": report.tokens,
        }),
    );
    let mut text = String::new();
    head_text(report, &mut text);
    let _ = writeln!(
        text,
        "{}",
        parabok_text::fill(
            "brief_counts",
            &[
                ("frontier", &frontier.len().to_string()),
                ("superseded", &beaten.to_string()),
                ("rejected", &rejected.len().to_string()),
                ("unmeasured", &unmeasured.len().to_string()),
                ("variants", &report.variants.to_string()),
                ("trials", &report.trials.to_string()),
            ]
        )
    );

    if !frontier.is_empty() {
        let mut cols = vec!["id".to_string(), "claim".into(), "agent".into()];
        cols.extend(names.iter().cloned());
        let mut rows = Vec::new();
        let _ = writeln!(
            text,
            "{}",
            parabok_text::fill("brief_frontier", &[("count", &frontier.len().to_string())])
        );
        for row in frontier.iter().take(limit) {
            let id = ctx.id(&row.node.variant)?;
            let claim = clip(&row.node.claim);
            let metrics = metric_text(row.node, &names);
            let _ = writeln!(text, "- {id} · {claim} · {} · {metrics}", row.node.agent);
            let mut cells = vec![json!(id), json!(claim), json!(row.node.agent)];
            cells.extend(metric_cells(row.node, &names));
            rows.push(cells);
        }
        omitted_line(&mut text, frontier.len(), limit);
        value.insert("frontier".into(), table(cols, frontier.len(), rows));
    }
    if !rejected.is_empty() {
        let cols = vec!["id".to_string(), "claim".into(), "reason".into()];
        let mut rows = Vec::new();
        let _ = writeln!(
            text,
            "{}",
            parabok_text::fill("brief_rejected", &[("count", &rejected.len().to_string())])
        );
        for row in rejected.iter().take(limit) {
            let id = ctx.id(&row.node.variant)?;
            let claim = clip(&row.node.claim);
            let reason = clip(row.node.rejection.as_deref().unwrap_or_default());
            let _ = writeln!(text, "- {id} · {claim} · {reason}");
            rows.push(vec![json!(id), json!(claim), json!(reason)]);
        }
        omitted_line(&mut text, rejected.len(), limit);
        value.insert("rejected".into(), table(cols, rejected.len(), rows));
    }
    let mut next = Vec::new();
    if !unmeasured.is_empty() {
        let cols = vec!["id".to_string(), "claim".into()];
        let mut rows = Vec::new();
        let _ = writeln!(
            text,
            "{}",
            parabok_text::fill(
                "brief_unmeasured",
                &[("count", &unmeasured.len().to_string())]
            )
        );
        for (index, row) in unmeasured.iter().take(limit).enumerate() {
            let id = ctx.id(&row.node.variant)?;
            let claim = clip(&row.node.claim);
            let _ = writeln!(text, "- {id} · {claim}");
            if index < NEXT_SCORES {
                next.push(json!({"do": "score", "variant": id, "metrics": names}));
            }
            rows.push(vec![json!(id), json!(claim)]);
        }
        omitted_line(&mut text, unmeasured.len(), limit);
        value.insert("unmeasured".into(), table(cols, unmeasured.len(), rows));
    }
    if flat.is_empty() {
        next.push(json!({"do": "seed"}));
    }
    for step in &next {
        let line = match step["do"].as_str() {
            Some("seed") => parabok_text::tr("brief_next_seed").to_string(),
            _ => parabok_text::fill(
                "brief_next_score",
                &[
                    ("id", step["variant"].as_str().unwrap_or_default()),
                    ("metrics", &names.join(", ")),
                ],
            ),
        };
        let _ = writeln!(text, "{line}");
    }
    value.insert("next".into(), Value::Array(next));
    Ok((Value::Object(value), text))
}

fn omitted_line(text: &mut String, total: usize, shown: usize) {
    if total > shown {
        let _ = writeln!(
            text,
            "{}",
            parabok_text::fill("brief_omitted", &[("count", &(total - shown).to_string())])
        );
    }
}

/// Every hypothesis as one table with its parent and who beat it.
pub fn tree(
    app: &App,
    report: &ContextReport,
    limit: usize,
    depth: Option<usize>,
    ids: Ids,
) -> Result<(Value, String)> {
    let flat = flatten(&report.graph);
    let names = names_of(report);
    let mut ctx = Ctx {
        app,
        ids,
        seen: BTreeMap::new(),
    };
    let kept: Vec<&Flat<'_>> = flat
        .iter()
        .filter(|row| depth.is_none_or(|max| row.generation <= max))
        .collect();
    let mut cols = vec![
        "id".to_string(),
        "parent".into(),
        "status".into(),
        "edge".into(),
    ];
    cols.extend(names.iter().cloned());
    cols.push("by".into());
    cols.push("claim".into());
    let mut text = String::new();
    head_text(report, &mut text);
    let _ = writeln!(
        text,
        "{}",
        parabok_text::fill("brief_tree", &[("count", &kept.len().to_string())])
    );
    let mut rows = Vec::new();
    for row in kept.iter().take(limit) {
        let id = ctx.id(&row.node.variant)?;
        let mut parents = Vec::new();
        for parent in &row.parents {
            parents.push(ctx.id(parent)?);
        }
        let parent = parents.join(",");
        let by = match row.node.beaten_by.first() {
            Some(winner) => ctx.id(&winner.variant)?,
            None => String::new(),
        };
        let claim = clip(&row.node.claim);
        let _ = writeln!(
            text,
            "{}- {id} · {} · {claim} · {}",
            "  ".repeat(row.generation),
            parabok_text::status_label(row.node.status),
            metric_text(row.node, &names)
        );
        let mut cells = vec![
            json!(id),
            json!(parent),
            json!(row.node.status),
            json!(row.node.edge.as_str()),
        ];
        cells.extend(metric_cells(row.node, &names));
        cells.push(json!(by));
        cells.push(json!(claim));
        rows.push(cells);
    }
    omitted_line(&mut text, kept.len(), limit);
    let mut value = header(report, "tree", ids);
    value.insert("hypotheses".into(), table(cols, kept.len(), rows));
    Ok((Value::Object(value), text))
}

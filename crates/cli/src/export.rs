// Deterministic JSON and TSV export of frontier, rejections, promotions, and spends.
use std::collections::BTreeMap;

use parabok_app::App;
use parabok_domain::{INVALID_INPUT, RefTag, Result, StoredRef, coded};
use serde_json::{Value, json};

use crate::args::{ExportInclude, ExportLayout};

pub struct ExportOptions<'a> {
    pub campaign: Option<&'a str>,
    pub include: ExportInclude,
    pub since: Option<&'a str>,
    pub refs: &'a [RefTag],
    pub layout: ExportLayout,
}

pub fn run(app: &App, opts: &ExportOptions<'_>) -> Result<(Value, String)> {
    let since_ms = opts.since.map(parse_since).transpose()?;
    let campaigns = match opts.campaign {
        Some(name) => {
            app.schema(name)?;
            vec![name.to_string()]
        }
        None => app.campaigns()?,
    };
    let mut frontier_out = Vec::new();
    let mut rejections_out = Vec::new();
    let mut promotions_out = Vec::new();
    let mut spends_out = Vec::new();
    let mut tsv_rows = vec!["kind\tcampaign\tid\tcreated_at\tdetail\trefs".to_string()];

    for campaign in &campaigns {
        let ref_index = index_refs(&app.refs_in(campaign)?);
        let variants = app.variants_in(campaign)?;
        let claims: BTreeMap<String, (String, i64)> = variants
            .iter()
            .filter_map(|stored| {
                stored.variant.id().ok().map(|id| {
                    (
                        id.to_hex(),
                        (stored.variant.premise.claim.clone(), stored.created_at),
                    )
                })
            })
            .collect();

        if matches!(opts.include, ExportInclude::All | ExportInclude::Frontier) {
            for row in app.frontier(campaign)? {
                let id = row.variant.to_hex();
                let created_at = claims.get(&id).map_or(0, |(_, ts)| *ts);
                let tags = lookup_refs(&ref_index, "variant", &id);
                if !passes(since_ms, created_at, &tags, opts.refs) {
                    continue;
                }
                frontier_out.push(json!({
                    "campaign": campaign,
                    "variant": id,
                    "claim": row.claim,
                    "metrics": row.metrics,
                    "created_at": created_at,
                    "refs": refs_json(&tags),
                }));
                tsv_rows.push(tsv_row(
                    "frontier", campaign, &id, created_at, &row.claim, &tags,
                ));
            }
        }

        if matches!(opts.include, ExportInclude::All | ExportInclude::Rejections) {
            for rej in app.rejections_in(campaign)? {
                let id = rej.variant.to_hex();
                let claim = claims.get(&id).map_or("", |(c, _)| c.as_str());
                let mut tags = lookup_refs(&ref_index, "variant", &id);
                merge_tags(&mut tags, &lookup_refs(&ref_index, "rejection", &id));
                if !passes(since_ms, rej.created_at, &tags, opts.refs) {
                    continue;
                }
                rejections_out.push(json!({
                    "campaign": campaign,
                    "variant": id,
                    "claim": claim,
                    "reason": rej.reason,
                    "created_at": rej.created_at,
                    "refs": refs_json(&tags),
                }));
                tsv_rows.push(tsv_row(
                    "rejection",
                    campaign,
                    &id,
                    rej.created_at,
                    &rej.reason,
                    &tags,
                ));
            }
        }

        if matches!(opts.include, ExportInclude::All | ExportInclude::Promotions) {
            for stored in &variants {
                let id = stored.variant.id()?;
                let id_hex = id.to_hex();
                for prom in app.promotions_of(&id)? {
                    let prom_key = format!("{id_hex}:{}", prom.key.dest);
                    let mut tags = lookup_refs(&ref_index, "variant", &id_hex);
                    merge_tags(&mut tags, &lookup_refs(&ref_index, "promotion", &prom_key));
                    if !passes(since_ms, prom.at, &tags, opts.refs) {
                        continue;
                    }
                    promotions_out.push(json!({
                        "campaign": campaign,
                        "variant": id_hex,
                        "dest": prom.key.dest,
                        "kind": prom.key.kind.as_str(),
                        "phase": prom.phase.as_str(),
                        "status": prom.status,
                        "forced": prom.forced,
                        "reason": prom.reason,
                        "commit": prom.commit,
                        "created_at": prom.at,
                        "refs": refs_json(&tags),
                    }));
                    let detail = format!("{} ({})", prom.key.dest, prom.phase.as_str());
                    tsv_rows.push(tsv_row(
                        "promotion",
                        campaign,
                        &id_hex,
                        prom.at,
                        &detail,
                        &tags,
                    ));
                }
            }
        }

        if matches!(opts.include, ExportInclude::All | ExportInclude::Spends) {
            for spend in app.spends_in(campaign)? {
                let id = spend.id.to_string();
                let tags = lookup_refs(&ref_index, "spend", &id);
                if !passes(since_ms, spend.created_at, &tags, opts.refs) {
                    continue;
                }
                spends_out.push(json!({
                    "campaign": campaign,
                    "id": spend.id,
                    "agent": spend.agent,
                    "tokens": spend.tokens,
                    "note": spend.note,
                    "created_at": spend.created_at,
                    "refs": refs_json(&tags),
                }));
                let detail = format!("{}:{} {}", spend.agent, spend.tokens, spend.note);
                tsv_rows.push(tsv_row(
                    "spend",
                    campaign,
                    &id,
                    spend.created_at,
                    detail.trim(),
                    &tags,
                ));
            }
        }
    }

    let value = json!({
        "schema_version": parabok_store::SCHEMA_VERSION,
        "repo": app.repo().display().to_string(),
        "campaigns": campaigns,
        "frontier": frontier_out,
        "rejections": rejections_out,
        "promotions": promotions_out,
        "spends": spends_out,
    });
    let text = match opts.layout {
        ExportLayout::Tsv => tsv_rows.join("\n"),
        ExportLayout::Json => format!(
            "exported {} campaign(s): {} frontier, {} rejections, {} promotions, {} spends",
            campaigns.len(),
            value["frontier"].as_array().map_or(0, Vec::len),
            value["rejections"].as_array().map_or(0, Vec::len),
            value["promotions"].as_array().map_or(0, Vec::len),
            value["spends"].as_array().map_or(0, Vec::len),
        ),
    };
    Ok((value, text))
}

fn index_refs(rows: &[StoredRef]) -> BTreeMap<(String, String), Vec<RefTag>> {
    let mut map: BTreeMap<(String, String), Vec<RefTag>> = BTreeMap::new();
    for row in rows {
        let entry = map
            .entry((row.entity_kind.clone(), row.entity_id.clone()))
            .or_default();
        let tag = RefTag {
            key: row.key.clone(),
            value: row.value.clone(),
        };
        if !entry.contains(&tag) {
            entry.push(tag);
        }
    }
    map
}

fn lookup_refs(
    index: &BTreeMap<(String, String), Vec<RefTag>>,
    kind: &str,
    id: &str,
) -> Vec<RefTag> {
    index
        .get(&(kind.to_string(), id.to_string()))
        .cloned()
        .unwrap_or_default()
}

fn merge_tags(target: &mut Vec<RefTag>, extra: &[RefTag]) {
    for tag in extra {
        if !target.contains(tag) {
            target.push(tag.clone());
        }
    }
}

fn passes(since_ms: Option<i64>, created_at: i64, tags: &[RefTag], filter: &[RefTag]) -> bool {
    if let Some(since) = since_ms
        && created_at < since
    {
        return false;
    }
    filter.iter().all(|wanted| tags.contains(wanted))
}

fn refs_json(tags: &[RefTag]) -> Vec<Value> {
    tags.iter()
        .map(|tag| json!({"key": tag.key, "value": tag.value}))
        .collect()
}

fn tsv_row(
    kind: &str,
    campaign: &str,
    id: &str,
    created_at: i64,
    detail: &str,
    tags: &[RefTag],
) -> String {
    let clean = detail.replace(['\t', '\r', '\n'], " ");
    let refs = tags
        .iter()
        .map(|t| format!("{}={}", t.key, t.value))
        .collect::<Vec<_>>()
        .join(",");
    format!("{kind}\t{campaign}\t{id}\t{created_at}\t{clean}\t{refs}")
}

/// Accepts Unix milliseconds or UTC ISO-8601 (`YYYY-MM-DDTHH:MM:SSZ`).
pub fn parse_since(raw: &str) -> Result<i64> {
    let trimmed = raw.trim();
    if let Ok(ms) = trimmed.parse::<i64>() {
        return Ok(ms);
    }
    parse_iso_utc(trimmed).ok_or_else(|| {
        coded(
            &INVALID_INPUT,
            "since must be Unix milliseconds or UTC ISO-8601 (YYYY-MM-DDTHH:MM:SSZ)",
        )
        .ctx("since", raw)
    })
}

fn parse_iso_utc(s: &str) -> Option<i64> {
    let body = s.strip_suffix('Z')?;
    let (date, time) = body.split_once('T')?;
    let mut d = date.split('-');
    let year: i64 = d.next()?.parse().ok()?;
    let month: u32 = d.next()?.parse().ok()?;
    let day: u32 = d.next()?.parse().ok()?;
    if d.next().is_some() || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let time_no_frac = time.split('.').next()?;
    let mut t = time_no_frac.split(':');
    let hour: u32 = t.next()?.parse().ok()?;
    let min: u32 = t.next()?.parse().ok()?;
    let sec: u32 = t.next()?.parse().ok()?;
    if t.next().is_some() || hour > 23 || min > 59 || sec > 59 {
        return None;
    }
    let days = days_from_civil(year, month as i64, day as i64);
    let secs = days * 86_400 + (hour as i64) * 3_600 + (min as i64) * 60 + (sec as i64);
    Some(secs * 1_000)
}

// Howard Hinnant's civil-from-days inverse (days since 1970-01-01).
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = y - i64::from(m <= 2);
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

#[cfg(test)]
mod tests {
    use super::parse_since;

    #[test]
    fn parses_epoch_millis_and_iso8601_utc() {
        assert_eq!(parse_since("1700000000000").unwrap(), 1_700_000_000_000);
        assert_eq!(parse_since("1970-01-01T00:00:00Z").unwrap(), 0);
        assert_eq!(
            parse_since("2026-01-01T00:00:00Z").unwrap(),
            1_767_225_600_000
        );
        assert!(parse_since("not-a-time").is_err());
    }
}

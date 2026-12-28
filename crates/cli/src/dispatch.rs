use std::collections::BTreeMap;
use std::env;
use std::path::{Path, PathBuf};

use parabok_app::{RecordRequest, SeedRequest};
use parabok_domain::{
    CAMPAIGN_NOT_FOUND, Direction, EdgeKind, Hash, INVALID_INPUT, IO_FAILURE, IdemKey, MetricSpec,
    RefTag, Result, UNKNOWN_TOOL, coded, parse_refs,
};

use crate::args::{CampaignCommand, Cli, Command, ExportLayout, Format, Ids};
use crate::effects;
use crate::exposure;
use crate::init_at;
use crate::locate::{from_repo, from_workspace};
use crate::present::{self, emit};
use crate::trace;

pub fn dispatch(cli: Cli) -> Result<()> {
    let format = cli.format;
    let repo = cli.repo.as_deref();
    if exposure::of(&cli.command) == exposure::Exposure::CliOnly
        && env::var_os(exposure::MCP_ENV).is_some()
    {
        return Err(coded(&UNKNOWN_TOOL, "command is CLI-only; a person runs it in a terminal")
            .ctx("reason", "cli_only"));
    }
    match cli.command {
        Command::Init => {
            let path = repo.unwrap_or(Path::new(".")).to_path_buf();
            let app = init_at(&path)?;
            emit(
                format,
                serde_json::json!({ "repo": app.repo() }),
                format!("initialized {}", app.repo().display()),
            );
        }
        Command::Campaign {
            action: CampaignCommand::Create { name, metrics },
        } => {
            let app = from_repo(repo)?;
            let schema = parse_schema(&metrics)?;
            app.create_campaign(&name, &schema)?;
            let labels: Vec<String> = schema
                .iter()
                .map(|spec| format!("{}:{}", spec.name, spec.direction.as_str()))
                .collect();
            emit(
                format,
                serde_json::json!({ "campaign": name, "metrics": labels }),
                format!("campaign {name}"),
            );
        }
        Command::Campaign {
            action: CampaignCommand::List,
        } => {
            let app = from_repo(repo)?;
            let names = app.campaigns()?;
            let mut schemas = Vec::new();
            for name in &names {
                let metrics = app.schema(name)?.into_iter().map(|spec| {
                    serde_json::json!({
                        "name": spec.name,
                        "direction": spec.direction.as_str(),
                    })
                });
                schemas.push(
                    serde_json::json!({ "campaign": name, "metrics": metrics.collect::<Vec<_>>() }),
                );
            }
            emit(
                format,
                serde_json::json!({ "campaigns": names, "schemas": schemas }),
                names.join("\n"),
            );
        }
        Command::Seed {
            campaign,
            path,
            premise,
            assumptions,
            intent,
            agent,
            refs,
        } => {
            let app = from_repo(repo)?;
            let campaign = sole_campaign(&app, campaign)?;
            let tags = parse_refs(&refs)?;
            let report = app.seed(SeedRequest {
                campaign: campaign.clone(),
                path,
                claim: premise,
                assumptions,
                intent,
                agent,
            })?;
            app.attach_refs(&campaign, "variant", &report.variant.to_hex(), &tags)?;
            let (value, text) = present::seed(&report);
            emit(format, value, text);
        }
        Command::Materialize { variant, into } => {
            let app = from_repo(repo)?;
            let id = app.resolve(&variant)?;
            let (value, text) = present::materialize(&app.materialize(&id, &into)?);
            emit(format, value, text);
        }
        Command::Status { workspace } => {
            let workspace = workspace.unwrap_or(cwd()?);
            let app = from_workspace(repo, &workspace)?;
            let (value, text) = present::status(&app.status(&workspace)?);
            emit(format, value, text);
        }
        Command::Record {
            workspace,
            edge,
            premise,
            assumptions,
            revises,
            intent,
            agent,
            parents,
            refs,
        } => {
            let workspace = workspace.unwrap_or(cwd()?);
            let app = from_workspace(repo, &workspace)?;
            let tags = parse_refs(&refs)?;
            let report = app.record(RecordRequest {
                workspace,
                edge: EdgeKind::parse(&edge)?,
                claim: premise,
                assumptions,
                revises: optional_hash(&app, revises)?,
                intent,
                agent,
                parents: resolve_all(&app, &parents)?,
            })?;
            app.attach_refs(&report.campaign, "variant", &report.variant.to_hex(), &tags)?;
            let mut reply = present::record(&report);
            effects::after_record(&app, &mut reply, &report)?;
            emit(format, reply.0, reply.1);
        }
        Command::Score {
            variant,
            key,
            metrics,
            from_trace,
        } => {
            let (app, id) = here(repo, variant)?;
            let before = app.standing(&id)?;
            let mut scores = parse_scores(&metrics)?;
            let mut key = key;
            if let Some(source) = from_trace {
                let evidence = trace::read(&source)?;
                trace::merge(&before.metrics, evidence.metrics, &mut scores)?;
                key.get_or_insert(evidence.key);
            }
            let key = IdemKey::parse(&key.ok_or_else(|| {
                coded(&parabok_domain::INVALID_USAGE, "score needs --key or --from-trace").ctx("field", "key")
            })?)?;
            let report = app.score(&id, &key, &scores)?;
            let mut reply = present::score(&report);
            effects::after_score(&app, &mut reply, &id, &before, &app.standing(&id)?)?;
            emit(format, reply.0, reply.1);
        }
        Command::Reject {
            variant,
            reason,
            refs,
        } => {
            let (app, id) = here(repo, variant)?;
            let tags = parse_refs(&refs)?;
            app.reject(&id, &reason)?;
            let campaign = app.variant_campaign(&id)?;
            app.attach_refs(&campaign, "rejection", &id.to_hex(), &tags)?;
            let mut reply = (
                serde_json::json!({ "variant": id.to_hex(), "rejected": true }),
                format!("rejected {}", id.to_hex()),
            );
            let after = app.standing(&id)?;
            effects::extend(&app, &mut reply, after.status, None, after.next(&id).as_ref())?;
            emit(format, reply.0, reply.1);
        }
        Command::Compare { left, right } => {
            let app = from_repo(repo)?;
            let (value, text) =
                present::compare(&app.compare(&app.resolve(&left)?, &app.resolve(&right)?)?);
            emit(format, value, text);
        }
        Command::FileDiff { left, right, path } => {
            let app = from_repo(repo)?;
            let left_id = app.resolve(&left)?;
            let right_id = app.resolve(&right)?;
            let diff = app.file_diff(&left_id, &right_id, &path)?;
            let (value, text) = present::file_diff(&left_id, &right_id, &path, &diff);
            emit(format, value, text);
        }
        Command::Frontier { campaign } => {
            let app = from_repo(repo)?;
            let campaign = sole_campaign(&app, campaign)?;
            let rows = app.frontier(&campaign)?;
            let schema = app.schema(&campaign)?;
            let (value, text) = present::frontier(&campaign, &rows, &schema);
            emit(format, value, text);
        }
        Command::Recall { campaign, query } => {
            let app = from_repo(repo)?;
            let campaign = sole_campaign(&app, campaign)?;
            let (value, text) = present::recall(&app.recall(&campaign, &query)?);
            emit(format, value, text);
        }
        Command::Why { variants } => {
            let (app, ids) = several(repo, &variants)?;
            let mut shown = Vec::new();
            for id in &ids {
                shown.push(present::why(&app.why(id)?));
            }
            let (value, text) = present::together(shown);
            emit(format, value, text);
        }
        Command::Backtrack { variant, into } => {
            let app = from_repo(repo)?;
            let (value, text) =
                present::backtrack(&app.backtrack(&app.resolve(&variant)?, into.as_deref())?);
            emit(format, value, text);
        }
        Command::Pack => {
            let app = from_repo(repo)?;
            let (value, text) = present::pack(&app.pack()?);
            emit(format, value, text);
        }
        Command::Serve { bind } => crate::remote::listen(&from_repo(repo)?, &bind, format)?,
        Command::Push {
            to,
            variant,
            campaign,
        } => {
            let app = from_repo(repo)?;
            let id = app.resolve(&variant)?;
            let campaign = sole_campaign(&app, campaign)?;
            let report = crate::remote::push_variant(&app, &to, &id, &campaign)?;
            let (value, text) = present::transfer(&report);
            emit(format, value, text);
        }
        Command::Fetch {
            from,
            variant,
            campaign,
        } => {
            let app = from_repo(repo)?;
            let id = Hash::parse(&variant)?;
            let campaign = sole_campaign(&app, campaign)?;
            let report = crate::remote::fetch_variant(&app, &from, &id, &campaign)?;
            let (value, text) = present::transfer(&report);
            emit(format, value, text);
        }
        Command::Promote {
            variant,
            dest,
            git,
            force,
            reason,
            refs,
        } => promote(format, repo, &variant, dest, git, (force, reason), &refs)?,
        Command::Context {
            campaign,
            view,
            limit,
            depth,
            ids,
        } => {
            let app = from_repo(repo)?;
            let campaign = sole_campaign(&app, campaign)?;
            let report = app.context(&campaign)?;
            let (value, text) = crate::consult::view(&app, &report, (view, limit, depth, ids))?;
            emit(format, value, text);
        }
        Command::Guide => {
            let (mut value, mut text) = crate::guide::document();
            if let Ok(app) = from_repo(repo) {
                let (live, extra) = live_repo(&app)?;
                if let Some(obj) = value.as_object_mut() {
                    obj.insert("this_repo".to_string(), live);
                }
                text.push_str(&extra);
            }
            emit(format, value, text);
        }
        Command::Capabilities => {
            let (value, text) = crate::capabilities::document();
            emit(format, value, text);
        }
        Command::Doctor => {
            let (value, text) = crate::doctor::run(repo)?;
            emit(format, value, text);
        }
        Command::Export {
            campaign,
            include,
            since,
            refs,
            layout,
        } => {
            let app = from_repo(repo)?;
            let tags = parse_refs(&refs)?;
            let (value, text) = crate::export::run(
                &app,
                &crate::export::ExportOptions {
                    campaign: campaign.as_deref(),
                    include,
                    since: since.as_deref(),
                    refs: &tags,
                    layout,
                },
            )?;
            let out_format = if layout == ExportLayout::Tsv {
                Format::Text
            } else {
                format
            };
            emit(out_format, value, text);
        }
        Command::Assistant { part } => {
            let (value, text) = crate::assistant::document(part.as_deref())?;
            emit(format, value, text);
        }
        Command::Spend {
            campaign,
            tokens,
            note,
            agent,
            refs,
        } => {
            let app = from_repo(repo)?;
            let campaign = sole_campaign(&app, campaign)?;
            let tags = parse_refs(&refs)?;
            let total = app.spend_with_refs(&campaign, &agent, tokens, &note, &tags)?;
            emit(
                format,
                serde_json::json!({ "campaign": campaign, "tokens": total, "agent": agent }),
                parabok_text::fill(
                    "spend_total",
                    &[("campaign", campaign.as_str()), ("total", &total.to_string())],
                ),
            );
        }
        Command::Setup {
            runner,
            dir,
            command,
            transport,
            url,
            dry_run,
        } => {
            let dir = dir.unwrap_or_else(|| PathBuf::from("."));
            let done = crate::setup::run(
                runner,
                &crate::setup::Options {
                    dir: &dir,
                    command: &command,
                    transport,
                    url: &url,
                    dry_run,
                },
            )?;
            let (value, text) = crate::setup::render(&done);
            emit(format, value, text);
        }
        #[cfg(feature = "tui")]
        Command::Tui => parabok_tui::run(&from_repo(repo)?)?,
        Command::Mcp {
            http: None, ..
        } => crate::mcp::serve()?,
        Command::Mcp {
            http: Some(bind),
            bearer_env,
            allow_remote,
        } => crate::mcp_http::listen(crate::mcp_http::HttpOptions {
            bind,
            bearer_env,
            allow_remote,
            format,
        })?,
        #[cfg(feature = "web")]
        Command::Web { bind } => crate::web::listen(repo, &bind, format)?,
        Command::Obsidian { vault } => crate::obsidian::install(format, repo, vault)?,
    }
    Ok(())
}

fn promote(
    format: Format,
    repo: Option<&Path>,
    variant: &str,
    dest: Option<PathBuf>,
    git: Option<PathBuf>,
    (force, reason): (bool, Option<String>),
    raw_refs: &[String],
) -> Result<()> {
    let tags: Vec<RefTag> = parse_refs(raw_refs)?;
    let reason = crate::force::reason_for(
        force,
        reason.as_deref(),
        crate::force::Policy::from_env()?,
        crate::force::stdin_is_terminal(),
    )?;
    let app = from_repo(repo)?;
    let id = app.resolve(variant)?;
    let report = match (dest, git) {
        (Some(dest), None) => app.promote_dest(&id, &dest, reason.as_deref())?,
        (None, Some(dest)) => app.promote_git(&id, &dest, reason.as_deref())?,
        _ => {
            return Err(coded(
                &INVALID_INPUT,
                "promote needs exactly one of --dest or --git",
            ));
        }
    };
    let campaign = app.variant_campaign(&id)?;
    let canonical_dest = std::fs::canonicalize(&report.dest).unwrap_or_else(|_| report.dest.clone());
    let prom_id = format!("{}:{}", id.to_hex(), canonical_dest.display());
    app.attach_refs(&campaign, "promotion", &prom_id, &tags)?;
    let (value, text) = present::promote(&report);
    emit(format, value, text);
    Ok(())
}

fn parse_schema(raw: &[String]) -> Result<Vec<MetricSpec>> {
    raw.iter()
        .map(|item| {
            let (name, direction) = item.split_once(':').ok_or_else(|| {
                coded(&INVALID_INPUT, "metric must be name:direction").ctx("metric", item)
            })?;
            Ok(MetricSpec {
                name: name.to_string(),
                direction: Direction::parse(direction)?,
            })
        })
        .collect()
}

fn parse_scores(raw: &[String]) -> Result<BTreeMap<String, f64>> {
    let mut scores = BTreeMap::new();
    for item in raw {
        let (name, value) = item
            .split_once('=')
            .ok_or_else(|| coded(&INVALID_INPUT, "score must be name=value").ctx("metric", item))?;
        let parsed = value.parse::<f64>().map_err(|_| {
            coded(&INVALID_INPUT, "metric value is not a number").ctx("metric", item)
        })?;
        scores.insert(name.to_string(), parsed);
    }
    Ok(scores)
}

fn live_repo(app: &parabok_app::App) -> Result<(serde_json::Value, String)> {
    let names = app.campaigns()?;
    let mut reports = Vec::new();
    let mut text = format!("\n{}\n", parabok_text::tr("guide_live_heading"));
    for name in &names {
        let report = app.context(name)?;
        let (value, body) =
            crate::brief::summary(app, &report, crate::consult::SUMMARY_LIMIT, Ids::Short)?;
        reports.push(value);
        text.push_str(&body);
        text.push('\n');
    }
    Ok((serde_json::Value::Array(reports), text))
}

fn optional_hash(app: &parabok_app::App, value: Option<String>) -> Result<Option<Hash>> {
    value.map(|prefix| app.resolve(&prefix)).transpose()
}

fn resolve_all(app: &parabok_app::App, prefixes: &[String]) -> Result<Vec<Hash>> {
    prefixes.iter().map(|prefix| app.resolve(prefix)).collect()
}

fn here(repo: Option<&Path>, variant: Option<String>) -> Result<(parabok_app::App, Hash)> {
    if let Some(prefix) = variant {
        let app = from_repo(repo)?;
        let id = app.resolve(&prefix)?;
        return Ok((app, id));
    }
    let workspace = cwd()?;
    let app = from_workspace(repo, &workspace)?;
    let id = app.workspace_variant(&workspace)?;
    Ok((app, id))
}

/// One app and the variants named, or the workspace variant when none is named.
fn several(repo: Option<&Path>, prefixes: &[String]) -> Result<(parabok_app::App, Vec<Hash>)> {
    if prefixes.is_empty() {
        let (app, id) = here(repo, None)?;
        return Ok((app, vec![id]));
    }
    let app = from_repo(repo)?;
    let ids = prefixes
        .iter()
        .map(|prefix| app.resolve(prefix))
        .collect::<Result<Vec<_>>>()?;
    Ok((app, ids))
}

fn sole_campaign(app: &parabok_app::App, given: Option<String>) -> Result<String> {
    if let Some(name) = given {
        return Ok(name);
    }
    match app.campaigns()?.as_slice() {
        [name] => Ok(name.clone()),
        [] => Err(coded(&CAMPAIGN_NOT_FOUND, "no campaign").ctx("fix", "campaign create")),
        names => Err(coded(&INVALID_INPUT, "name the campaign").ctx("campaigns", names.join(" "))),
    }
}

fn cwd() -> Result<PathBuf> {
    env::current_dir().map_err(|err| coded(&IO_FAILURE, err.to_string()).ctx("op", "cwd"))
}

// Promotions only append. obsidian-vault/12-Scope-Docs/CD-PRBK-24-promote-so-da-fronteira.md
use parabok_domain::{
    Begun, Contender, DestKind, Hash, ON_FRONTIER, Phase, PromotionKey, PromotionRequest,
    PromotionStore, PromotionView, Result, TrialStore, standing,
};
use rusqlite::{Connection, OptionalExtension, params};

use crate::campaigns::schema_in;
use crate::error::sql_err;
use crate::graph::Graph;
use crate::legacy::{Row, rows_of};

/// A refusal names at most this many frontier ids.
const LISTED_FRONTIER: usize = 20;

struct Line {
    dest: String,
    kind: String,
    phase: String,
    status: Option<String>,
    forced: i64,
    reason: Option<String>,
    commit: Option<String>,
    at: i64,
}

impl PromotionStore for Graph {
    fn begin_promotion(&self, request: &PromotionRequest, now: i64) -> Result<Begun> {
        let key = &request.key;
        let campaign = campaign_of(&*self.lock()?, &key.variant)?;
        self.mend_campaign(&campaign)?;
        self.write("begin promotion", |tx| {
            if let Some(view) = views_of(tx, &key.variant)?
                .into_iter()
                .find(|view| view.key == *key)
            {
                return Ok(if view.phase == Phase::Done {
                    Begun::Done(view)
                } else {
                    Begun::Resume(view)
                });
            }
            let found = standing_in(tx, &campaign, &key.variant)?;
            let forced = found.status != ON_FRONTIER;
            if forced && request.force_reason.is_none() {
                return Err(refusal(&key.variant, found.status, &found.frontier));
            }
            let reason = request.force_reason.as_deref().filter(|_| forced);
            tx.execute(
                "INSERT INTO promotions(variant, dest, kind, phase, status, forced, reason, created_at) VALUES (?1, ?2, ?3, 'pending', ?4, ?5, ?6, ?7)",
                params![
                    key.variant.to_hex(),
                    key.dest,
                    key.kind.as_str(),
                    found.status,
                    forced,
                    reason,
                    now
                ],
            )
            .map_err(|err| sql_err(err, "insert promotion"))?;
            Ok(Begun::Fresh(PromotionView {
                key: key.clone(),
                phase: Phase::Pending,
                status: found.status.to_string(),
                forced,
                reason: reason.map(str::to_string),
                commit: None,
                at: now,
            }))
        })
    }

    fn record_commit(&self, key: &PromotionKey, commit: &str, now: i64) -> Result<()> {
        self.write("record promotion commit", |tx| {
            require_phase(tx, key, Phase::Pending)?;
            tx.execute(
                "INSERT OR IGNORE INTO promotions(variant, dest, kind, phase, commit_id, created_at) VALUES (?1, ?2, ?3, 'commit', ?4, ?5)",
                params![key.variant.to_hex(), key.dest, key.kind.as_str(), commit, now],
            )
            .map_err(|err| sql_err(err, "insert promotion commit"))?;
            Ok(())
        })
    }

    fn finish_promotion(&self, key: &PromotionKey, now: i64) -> Result<()> {
        self.write("finish promotion", |tx| {
            require_phase(tx, key, Phase::Pending)?;
            if key.kind == DestKind::Git {
                require_phase(tx, key, Phase::Commit)?;
            }
            tx.execute(
                "INSERT OR IGNORE INTO promotions(variant, dest, kind, phase, created_at) VALUES (?1, ?2, ?3, 'done', ?4)",
                params![key.variant.to_hex(), key.dest, key.kind.as_str(), now],
            )
            .map_err(|err| sql_err(err, "insert promotion done"))?;
            Ok(())
        })
    }

    fn promotions_of(&self, variant: &Hash) -> Result<Vec<PromotionView>> {
        views_of(&*self.lock()?, variant)
    }
}

impl Graph {
    /// Mends legacy trials of every variant in the campaign, so the read under the lock is strict.
    fn mend_campaign(&self, campaign: &str) -> Result<()> {
        let ids = variant_ids(&*self.lock()?, campaign)?;
        for id in ids {
            self.trials_of(&id)?;
        }
        Ok(())
    }
}

fn refusal(variant: &Hash, status: &str, frontier: &[Hash]) -> parabok_domain::Error {
    let listed: Vec<String> = frontier
        .iter()
        .take(LISTED_FRONTIER)
        .map(|hash| hash.to_hex())
        .collect();
    parabok_domain::coded(
        &parabok_domain::NOT_ON_FRONTIER,
        "variant is not on the frontier",
    )
    .ctx("variant", variant.to_hex())
    .ctx("status", status)
    .ctx("frontier", listed.join(","))
    .ctx("frontier_total", frontier.len())
}

fn campaign_of(conn: &Connection, variant: &Hash) -> Result<String> {
    conn.query_row(
        "SELECT campaign FROM variants WHERE id = ?1",
        [variant.to_hex()],
        |row| row.get(0),
    )
    .optional()
    .map_err(|err| sql_err(err, "promotion variant"))?
    .ok_or_else(|| {
        parabok_domain::coded(&parabok_domain::VARIANT_NOT_FOUND, "variant not found")
            .ctx("variant", variant.to_hex())
    })
}

fn variant_ids(conn: &Connection, campaign: &str) -> Result<Vec<Hash>> {
    let mut stmt = conn
        .prepare("SELECT id FROM variants WHERE campaign = ?1 ORDER BY id")
        .map_err(|err| sql_err(err, "campaign variants"))?;
    let ids: Vec<String> = stmt
        .query_map([campaign], |row| row.get(0))
        .map_err(|err| sql_err(err, "campaign variants"))?
        .collect::<rusqlite::Result<_>>()
        .map_err(|err| sql_err(err, "campaign variants"))?;
    ids.iter().map(|id| Hash::parse(id)).collect()
}

fn standing_in(conn: &Connection, campaign: &str, target: &Hash) -> Result<parabok_domain::Standing> {
    let schema = schema_in(conn, campaign)?;
    let mut contenders = Vec::new();
    for variant in variant_ids(conn, campaign)? {
        let trials = rows_of(conn, &variant)?
            .into_iter()
            .map(Row::checked)
            .collect::<Result<Vec<_>>>()?;
        let rejected: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM rejections WHERE variant = ?1",
                [variant.to_hex()],
                |row| row.get(0),
            )
            .map_err(|err| sql_err(err, "rejection"))?;
        contenders.push(Contender {
            variant,
            trials,
            rejected: rejected > 0,
        });
    }
    standing(&schema, &contenders, target)
}

fn require_phase(conn: &Connection, key: &PromotionKey, phase: Phase) -> Result<()> {
    let found: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM promotions WHERE variant = ?1 AND dest = ?2 AND kind = ?3 AND phase = ?4",
            params![
                key.variant.to_hex(),
                key.dest,
                key.kind.as_str(),
                phase.as_str()
            ],
            |row| row.get(0),
        )
        .map_err(|err| sql_err(err, "promotion phase"))?;
    if found == 0 {
        return Err(parabok_domain::coded(
            &parabok_domain::CONFLICT,
            "promotion has not reached the phase this step needs",
        )
        .ctx("variant", key.variant.to_hex())
        .ctx("needs", phase.as_str()));
    }
    Ok(())
}

/// Each promotion of the variant folded from its rows, in the order it began.
fn views_of(conn: &Connection, variant: &Hash) -> Result<Vec<PromotionView>> {
    let mut stmt = conn
        .prepare(
            "SELECT dest, kind, phase, status, forced, reason, commit_id, created_at FROM promotions WHERE variant = ?1 ORDER BY seq",
        )
        .map_err(|err| sql_err(err, "promotions"))?;
    let lines: Vec<Line> = stmt
        .query_map([variant.to_hex()], |row| {
            Ok(Line {
                dest: row.get(0)?,
                kind: row.get(1)?,
                phase: row.get(2)?,
                status: row.get(3)?,
                forced: row.get(4)?,
                reason: row.get(5)?,
                commit: row.get(6)?,
                at: row.get(7)?,
            })
        })
        .map_err(|err| sql_err(err, "promotions"))?
        .collect::<rusqlite::Result<_>>()
        .map_err(|err| sql_err(err, "promotions"))?;
    let mut views: Vec<PromotionView> = Vec::new();
    for line in lines {
        let (Some(kind), Some(phase)) = (DestKind::parse(&line.kind), Phase::parse(&line.phase))
        else {
            return Err(parabok_domain::coded(
                &parabok_domain::INTEGRITY_FAILURE,
                "stored promotion has an unknown kind or phase",
            )
            .ctx("variant", variant.to_hex()));
        };
        let key = PromotionKey {
            variant: *variant,
            dest: line.dest,
            kind,
        };
        match views.iter_mut().find(|view| view.key == key) {
            Some(view) => {
                view.phase = view.phase.max(phase);
                if line.commit.is_some() {
                    view.commit = line.commit;
                }
            }
            None => views.push(PromotionView {
                key,
                phase,
                status: line.status.unwrap_or_default(),
                forced: line.forced != 0,
                reason: line.reason,
                commit: line.commit,
                at: line.at,
            }),
        }
    }
    Ok(views)
}

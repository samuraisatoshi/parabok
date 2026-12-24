// Trials scored as -0.0 before 0.2.0 mend on read. obsidian-vault/12-Scope-Docs/CD-PRBK-31-reparo-de-trial-com-zero-negativo.md
use std::collections::BTreeMap;

use parabok_domain::{Hash, Result, StoredTrial, Trial, legacy_negative_zeros};
use rusqlite::{Connection, OptionalExtension, params};

use crate::error::sql_err;
use crate::graph::Graph;

/// A trial row as stored, before its id is checked.
pub(crate) struct Row {
    pub id: String,
    pub created_at: i64,
    pub trial: Trial,
}

impl Row {
    fn id_matches(&self) -> bool {
        self.trial.id().to_hex() == self.id
    }

    /// The id mismatch is the old -0.0 artifact, proven by the sign-bit search.
    pub(crate) fn is_legacy(&self) -> bool {
        !self.id_matches()
            && Hash::parse(&self.id)
                .ok()
                .and_then(|stored| legacy_negative_zeros(&self.trial, &stored))
                .is_some()
    }

    pub(crate) fn checked(self) -> Result<StoredTrial> {
        if !self.id_matches() {
            return Err(parabok_domain::coded(
                &parabok_domain::INTEGRITY_FAILURE,
                "stored trial id does not match canonical id",
            )
            .ctx("trial", self.id));
        }
        Ok(StoredTrial {
            trial: self.trial,
            created_at: self.created_at,
        })
    }
}

pub(crate) fn metrics_of(conn: &Connection, id: &str) -> Result<BTreeMap<String, f64>> {
    let mut stmt = conn
        .prepare("SELECT name, value FROM trial_metrics WHERE trial = ?1 ORDER BY name")
        .map_err(|err| sql_err(err, "trial metrics"))?;
    let rows = stmt
        .query_map([id], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, f64>(1)?))
        })
        .map_err(|err| sql_err(err, "trial metrics"))?;
    rows.collect::<rusqlite::Result<_>>()
        .map_err(|err| sql_err(err, "trial metrics"))
}

pub(crate) fn nonce_from(nonce: i64, id: &str) -> Result<u64> {
    u64::try_from(nonce).map_err(|_| {
        parabok_domain::coded(&parabok_domain::INTEGRITY_FAILURE, "stored nonce is negative")
            .ctx("trial", id)
    })
}

pub(crate) fn rows_of(conn: &Connection, variant: &Hash) -> Result<Vec<Row>> {
    let mut stmt = conn
        .prepare("SELECT id, nonce, created_at FROM trials WHERE variant = ?1 ORDER BY created_at DESC, id DESC")
        .map_err(|err| sql_err(err, "trials"))?;
    let header: Vec<(String, i64, i64)> = stmt
        .query_map([variant.to_hex()], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        })
        .map_err(|err| sql_err(err, "trials"))?
        .collect::<rusqlite::Result<_>>()
        .map_err(|err| sql_err(err, "trials"))?;
    header
        .into_iter()
        .map(|(id, nonce, created_at)| {
            Ok(Row {
                trial: Trial {
                    variant: *variant,
                    nonce: nonce_from(nonce, &id)?,
                    metrics: metrics_of(conn, &id)?,
                },
                id,
                created_at,
            })
        })
        .collect()
}

impl Graph {
    /// One write transaction mends every legacy trial of the variant. Rows it cannot
    /// prove stay as they are and fail their check on the next read.
    pub(crate) fn mend_legacy_trials(&self, variant: &Hash) -> Result<()> {
        self.write("mend legacy trials", |tx| {
            tx.execute_batch("PRAGMA defer_foreign_keys = ON")
                .map_err(|err| sql_err(err, "defer foreign keys"))?;
            for row in rows_of(tx, variant)? {
                if row.is_legacy() {
                    mend(tx, &row)?;
                }
            }
            Ok(())
        })
    }
}

// Rekey to the canonical id, or merge into the identical trial that already holds it.
fn mend(conn: &Connection, row: &Row) -> Result<()> {
    let canonical = row.trial.id().to_hex();
    let held: Option<(String, i64)> = conn
        .query_row(
            "SELECT variant, nonce FROM trials WHERE id = ?1",
            [&canonical],
            |found| Ok((found.get(0)?, found.get(1)?)),
        )
        .optional()
        .map_err(|err| sql_err(err, "canonical trial lookup"))?;
    match held {
        None => rekey(conn, &row.id, &canonical),
        Some((variant, nonce)) => {
            let same = variant == row.trial.variant.to_hex()
                && u64::try_from(nonce).is_ok_and(|nonce| nonce == row.trial.nonce)
                && metrics_of(conn, &canonical)? == row.trial.metrics
                && unkeyed(conn, &row.id)?;
            if same { merge(conn, &row.id) } else { Ok(()) }
        }
    }
}

fn unkeyed(conn: &Connection, id: &str) -> Result<bool> {
    let key: Option<String> = conn
        .query_row("SELECT idem_key FROM trials WHERE id = ?1", [id], |row| {
            row.get(0)
        })
        .map_err(|err| sql_err(err, "legacy trial key"))?;
    Ok(key.is_none())
}

fn rekey(conn: &Connection, old: &str, new: &str) -> Result<()> {
    conn.execute(
        "UPDATE trial_metrics SET trial = ?2 WHERE trial = ?1",
        params![old, new],
    )
    .map_err(|err| sql_err(err, "rekey trial metrics"))?;
    conn.execute("UPDATE trials SET id = ?2 WHERE id = ?1", params![old, new])
        .map_err(|err| sql_err(err, "rekey trial"))?;
    Ok(())
}

fn merge(conn: &Connection, legacy: &str) -> Result<()> {
    conn.execute("DELETE FROM trial_metrics WHERE trial = ?1", [legacy])
        .map_err(|err| sql_err(err, "merge trial metrics"))?;
    conn.execute("DELETE FROM trials WHERE id = ?1", [legacy])
        .map_err(|err| sql_err(err, "merge trial"))?;
    Ok(())
}

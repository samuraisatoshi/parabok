use parabok_domain::{Result, Spend, SpendStore};
use rusqlite::params;

use crate::error::sql_err;
use crate::graph::Graph;

impl SpendStore for Graph {
    fn insert_spend(
        &self,
        campaign: &str,
        agent: &str,
        tokens: u64,
        note: &str,
        now: i64,
    ) -> Result<i64> {
        let tokens = i64::try_from(tokens).map_err(|_| {
            parabok_domain::coded(&parabok_domain::INVALID_INPUT, "token count is too large")
        })?;
        self.write("insert spend", |tx| {
            tx.execute(
                "INSERT INTO spends(campaign, agent, tokens, note, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![campaign, agent, tokens, note, now],
            )
            .map_err(|err| sql_err(err, "insert spend").ctx("campaign", campaign))?;
            Ok(tx.last_insert_rowid())
        })
    }

    fn spends_of(&self, campaign: &str) -> Result<Vec<Spend>> {
        let conn = self.lock()?;
        let mut stmt = conn
            .prepare(
                "SELECT id, agent, tokens, note, created_at FROM spends WHERE campaign = ?1 ORDER BY created_at, id",
            )
            .map_err(|err| sql_err(err, "list spends"))?;
        let rows = stmt
            .query_map([campaign], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, i64>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, i64>(4)?,
                ))
            })
            .map_err(|err| sql_err(err, "list spends"))?;
        let pairs: Vec<(i64, String, i64, String, i64)> = rows
            .collect::<rusqlite::Result<_>>()
            .map_err(|err| sql_err(err, "list spends"))?;
        pairs
            .into_iter()
            .map(|(id, agent, tokens, note, created_at)| {
                Ok(Spend {
                    id,
                    agent,
                    tokens: u64::try_from(tokens).map_err(|_| {
                        parabok_domain::coded(
                            &parabok_domain::INTEGRITY_FAILURE,
                            "stored token count is negative",
                        )
                    })?,
                    note,
                    created_at,
                })
            })
            .collect()
    }
}

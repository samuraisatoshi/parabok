// Correlation refs stored in SQLite without altering hypothesis hashes.
use parabok_domain::{RefStore, RefTag, Result, StoredRef};
use rusqlite::params;

use crate::error::sql_err;
use crate::graph::Graph;

impl RefStore for Graph {
    fn insert_refs(
        &self,
        campaign: &str,
        entity_kind: &str,
        entity_id: &str,
        refs: &[RefTag],
        now: i64,
    ) -> Result<()> {
        if refs.is_empty() {
            return Ok(());
        }
        self.write("insert refs", |tx| {
            for tag in refs {
                let exists: i64 = tx
                    .query_row(
                        "SELECT COUNT(*) FROM refs WHERE campaign = ?1 AND entity_kind = ?2 AND entity_id = ?3 AND key = ?4 AND value = ?5",
                        params![campaign, entity_kind, entity_id, tag.key, tag.value],
                        |row| row.get(0),
                    )
                    .map_err(|err| sql_err(err, "ref lookup"))?;
                if exists == 0 {
                    tx.execute(
                        "INSERT INTO refs(campaign, entity_kind, entity_id, key, value, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                        params![campaign, entity_kind, entity_id, tag.key, tag.value, now],
                    )
                    .map_err(|err| sql_err(err, "insert ref"))?;
                }
            }
            Ok(())
        })
    }

    fn refs_of(&self, entity_kind: &str, entity_id: &str) -> Result<Vec<RefTag>> {
        let conn = self.lock()?;
        let mut stmt = conn
            .prepare(
                "SELECT key, value FROM refs WHERE entity_kind = ?1 AND entity_id = ?2 ORDER BY key, value, id",
            )
            .map_err(|err| sql_err(err, "list refs"))?;
        let rows = stmt
            .query_map(params![entity_kind, entity_id], |row| {
                Ok(RefTag {
                    key: row.get(0)?,
                    value: row.get(1)?,
                })
            })
            .map_err(|err| sql_err(err, "list refs"))?;
        rows.collect::<rusqlite::Result<_>>()
            .map_err(|err| sql_err(err, "list refs"))
    }

    fn refs_in(&self, campaign: &str) -> Result<Vec<StoredRef>> {
        let conn = self.lock()?;
        let mut stmt = conn
            .prepare(
                "SELECT campaign, entity_kind, entity_id, key, value, created_at FROM refs WHERE campaign = ?1 ORDER BY created_at, id",
            )
            .map_err(|err| sql_err(err, "campaign refs"))?;
        let rows = stmt
            .query_map([campaign], |row| {
                Ok(StoredRef {
                    campaign: row.get(0)?,
                    entity_kind: row.get(1)?,
                    entity_id: row.get(2)?,
                    key: row.get(3)?,
                    value: row.get(4)?,
                    created_at: row.get(5)?,
                })
            })
            .map_err(|err| sql_err(err, "campaign refs"))?;
        rows.collect::<rusqlite::Result<_>>()
            .map_err(|err| sql_err(err, "campaign refs"))
    }
}

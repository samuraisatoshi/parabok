use std::sync::Arc;

use parabok_domain::Result;
use rusqlite::Transaction;

use crate::db::Db;

pub struct Graph {
    db: Arc<Db>,
}

impl Graph {
    pub(crate) fn new(db: Arc<Db>) -> Self {
        Self { db }
    }

    pub(crate) fn lock(&self) -> Result<std::sync::MutexGuard<'_, rusqlite::Connection>> {
        self.db.lock()
    }

    pub(crate) fn write<T>(
        &self,
        op: &str,
        body: impl FnMut(&Transaction<'_>) -> Result<T>,
    ) -> Result<T> {
        self.db.write(op, body)
    }
}

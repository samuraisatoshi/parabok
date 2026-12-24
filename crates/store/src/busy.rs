// Busy-write policy and retry loop: obsidian-vault/11-Domain-Reference/parabok-store-busy.md
use std::thread;
use std::time::{Duration, Instant};

use parabok_domain::{Result, STORE_BUSY};
use rusqlite::{Connection, Transaction, TransactionBehavior};

use crate::error::sql_err;

const TIMEOUT_VAR: &str = "PARABOK_BUSY_TIMEOUT_MS";
const RETRIES_VAR: &str = "PARABOK_BUSY_RETRIES";
const TOTAL_VAR: &str = "PARABOK_BUSY_TOTAL_MS";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct BusyPolicy {
    pub attempt: Duration,
    pub retries: u32,
    pub total: Duration,
}

impl Default for BusyPolicy {
    fn default() -> Self {
        Self {
            attempt: Duration::from_secs(5),
            retries: 3,
            total: Duration::from_secs(15),
        }
    }
}

impl BusyPolicy {
    pub(crate) fn from_env() -> Result<Self> {
        Self::from_lookup(|name| std::env::var(name).ok())
    }

    fn from_lookup(get: impl Fn(&str) -> Option<String>) -> Result<Self> {
        let base = Self::default();
        let attempt = number(&get, TIMEOUT_VAR, base.attempt.as_millis() as u64)?;
        let retries = number(&get, RETRIES_VAR, u64::from(base.retries))?;
        let total = number(&get, TOTAL_VAR, base.total.as_millis() as u64)?;
        if attempt == 0 || total == 0 {
            return Err(invalid(
                if attempt == 0 { TIMEOUT_VAR } else { TOTAL_VAR },
                "must be above zero",
            ));
        }
        let retries = u32::try_from(retries)
            .ok()
            .filter(|count| *count <= 100)
            .ok_or_else(|| invalid(RETRIES_VAR, "must be at most 100"))?;
        Ok(Self {
            attempt: Duration::from_millis(attempt),
            retries,
            total: Duration::from_millis(total),
        })
    }
}

fn number(get: &impl Fn(&str) -> Option<String>, name: &str, default: u64) -> Result<u64> {
    match get(name) {
        None => Ok(default),
        Some(raw) => raw
            .trim()
            .parse::<u64>()
            .map_err(|_| invalid(name, "must be a whole number")),
    }
}

fn invalid(name: &str, rule: &str) -> parabok_domain::Error {
    parabok_domain::coded(&parabok_domain::INVALID_INPUT, format!("{name} {rule}")).ctx("variable", name)
}

// Waits grow 50, 100, 200 ms; the process id spreads writers that collide.
fn backoff(retry: u32) -> Duration {
    let spread = u64::from(std::process::id() % 25);
    Duration::from_millis((50u64 << retry.min(10)) + spread)
}

// One write transaction opens with BEGIN IMMEDIATE and reruns whole when busy.
pub(crate) fn run_write<T>(
    conn: &mut Connection,
    policy: &BusyPolicy,
    op: &str,
    mut body: impl FnMut(&Transaction<'_>) -> Result<T>,
) -> Result<T> {
    let started = Instant::now();
    let mut retry = 0;
    let outcome = loop {
        let remaining = policy.total.saturating_sub(started.elapsed());
        if let Err(err) = conn.busy_timeout(policy.attempt.min(remaining)) {
            break Err(sql_err(err, op));
        }
        match attempt(conn, op, &mut body) {
            Err(err) if err.code() == STORE_BUSY => {
                let wait = backoff(retry);
                if retry >= policy.retries || started.elapsed() + wait >= policy.total {
                    break Err(err.ctx("attempts", retry + 1));
                }
                thread::sleep(wait);
                retry += 1;
            }
            other => break other,
        }
    };
    conn.busy_timeout(policy.attempt)
        .map_err(|err| sql_err(err, op))?;
    outcome
}

fn attempt<T>(
    conn: &mut Connection,
    op: &str,
    body: &mut impl FnMut(&Transaction<'_>) -> Result<T>,
) -> Result<T> {
    let tx = conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(|err| sql_err(err, op))?;
    let value = body(&tx)?;
    tx.commit().map_err(|err| sql_err(err, op))?;
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use std::path::PathBuf;

    fn lookup(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let map: HashMap<String, String> = pairs
            .iter()
            .map(|(key, value)| (key.to_string(), value.to_string()))
            .collect();
        move |name| map.get(name).cloned()
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("parabok-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir.join("graph.sqlite")
    }

    fn policy(attempt: u64, retries: u32, total: u64) -> BusyPolicy {
        BusyPolicy {
            attempt: Duration::from_millis(attempt),
            retries,
            total: Duration::from_millis(total),
        }
    }

    #[test]
    fn defaults_are_five_seconds_three_retries_fifteen_seconds() {
        let parsed = BusyPolicy::from_lookup(lookup(&[])).unwrap();
        assert_eq!(parsed, policy(5000, 3, 15000));
    }

    #[test]
    fn every_bound_is_configurable() {
        let parsed = BusyPolicy::from_lookup(lookup(&[
            (TIMEOUT_VAR, "200"),
            (RETRIES_VAR, "1"),
            (TOTAL_VAR, "900"),
        ]))
        .unwrap();
        assert_eq!(parsed, policy(200, 1, 900));
    }

    #[test]
    fn a_bad_value_is_an_error_that_names_the_variable() {
        for (name, value) in [
            (TIMEOUT_VAR, "fast"),
            (TIMEOUT_VAR, "0"),
            (TOTAL_VAR, "0"),
            (RETRIES_VAR, "101"),
            (RETRIES_VAR, "-1"),
        ] {
            let err = BusyPolicy::from_lookup(lookup(&[(name, value)])).unwrap_err();
            assert_eq!(err.code(), parabok_domain::INVALID_INPUT, "{name}={value}");
            assert!(err.message().contains(name), "{name}={value}");
        }
    }

    #[test]
    fn a_write_waits_for_a_lock_that_ends_inside_the_bound() {
        let path = scratch("busy-wait");
        let mut writer = Connection::open(&path).unwrap();
        writer.execute_batch("CREATE TABLE t(x)").unwrap();
        let holder = Connection::open(&path).unwrap();
        holder.execute_batch("BEGIN IMMEDIATE").unwrap();
        let release = thread::spawn(move || {
            thread::sleep(Duration::from_millis(300));
            holder.execute_batch("COMMIT").unwrap();
        });
        run_write(&mut writer, &policy(2000, 3, 5000), "insert", |tx| {
            tx.execute("INSERT INTO t VALUES (1)", [])
                .map_err(|err| sql_err(err, "insert"))?;
            Ok(())
        })
        .unwrap();
        release.join().unwrap();
        let rows: i64 = writer
            .query_row("SELECT COUNT(*) FROM t", [], |row| row.get(0))
            .unwrap();
        assert_eq!(rows, 1);
    }

    #[test]
    fn a_lock_held_past_the_bound_is_store_busy_within_the_bound() {
        let path = scratch("busy-bound");
        let mut writer = Connection::open(&path).unwrap();
        writer.execute_batch("CREATE TABLE t(x)").unwrap();
        let holder = Connection::open(&path).unwrap();
        holder.execute_batch("BEGIN IMMEDIATE").unwrap();
        let started = Instant::now();
        let err = run_write(&mut writer, &policy(200, 3, 700), "insert", |tx| {
            tx.execute("INSERT INTO t VALUES (1)", [])
                .map_err(|err| sql_err(err, "insert"))?;
            Ok(())
        })
        .unwrap_err();
        let elapsed = started.elapsed();
        assert_eq!(err.code(), STORE_BUSY);
        assert!(err.retryable());
        assert!(elapsed >= Duration::from_millis(200), "{elapsed:?}");
        assert!(elapsed < Duration::from_millis(1700), "{elapsed:?}");
    }

    #[test]
    fn retries_stop_at_the_retry_limit() {
        let path = scratch("busy-retries");
        let mut writer = Connection::open(&path).unwrap();
        writer.execute_batch("CREATE TABLE t(x)").unwrap();
        let holder = Connection::open(&path).unwrap();
        holder.execute_batch("BEGIN IMMEDIATE").unwrap();
        let err = run_write(&mut writer, &policy(50, 1, 10_000), "insert", |tx| {
            tx.execute("INSERT INTO t VALUES (1)", [])
                .map_err(|err| sql_err(err, "insert"))?;
            Ok(())
        })
        .unwrap_err();
        assert_eq!(err.code(), STORE_BUSY);
        let attempts = err.context().iter().find(|(key, _)| key == "attempts");
        assert_eq!(attempts.map(|(_, value)| value.as_str()), Some("2"));
    }

    #[test]
    fn a_failed_body_rolls_back_and_is_not_retried() {
        let path = scratch("busy-rollback");
        let mut writer = Connection::open(&path).unwrap();
        writer.execute_batch("CREATE TABLE t(x)").unwrap();
        let mut runs = 0;
        let err = run_write(&mut writer, &policy(50, 3, 1000), "insert", |tx| {
            runs += 1;
            tx.execute("INSERT INTO t VALUES (1)", [])
                .map_err(|err| sql_err(err, "insert"))?;
            Err::<(), _>(parabok_domain::coded(&parabok_domain::CONFLICT, "stop"))
        })
        .unwrap_err();
        assert_eq!(err.code(), parabok_domain::CONFLICT);
        assert_eq!(runs, 1);
        let rows: i64 = writer
            .query_row("SELECT COUNT(*) FROM t", [], |row| row.get(0))
            .unwrap();
        assert_eq!(rows, 0);
    }
}

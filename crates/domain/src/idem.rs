//! Caller-chosen retry key and the digest that tells a retry from a new measurement.
//! Rules: obsidian-vault/12-Scope-Docs/CD-PRBK-23-score-idempotente.md

use std::collections::BTreeMap;

use crate::trial::push_metrics;
use crate::{Hash, INVALID_INPUT, Result, coded};

pub const MAX_KEY_LEN: usize = 128;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IdemKey(String);

impl IdemKey {
    pub fn parse(raw: &str) -> Result<Self> {
        if raw.is_empty() || raw.len() > MAX_KEY_LEN {
            return Err(coded(
                &INVALID_INPUT,
                "idempotency key must have 1 to 128 characters",
            )
            .ctx("argument", "key")
            .ctx("length", raw.len()));
        }
        if let Some(bad) = raw.chars().find(|c| !allowed(*c)) {
            return Err(coded(
                &INVALID_INPUT,
                "idempotency key allows only A-Z, a-z, 0-9, '.', '_', ':' and '-'",
            )
            .ctx("argument", "key")
            .ctx("character", bad.escape_debug()));
        }
        Ok(Self(raw.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

fn allowed(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | ':' | '-')
}

/// Equal metric sets give equal digests, whatever the insert order and the sign of zero.
pub fn metrics_digest(metrics: &BTreeMap<String, f64>) -> Hash {
    let mut bytes = Vec::new();
    push_metrics(&mut bytes, metrics);
    Hash::metrics(&bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(pairs: &[(&str, f64)]) -> BTreeMap<String, f64> {
        pairs.iter().map(|(k, v)| (k.to_string(), *v)).collect()
    }

    #[test]
    fn a_key_of_one_to_128_allowed_characters_parses() {
        assert_eq!(IdemKey::parse("a").unwrap().as_str(), "a");
        let longest = "k".repeat(MAX_KEY_LEN);
        assert_eq!(IdemKey::parse(&longest).unwrap().as_str(), longest);
        let every = "AZaz09._:-";
        assert_eq!(IdemKey::parse(every).unwrap().as_str(), every);
    }

    #[test]
    fn an_empty_or_long_key_names_the_length_rule() {
        for raw in ["".to_string(), "k".repeat(MAX_KEY_LEN + 1)] {
            let err = IdemKey::parse(&raw).unwrap_err();
            assert_eq!(err.code(), crate::ErrorCode::InvalidInput);
            assert!(err.to_string().contains("1 to 128"), "{err}");
        }
    }

    #[test]
    fn a_character_outside_the_set_is_refused_and_named() {
        for raw in ["a b", "a/b", "a\n", "chave-ç", "a,b", "a=b", "\u{0661}"] {
            let err = IdemKey::parse(raw).unwrap_err();
            assert_eq!(err.code(), crate::ErrorCode::InvalidInput, "{raw:?}");
            assert!(err.to_string().contains("allows only"), "{raw:?}: {err}");
        }
    }

    #[test]
    fn the_digest_ignores_insert_order_and_the_sign_of_zero() {
        let one = set(&[("a", 1.0), ("b", -0.0)]);
        let two = set(&[("b", 0.0), ("a", 1.0)]);
        assert_eq!(metrics_digest(&one), metrics_digest(&two));
    }

    #[test]
    fn the_digest_changes_with_a_name_a_value_or_the_set() {
        let base = set(&[("a", 1.0)]);
        assert_ne!(metrics_digest(&base), metrics_digest(&set(&[("a", 2.0)])));
        assert_ne!(metrics_digest(&base), metrics_digest(&set(&[("b", 1.0)])));
        assert_ne!(
            metrics_digest(&base),
            metrics_digest(&set(&[("a", 1.0), ("b", 1.0)]))
        );
        assert_ne!(metrics_digest(&base), metrics_digest(&set(&[])));
    }
}

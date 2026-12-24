use std::collections::BTreeMap;

use crate::codec::{push_f64, push_hash, push_str, push_u32, push_u64};
use crate::{Hash, INVALID_INPUT, MetricSpec, Result, coded};

#[derive(Clone, Debug, PartialEq)]
pub struct Trial {
    pub variant: Hash,
    pub nonce: u64,
    pub metrics: BTreeMap<String, f64>,
}

impl Trial {
    pub fn canonical(&self) -> Vec<u8> {
        let mut out = Vec::new();
        push_hash(&mut out, &self.variant);
        push_u64(&mut out, self.nonce);
        push_metrics(&mut out, &self.metrics);
        out
    }

    pub fn id(&self) -> Hash {
        Hash::trial(&self.canonical())
    }
}

// One value per number: -0.0 is 0.0. obsidian-vault/13-Formal-Specs/CD-PRBK-23/review/REVIEW.md
pub fn canonical_metric(value: f64) -> f64 {
    if value == 0.0 { 0.0 } else { value }
}

// The bytes of a metric set: shared by the trial id and the retry digest.
pub(crate) fn push_metrics(out: &mut Vec<u8>, metrics: &BTreeMap<String, f64>) {
    push_u32(out, metrics.len() as u32);
    for (name, value) in metrics {
        push_str(out, name);
        push_f64(out, canonical_metric(*value));
    }
}

/// What a keyed insert did: wrote a row, or found the row this key already owns.
#[derive(Clone, Debug, PartialEq)]
pub enum KeyedInsert {
    Stored(Hash),
    Duplicate { id: Hash, stored: StoredTrial },
}

#[derive(Clone, Debug, PartialEq)]
pub struct StoredTrial {
    pub trial: Trial,
    pub created_at: i64,
}

pub fn validate_score(schema: &[MetricSpec], metrics: &BTreeMap<String, f64>) -> Result<()> {
    for (name, value) in metrics {
        if !value.is_finite() {
            return Err(coded(&INVALID_INPUT, "metric is not finite").ctx("metric", name));
        }
        if !schema.iter().any(|spec| spec.name == *name) {
            return Err(coded(&INVALID_INPUT, "unknown metric").ctx("metric", name));
        }
    }
    Ok(())
}

pub fn is_complete(schema: &[MetricSpec], metrics: &BTreeMap<String, f64>) -> bool {
    schema.iter().all(|spec| metrics.contains_key(&spec.name))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{EdgeKind, Premise, Variant};

    #[test]
    fn trial_does_not_change_variant_id() {
        let variant = Variant {
            tree: Hash::blob(b"t"),
            parents: vec![],
            edge: EdgeKind::Seed,
            premise: Premise {
                claim: "c".into(),
                assumptions: vec![],
                revises: None,
            },
            intent: String::new(),
            agent: "a".into(),
        };
        let id = variant.id().unwrap();
        let trial = Trial {
            variant: id,
            nonce: 9,
            metrics: BTreeMap::from([("tests_passed".into(), 1.0)]),
        };
        assert_ne!(trial.id(), id);
        assert_eq!(variant.id().unwrap(), id);
        assert!(
            !variant
                .canonical()
                .unwrap()
                .windows(12)
                .any(|w| w == b"tests_passed")
        );
    }

    #[test]
    fn negative_zero_and_zero_are_one_trial() {
        let at = |value: f64| Trial {
            variant: Hash::blob(b"v"),
            nonce: 1,
            metrics: BTreeMap::from([("m".into(), value)]),
        };
        assert_eq!(at(-0.0).id(), at(0.0).id());
        assert_ne!(at(0.0).id(), at(1.0).id());
        assert_eq!(canonical_metric(-0.0).to_bits(), 0.0f64.to_bits());
        assert_eq!(canonical_metric(-2.5), -2.5);
    }
}

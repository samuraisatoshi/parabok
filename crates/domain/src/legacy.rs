//! Trials scored as -0.0 before 0.2.0. obsidian-vault/12-Scope-Docs/CD-PRBK-31-reparo-de-trial-com-zero-negativo.md

use crate::codec::{push_f64, push_hash, push_str, push_u32, push_u64};
use crate::{Hash, Trial};

/// Most zero-valued metrics one trial may carry and still be searched: 2^16 hashes.
pub const MAX_LEGACY_ZEROS: usize = 16;

/// The zero metrics whose sign bit gives `stored` as id, or `None` when no assignment does.
///
/// The all-positive assignment is the canonical id and is not a legacy one, so it is skipped.
pub fn legacy_negative_zeros(trial: &Trial, stored: &Hash) -> Option<Vec<String>> {
    let zeros: Vec<&String> = trial
        .metrics
        .iter()
        .filter(|(_, value)| **value == 0.0)
        .map(|(name, _)| name)
        .collect();
    if zeros.is_empty() || zeros.len() > MAX_LEGACY_ZEROS {
        return None;
    }
    (1u32..(1u32 << zeros.len())).find_map(|mask| {
        let negative = |name: &String| {
            zeros
                .iter()
                .position(|zero| *zero == name)
                .is_some_and(|bit| mask & (1 << bit) != 0)
        };
        let mut bytes = Vec::new();
        push_hash(&mut bytes, &trial.variant);
        push_u64(&mut bytes, trial.nonce);
        push_u32(&mut bytes, trial.metrics.len() as u32);
        for (name, value) in &trial.metrics {
            push_str(&mut bytes, name);
            push_f64(&mut bytes, if negative(name) { -0.0 } else { *value });
        }
        (Hash::trial(&bytes) == *stored).then(|| {
            zeros
                .iter()
                .enumerate()
                .filter(|(bit, _)| mask & (1 << bit) != 0)
                .map(|(_, name)| (*name).clone())
                .collect()
        })
    })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    fn trial(pairs: &[(&str, f64)]) -> Trial {
        Trial {
            variant: Hash::blob(b"v"),
            nonce: 7,
            metrics: pairs.iter().map(|(k, v)| (k.to_string(), *v)).collect(),
        }
    }

    // What 0.1.2 stored as the id: the bytes of the metrics exactly as scored.
    fn old_id(trial: &Trial, scored: &[(&str, f64)]) -> Hash {
        let mut bytes = Vec::new();
        push_hash(&mut bytes, &trial.variant);
        push_u64(&mut bytes, trial.nonce);
        let all: BTreeMap<&str, f64> = scored.iter().copied().collect();
        push_u32(&mut bytes, all.len() as u32);
        for (name, value) in &all {
            push_str(&mut bytes, name);
            push_f64(&mut bytes, *value);
        }
        Hash::trial(&bytes)
    }

    #[test]
    fn one_negative_zero_is_named() {
        let read = trial(&[("a", 0.0), ("b", 5.0), ("c", 0.0)]);
        let id = old_id(&read, &[("a", -0.0), ("b", 5.0), ("c", 0.0)]);
        assert_ne!(id, read.id());
        assert_eq!(legacy_negative_zeros(&read, &id), Some(vec!["a".into()]));
    }

    #[test]
    fn two_negative_zeros_are_named_in_metric_order() {
        let read = trial(&[("a", 0.0), ("b", 1.5), ("c", 0.0)]);
        let id = old_id(&read, &[("a", -0.0), ("b", 1.5), ("c", -0.0)]);
        assert_eq!(
            legacy_negative_zeros(&read, &id),
            Some(vec!["a".into(), "c".into()])
        );
    }

    #[test]
    fn every_zero_negative_is_found() {
        let read = trial(&[("a", 0.0), ("b", 0.0)]);
        let id = old_id(&read, &[("a", -0.0), ("b", -0.0)]);
        assert_eq!(
            legacy_negative_zeros(&read, &id),
            Some(vec!["a".into(), "b".into()])
        );
    }

    #[test]
    fn the_canonical_id_is_not_a_legacy_id() {
        let read = trial(&[("a", 0.0), ("b", 5.0)]);
        assert_eq!(legacy_negative_zeros(&read, &read.id()), None);
    }

    #[test]
    fn a_trial_without_zero_values_has_no_legacy_id() {
        let read = trial(&[("a", 1.0)]);
        assert_eq!(legacy_negative_zeros(&read, &Hash::blob(b"other")), None);
    }

    #[test]
    fn a_mismatch_the_sign_does_not_explain_stays_unexplained() {
        let read = trial(&[("a", 0.0), ("b", 5.0)]);
        let tampered_value = old_id(&read, &[("a", -0.0), ("b", 6.0)]);
        assert_eq!(legacy_negative_zeros(&read, &tampered_value), None);
        let mut other_nonce = read.clone();
        other_nonce.nonce = 8;
        let id = old_id(&other_nonce, &[("a", -0.0), ("b", 5.0)]);
        assert_eq!(legacy_negative_zeros(&read, &id), None);
        assert_eq!(legacy_negative_zeros(&read, &Hash::blob(b"junk")), None);
    }

    #[test]
    fn more_zero_metrics_than_the_bound_are_not_searched() {
        let names: Vec<String> = (0..=MAX_LEGACY_ZEROS).map(|i| format!("m{i:02}")).collect();
        let pairs: Vec<(&str, f64)> = names.iter().map(|n| (n.as_str(), 0.0)).collect();
        let read = trial(&pairs);
        let scored: Vec<(&str, f64)> = pairs.iter().map(|(n, _)| (*n, -0.0)).collect();
        let id = old_id(&read, &scored);
        assert_eq!(legacy_negative_zeros(&read, &id), None);
    }

    #[test]
    fn the_bound_itself_is_searched() {
        let names: Vec<String> = (0..MAX_LEGACY_ZEROS).map(|i| format!("m{i:02}")).collect();
        let pairs: Vec<(&str, f64)> = names.iter().map(|n| (n.as_str(), 0.0)).collect();
        let read = trial(&pairs);
        let scored: Vec<(&str, f64)> = pairs
            .iter()
            .enumerate()
            .map(|(i, (n, _))| (*n, if i == 11 { -0.0 } else { 0.0 }))
            .collect();
        let id = old_id(&read, &scored);
        assert_eq!(legacy_negative_zeros(&read, &id), Some(vec!["m11".into()]));
    }
}

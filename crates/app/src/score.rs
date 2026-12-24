use std::collections::BTreeMap;

use parabok_domain::{Hash, IdemKey, KeyedInsert, Result, Trial, canonical_metric, validate_score};

use crate::{App, ScoreReport};

impl App {
    // A retry carries the same key: obsidian-vault/12-Scope-Docs/CD-PRBK-23-score-idempotente.md
    pub fn score(
        &self,
        variant: &Hash,
        key: &IdemKey,
        metrics: &BTreeMap<String, f64>,
    ) -> Result<ScoreReport> {
        let stored = self.ports.variants.get_variant(variant)?;
        let schema = self.ports.campaigns.schema_of(&stored.campaign)?;
        validate_score(&schema, metrics)?;
        let trial = Trial {
            variant: *variant,
            nonce: self.ports.clock.nonce(),
            metrics: metrics.clone(),
        };
        let now = self.ports.clock.now_millis();
        Ok(
            match self.ports.trials.insert_keyed_trial(&trial, key, now)? {
                KeyedInsert::Stored(id) => ScoreReport {
                    trial: id,
                    variant: *variant,
                    duplicate: false,
                    created_at: now,
                    metrics: metrics
                        .iter()
                        .map(|(name, value)| (name.clone(), canonical_metric(*value)))
                        .collect(),
                },
                KeyedInsert::Duplicate { id, stored } => ScoreReport {
                    trial: id,
                    variant: *variant,
                    duplicate: true,
                    created_at: stored.created_at,
                    metrics: stored.trial.metrics,
                },
            },
        )
    }

    pub fn reject(&self, variant: &Hash, reason: &str) -> Result<()> {
        self.ports
            .trials
            .reject(variant, reason, self.ports.clock.now_millis())
    }
}

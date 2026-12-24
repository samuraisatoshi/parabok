// What a write changed and what to do next: obsidian-vault/12-Scope-Docs/CD-PRBK-10-respostas-com-mudanca.md
use parabok_domain::{Hash, Result};

use crate::App;
use crate::context::status_of;
use crate::query::{metrics_of, who_beats};

/// Where one hypothesis stands in its campaign at one moment.
#[derive(Clone, Debug)]
pub struct Standing {
    pub campaign: String,
    pub status: &'static str,
    /// The frontier of the campaign, in the order `frontier` lists it.
    pub frontier: Vec<Hash>,
    /// Frontier hypotheses that dominate this one; empty unless it is superseded.
    pub beaten_by: Vec<Hash>,
    pub metrics: Vec<String>,
}

/// What a write did to the frontier.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Effect {
    pub entered: bool,
    pub beat: Vec<Hash>,
}

/// The one action that moves the campaign forward.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Next {
    Score { variant: Hash, metrics: Vec<String> },
    Record { parent: Hash },
}

impl Standing {
    /// Compared with the standing before the write; a replay changes nothing.
    pub fn effect_since(&self, before: &Standing, variant: &Hash) -> Effect {
        let on_frontier = self.frontier.contains(variant);
        Effect {
            entered: on_frontier && !before.frontier.contains(variant),
            beat: before
                .frontier
                .iter()
                .filter(|id| *id != variant && !self.frontier.contains(id))
                .copied()
                .collect(),
        }
    }

    pub fn next(&self, variant: &Hash) -> Option<Next> {
        match self.status {
            parabok_domain::ON_FRONTIER => Some(Next::Record { parent: *variant }),
            parabok_domain::SUPERSEDED => self
                .beaten_by
                .first()
                .map(|winner| Next::Record { parent: *winner }),
            parabok_domain::UNMEASURED => Some(Next::Score {
                variant: *variant,
                metrics: self.metrics.clone(),
            }),
            _ => self
                .frontier
                .first()
                .map(|best| Next::Record { parent: *best }),
        }
    }
}

impl App {
    pub fn standing(&self, variant: &Hash) -> Result<Standing> {
        let stored = self.ports.variants.get_variant(variant)?;
        let schema = self.ports.campaigns.schema_of(&stored.campaign)?;
        let trials = self.ports.trials.trials_of(variant)?;
        let metrics = metrics_of(&trials, &schema);
        let rows = self.frontier(&stored.campaign)?;
        let on_frontier = rows.iter().any(|row| row.variant == *variant);
        let rejected = self.ports.trials.rejection_of(variant)?.is_some();
        let beaten_by = if rejected || on_frontier {
            Vec::new()
        } else {
            who_beats(
                &schema,
                metrics.as_ref(),
                &rows
                    .iter()
                    .map(|row| (row.variant, row.claim.as_str(), &row.metrics))
                    .collect::<Vec<_>>(),
            )?
            .into_iter()
            .map(|beaten| beaten.variant)
            .collect()
        };
        Ok(Standing {
            status: status_of(rejected, on_frontier, metrics.is_some()),
            campaign: stored.campaign,
            frontier: rows.iter().map(|row| row.variant).collect(),
            beaten_by,
            metrics: schema.iter().map(|spec| spec.name.clone()).collect(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(byte: u8) -> Hash {
        Hash::from_bytes([byte; 32])
    }

    fn standing(status: &'static str, frontier: &[u8], beaten_by: &[u8]) -> Standing {
        Standing {
            campaign: "c".into(),
            status,
            frontier: frontier.iter().map(|byte| id(*byte)).collect(),
            beaten_by: beaten_by.iter().map(|byte| id(*byte)).collect(),
            metrics: vec!["speed".into()],
        }
    }

    #[test]
    fn entering_and_beating_come_from_the_frontier_difference() {
        let before = standing(parabok_domain::UNMEASURED, &[1, 2], &[]);
        let after = standing(parabok_domain::ON_FRONTIER, &[3], &[]);
        let effect = after.effect_since(&before, &id(3));
        assert!(effect.entered);
        assert_eq!(effect.beat, vec![id(1), id(2)]);
    }

    #[test]
    fn a_replay_changes_nothing() {
        let both = standing(parabok_domain::ON_FRONTIER, &[1, 3], &[]);
        let effect = both.effect_since(&both, &id(3));
        assert_eq!(
            effect,
            Effect {
                entered: false,
                beat: vec![]
            }
        );
    }

    #[test]
    fn each_status_has_one_next_step() {
        let variant = id(9);
        assert_eq!(
            standing(parabok_domain::ON_FRONTIER, &[9], &[]).next(&variant),
            Some(Next::Record { parent: variant })
        );
        assert_eq!(
            standing(parabok_domain::SUPERSEDED, &[1], &[1]).next(&variant),
            Some(Next::Record { parent: id(1) })
        );
        assert_eq!(
            standing(parabok_domain::UNMEASURED, &[1], &[]).next(&variant),
            Some(Next::Score {
                variant,
                metrics: vec!["speed".into()]
            })
        );
        assert_eq!(
            standing(parabok_domain::REJECTED, &[1], &[]).next(&variant),
            Some(Next::Record { parent: id(1) })
        );
        assert_eq!(
            standing(parabok_domain::REJECTED, &[], &[]).next(&variant),
            None
        );
    }
}

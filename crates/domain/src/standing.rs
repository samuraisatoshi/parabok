// Where a variant stands against its campaign. obsidian-vault/13-Formal-Specs/CD-PRBK-24/PromoteFrontier.tla
use crate::{
    Hash, MetricSpec, ON_FRONTIER, REJECTED, Result, SUPERSEDED, ScoreRelation, ScoredVariant,
    StoredTrial, UNMEASURED, compare_scores, frontier, is_complete,
};

/// One variant of a campaign with everything the standing needs.
#[derive(Clone, Debug)]
pub struct Contender {
    pub variant: Hash,
    pub trials: Vec<StoredTrial>,
    pub rejected: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Standing {
    pub status: &'static str,
    pub frontier: Vec<Hash>,
}

/// The complete trials no other complete trial of the same variant dominates.
pub fn undominated_complete<'a>(
    trials: &'a [StoredTrial],
    schema: &[MetricSpec],
) -> Vec<&'a StoredTrial> {
    let complete: Vec<usize> = trials
        .iter()
        .enumerate()
        .filter(|(_, trial)| is_complete(schema, &trial.trial.metrics))
        .map(|(index, _)| index)
        .collect();
    complete
        .iter()
        .copied()
        .filter(|index| {
            !complete.iter().any(|other| {
                *other != *index
                    && matches!(
                        compare_scores(
                            schema,
                            &trials[*other].trial.metrics,
                            &trials[*index].trial.metrics,
                        ),
                        Ok(ScoreRelation::LeftDominates)
                    )
            })
        })
        .map(|index| &trials[index])
        .collect()
}

/// The standing of `target` among `contenders`, and the frontier ids in id order.
pub fn standing(
    schema: &[MetricSpec],
    contenders: &[Contender],
    target: &Hash,
) -> Result<Standing> {
    let mut scored = Vec::new();
    for contender in contenders {
        for trial in undominated_complete(&contender.trials, schema) {
            scored.push(ScoredVariant {
                variant: contender.variant,
                metrics: trial.trial.metrics.clone(),
                rejected: contender.rejected,
            });
        }
    }
    let mut ids: Vec<Hash> = frontier(schema, &scored)?
        .into_iter()
        .map(|item| item.variant)
        .collect();
    ids.dedup();
    let own = contenders.iter().find(|item| item.variant == *target);
    let status = match own {
        Some(item) if item.rejected => REJECTED,
        _ if ids.contains(target) => ON_FRONTIER,
        Some(item) if !undominated_complete(&item.trials, schema).is_empty() => SUPERSEDED,
        _ => UNMEASURED,
    };
    Ok(Standing {
        status,
        frontier: ids,
    })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::{Direction, Trial};

    fn schema() -> Vec<MetricSpec> {
        vec![
            MetricSpec {
                name: "pass".into(),
                direction: Direction::Higher,
            },
            MetricSpec {
                name: "ms".into(),
                direction: Direction::Lower,
            },
        ]
    }

    fn contender(byte: u8, scores: &[(f64, f64)], rejected: bool) -> Contender {
        let variant = Hash::blob(&[byte]);
        let trials = scores
            .iter()
            .enumerate()
            .map(|(nonce, (pass, ms))| StoredTrial {
                trial: Trial {
                    variant,
                    nonce: nonce as u64,
                    metrics: BTreeMap::from([("pass".into(), *pass), ("ms".into(), *ms)]),
                },
                created_at: 0,
            })
            .collect();
        Contender {
            variant,
            trials,
            rejected,
        }
    }

    fn status_of(items: &[Contender], index: usize) -> &'static str {
        standing(&schema(), items, &items[index].variant)
            .unwrap()
            .status
    }

    #[test]
    fn each_status_is_judged_per_declared_direction() {
        let items = vec![
            contender(1, &[(10.0, 50.0)], false),
            contender(2, &[(10.0, 40.0)], false),
            contender(3, &[(12.0, 45.0)], false),
            contender(4, &[], false),
            contender(5, &[(99.0, 1.0)], true),
        ];
        assert_eq!(status_of(&items, 0), SUPERSEDED);
        assert_eq!(status_of(&items, 1), ON_FRONTIER);
        assert_eq!(status_of(&items, 2), ON_FRONTIER);
        assert_eq!(status_of(&items, 3), UNMEASURED);
        assert_eq!(status_of(&items, 4), REJECTED);
    }

    #[test]
    fn a_rejected_rival_does_not_supersede() {
        let items = vec![
            contender(1, &[(10.0, 50.0)], false),
            contender(2, &[(99.0, 1.0)], true),
        ];
        assert_eq!(status_of(&items, 0), ON_FRONTIER);
    }

    #[test]
    fn the_frontier_lists_each_variant_once_in_id_order() {
        let items = vec![
            contender(1, &[(10.0, 50.0), (11.0, 60.0)], false),
            contender(2, &[(12.0, 70.0)], false),
        ];
        let found = standing(&schema(), &items, &items[0].variant).unwrap();
        let mut sorted = found.frontier.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(found.frontier, sorted);
        assert_eq!(found.frontier.len(), 2);
    }

    #[test]
    fn a_partial_trial_leaves_the_variant_unmeasured() {
        let mut item = contender(1, &[(10.0, 50.0)], false);
        item.trials[0].trial.metrics.remove("ms");
        let items = vec![item];
        assert_eq!(status_of(&items, 0), UNMEASURED);
    }
}

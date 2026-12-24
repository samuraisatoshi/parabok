use parabok_domain::Result;

use crate::query::metrics_of;
use crate::{App, CloudPoint};

impl App {
    /// Every hypothesis of a campaign with its status and best complete score.
    pub fn cloud(&self, campaign: &str) -> Result<Vec<CloudPoint>> {
        let schema = self.ports.campaigns.schema_of(campaign)?;
        let frontier_rows = self.frontier(campaign)?;
        let mut points = Vec::new();
        for stored in self.ports.variants.variants_in(campaign)? {
            let id = stored.variant.id()?;
            let metrics = metrics_of(&self.ports.trials.trials_of(&id)?, &schema);
            let status = if self.ports.trials.rejection_of(&id)?.is_some() {
                parabok_domain::REJECTED
            } else if frontier_rows.iter().any(|row| row.variant == id) {
                parabok_domain::ON_FRONTIER
            } else if metrics.is_some() {
                parabok_domain::SUPERSEDED
            } else {
                parabok_domain::UNMEASURED
            };
            points.push(CloudPoint {
                variant: id,
                claim: stored.variant.premise.claim,
                status,
                metrics,
            });
        }
        Ok(points)
    }
}

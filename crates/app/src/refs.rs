// Application helpers for correlation refs and governance export reads.
use parabok_domain::{
    Hash, PromotionView, RefTag, Result, Spend, StoredRef, StoredRejection, StoredVariant,
};

use crate::App;

impl App {
    pub fn attach_refs(
        &self,
        campaign: &str,
        entity_kind: &str,
        entity_id: &str,
        refs: &[RefTag],
    ) -> Result<()> {
        if refs.is_empty() {
            return Ok(());
        }
        self.ports.refs.insert_refs(
            campaign,
            entity_kind,
            entity_id,
            refs,
            self.ports.clock.now_millis(),
        )
    }

    pub fn refs_of(&self, entity_kind: &str, entity_id: &str) -> Result<Vec<RefTag>> {
        self.ports.refs.refs_of(entity_kind, entity_id)
    }

    pub fn refs_in(&self, campaign: &str) -> Result<Vec<StoredRef>> {
        self.ports.refs.refs_in(campaign)
    }

    pub fn rejections_in(&self, campaign: &str) -> Result<Vec<StoredRejection>> {
        self.ports.trials.rejections_in(campaign)
    }

    pub fn spends_in(&self, campaign: &str) -> Result<Vec<Spend>> {
        self.ports.spends.spends_of(campaign)
    }

    pub fn variants_in(&self, campaign: &str) -> Result<Vec<StoredVariant>> {
        self.ports.variants.variants_in(campaign)
    }

    pub fn promotions_of(&self, variant: &Hash) -> Result<Vec<PromotionView>> {
        self.ports.promotions.promotions_of(variant)
    }

    pub fn variant_campaign(&self, variant: &Hash) -> Result<String> {
        Ok(self.ports.variants.get_variant(variant)?.campaign)
    }

    pub fn spend_with_refs(
        &self,
        campaign: &str,
        agent: &str,
        tokens: u64,
        note: &str,
        refs: &[RefTag],
    ) -> Result<u64> {
        if tokens == 0 {
            return Err(parabok_domain::coded(
                &parabok_domain::INVALID_INPUT,
                "tokens must be greater than zero",
            ));
        }
        if agent.is_empty() {
            return Err(parabok_domain::coded(
                &parabok_domain::INVALID_INPUT,
                "agent is empty",
            ));
        }
        self.ports.campaigns.schema_of(campaign)?;
        let now = self.ports.clock.now_millis();
        let spend_id = self
            .ports
            .spends
            .insert_spend(campaign, agent, tokens, note, now)?;
        if !refs.is_empty() {
            self.ports
                .refs
                .insert_refs(campaign, "spend", &spend_id.to_string(), refs, now)?;
        }
        Ok(self
            .ports
            .spends
            .spends_of(campaign)?
            .iter()
            .map(|spend| spend.tokens)
            .sum())
    }
}

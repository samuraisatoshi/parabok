//! Application services. Depends only on domain ports.

#![forbid(unsafe_code)]

mod cloud;
mod context;
mod effect;
mod exchange;
mod ids;
mod materialize;
mod pack;
mod pathutil;
mod place;
mod promote;
mod query;
mod record;
mod refs;
mod reports;
mod score;
mod seed;
mod status;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use parabok_domain::{
    BlobCache, CampaignStore, CheckoutWrite, Clock, DirectoryScan, GitPort, IndexIo, MarkerIo,
    ObjectStore, PromotionStore, RecallStore, RefStore, SpendStore, TrialStore, VariantStore,
    WorkspaceRegistry,
};

pub use context::{ContextNode, ContextReport};
pub use effect::{Effect, Next, Standing};
pub use exchange::{AcceptReport, ObjectBytes, Offer};
pub use record::RecordRequest;
pub use reports::*;
pub use seed::SeedRequest;

pub struct Ports {
    pub repo: PathBuf,
    pub objects: Arc<dyn ObjectStore>,
    pub cache: Arc<dyn BlobCache>,
    pub campaigns: Arc<dyn CampaignStore>,
    pub variants: Arc<dyn VariantStore>,
    pub trials: Arc<dyn TrialStore>,
    pub promotions: Arc<dyn PromotionStore>,
    pub spends: Arc<dyn SpendStore>,
    pub recall: Arc<dyn RecallStore>,
    pub refs: Arc<dyn RefStore>,
    pub workspaces: Arc<dyn WorkspaceRegistry>,
    pub scan: Arc<dyn DirectoryScan>,
    pub checkout: Arc<dyn CheckoutWrite>,
    pub index: Arc<dyn IndexIo>,
    pub marker: Arc<dyn MarkerIo>,
    pub clock: Arc<dyn Clock>,
    pub git: Arc<dyn GitPort>,
}

pub struct App {
    pub(crate) ports: Ports,
}

impl App {
    pub fn new(ports: Ports) -> Self {
        Self { ports }
    }

    pub fn repo(&self) -> &Path {
        &self.ports.repo
    }

    pub(crate) fn repo_string(&self) -> parabok_domain::Result<String> {
        self.ports.repo.to_str().map(str::to_string).ok_or_else(|| {
            parabok_domain::coded(&parabok_domain::INVALID_INPUT, "repo path is not utf-8")
        })
    }
}

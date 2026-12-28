//! Composition root.
#![forbid(unsafe_code)]

mod args;
mod assistant;
mod brief;
mod capabilities;
mod consult;
mod dispatch;
mod doctor;
mod effects;
mod error_body;
mod export;
mod exposure;
mod force;
mod guide;
mod locate;
mod mcp;
mod mcp_dispatch;
mod mcp_http;
mod mcp_http_wire;
mod mcp_prompts;
mod mcp_resources;
mod mcp_roots;
mod mcp_tools;
mod notes;
mod obsidian;
mod present;
mod present_analysis;
mod remote;
mod setup;
mod trace;
#[cfg(feature = "web")]
mod web;
#[cfg(feature = "web")]
mod web_page;
mod wire;

use std::path::Path;
use std::sync::Arc;

use parabok_app::{App, Ports};
use parabok_domain::{
    BlobCache, CampaignStore, CheckoutWrite, Clock, DirectoryScan, GitPort, IO_FAILURE, IndexIo,
    MarkerIo, ObjectStore, PromotionStore, RecallStore, RefStore, Result, SpendStore, TrialStore,
    VariantStore, WorkspaceRegistry, coded,
};
use parabok_store::{
    GitProcess, Graph, Objects, Opened, SystemClock, WorkspaceFs, find_repo, init_repo, open_repo,
};

/// Structured error body for stderr output.
pub fn error_body(err: &parabok_domain::Error) -> serde_json::Value {
    error_body::body(err)
}

pub fn init_at(path: &Path) -> Result<App> {
    std::fs::create_dir_all(path).map_err(|err| {
        coded(&IO_FAILURE, err.to_string())
            .ctx("op", "create")
            .ctx("path", path.display().to_string())
    })?;
    Ok(compose(init_repo(path)?))
}

pub fn open_at(path: &Path) -> Result<App> {
    Ok(compose(open_repo(path)?))
}

pub fn find_at(start: &Path) -> Result<App> {
    open_at(&find_repo(start)?)
}

pub fn run() -> Result<()> {
    parabok_text::install(parabok_text::from_env());
    dispatch::dispatch(args::parse()?)
}

fn compose(opened: Opened) -> App {
    notes::store_opened(&opened.repo);
    let objects: Arc<Objects> = opened.objects;
    let graph: Arc<Graph> = opened.graph;
    let files: Arc<WorkspaceFs> = opened.files;
    let clock: Arc<SystemClock> = opened.clock;
    let git: Arc<GitProcess> = opened.git;
    let objects_store: Arc<dyn ObjectStore> = objects.clone();
    let cache: Arc<dyn BlobCache> = objects;
    let campaigns: Arc<dyn CampaignStore> = graph.clone();
    let variants: Arc<dyn VariantStore> = graph.clone();
    let trials: Arc<dyn TrialStore> = graph.clone();
    let promotions: Arc<dyn PromotionStore> = graph.clone();
    let spends: Arc<dyn SpendStore> = graph.clone();
    let recall: Arc<dyn RecallStore> = graph.clone();
    let refs: Arc<dyn RefStore> = graph.clone();
    let workspaces: Arc<dyn WorkspaceRegistry> = graph;
    let scan: Arc<dyn DirectoryScan> = files.clone();
    let checkout: Arc<dyn CheckoutWrite> = files.clone();
    let index: Arc<dyn IndexIo> = files.clone();
    let marker: Arc<dyn MarkerIo> = files;
    let clock: Arc<dyn Clock> = clock;
    let git: Arc<dyn GitPort> = git;
    App::new(Ports {
        repo: opened.repo,
        objects: objects_store,
        cache,
        campaigns,
        variants,
        trials,
        promotions,
        spends,
        recall,
        refs,
        workspaces,
        scan,
        checkout,
        index,
        marker,
        clock,
        git,
    })
}

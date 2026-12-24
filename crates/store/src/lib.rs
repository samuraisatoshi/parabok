//! Driven adapters: object log, SQLite, filesystem, and git.

mod busy;
mod campaigns;
mod checkout;
mod clock;
mod db;
mod error;
mod git;
mod graph;
mod health;
mod index_io;
mod legacy;
mod logfile;
mod objects;
mod objlock;
mod open;
mod pack;
mod promotions;
mod recall;
mod recall_store;
mod refs;
mod scan;
mod schema;
mod shared;
mod spends;
mod trials;
mod variants;
mod workspaces;

pub use clock::SystemClock;
pub use git::GitProcess;
pub use graph::Graph;
pub use health::{CheckStatus, HealthCheck, HealthReport, SCHEMA_VERSION, doctor};
pub use objects::Objects;
pub use open::{Opened, find_repo, init_repo, open_repo};
pub use scan::WorkspaceFs;
pub use shared::{SharedFolder, SharedKind, shared_folder};

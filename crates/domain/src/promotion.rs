// Append-only record of each promote. obsidian-vault/12-Scope-Docs/CD-PRBK-24-promote-so-da-fronteira.md
use crate::{Hash, Result};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DestKind {
    Dir,
    Git,
}

impl DestKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            DestKind::Dir => "dir",
            DestKind::Git => "git",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "dir" => Some(DestKind::Dir),
            "git" => Some(DestKind::Git),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Phase {
    Pending,
    Commit,
    Done,
}

impl Phase {
    pub const fn as_str(self) -> &'static str {
        match self {
            Phase::Pending => "pending",
            Phase::Commit => "commit",
            Phase::Done => "done",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "pending" => Some(Phase::Pending),
            "commit" => Some(Phase::Commit),
            "done" => Some(Phase::Done),
            _ => None,
        }
    }
}

/// One promotion is named by the variant, where it goes and what kind of place that is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PromotionKey {
    pub variant: Hash,
    pub dest: String,
    pub kind: DestKind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PromotionRequest {
    pub key: PromotionKey,
    /// The reason a human gave to promote off the frontier. None means no force.
    pub force_reason: Option<String>,
}

/// A promotion as the table holds it: its latest phase and what was decided at the start.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PromotionView {
    pub key: PromotionKey,
    pub phase: Phase,
    /// The status the variant had when the promote was decided.
    pub status: String,
    pub forced: bool,
    pub reason: Option<String>,
    pub commit: Option<String>,
    pub at: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Begun {
    /// The decision was taken and the pending row appended now.
    Fresh(PromotionView),
    /// An earlier promote stopped before done; the earlier decision stands.
    Resume(PromotionView),
    /// An earlier promote finished.
    Done(PromotionView),
}

pub trait PromotionStore: Send + Sync {
    /// Under the store write lock: read the standing, refuse or append the pending row.
    fn begin_promotion(&self, request: &PromotionRequest, now: i64) -> Result<Begun>;
    fn record_commit(&self, key: &PromotionKey, commit: &str, now: i64) -> Result<()>;
    fn finish_promotion(&self, key: &PromotionKey, now: i64) -> Result<()>;
    fn promotions_of(&self, variant: &Hash) -> Result<Vec<PromotionView>>;
}

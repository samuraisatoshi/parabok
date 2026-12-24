//! Domain model and ports. No IO.

#![forbid(unsafe_code)]

mod campaign;
mod codec;
mod diff;
mod error;
mod error_code;
mod exchange;
mod hash;
mod idem;
mod index;
mod legacy;
mod line_diff;
mod marker;
mod merkle;
mod pareto;
mod plan;
mod ports;
mod premise;
mod promotion;
mod refs;
mod spend;
mod standing;
mod status;
mod tree;
mod trial;
mod variant;

pub use campaign::{Direction, MetricSpec, validate_campaign_name, validate_schema};
pub use diff::{TreeDiff, diff_trees};
pub use error::{Error, Result};
pub use error_code::{
    ALREADY_EXISTS, CAMPAIGN_NOT_FOUND, CATALOG, CONFLICT, ErrorCode, FORCE_DENIED, GIT_FAILURE,
    IDEMPOTENCY_CONFLICT, INTEGRITY_FAILURE, INTERNAL, INVALID_ARGUMENTS, INVALID_INPUT,
    INVALID_REQUEST, INVALID_USAGE, IO_FAILURE, NETWORK_FAILURE, NOT_FOUND, NOT_ON_FRONTIER,
    PROTOCOL_VIOLATION, REMOTE_REFUSED, REPO_NOT_FOUND, STORE_BUSY, STORE_SQL, UNKNOWN_METHOD,
    UNKNOWN_PROMPT, UNKNOWN_RESOURCE, UNKNOWN_TOOL, VARIANT_NOT_FOUND, coded, lookup,
};
pub use exchange::missing_hashes;
pub use hash::Hash;
pub use idem::{IdemKey, MAX_KEY_LEN, metrics_digest};
pub use index::{FileStat, Fingerprint, IndexEntry, decode_index, encode_index, same_stat};
pub use legacy::{MAX_LEGACY_ZEROS, legacy_negative_zeros};
pub use line_diff::unified;
pub use marker::Marker;
pub use merkle::{PlannedFile, rebuild_merkle};
pub use pareto::{ScoreRelation, ScoredVariant, compare_scores, frontier};
pub use plan::{ListedFile, Plan, plan_changes};
pub use ports::{
    BlobCache, CampaignStore, CheckoutWrite, Clock, DirectoryScan, GitPort, IndexIo, MarkerIo,
    ObjectStore, PackReport, RecallStore, RefStore, SpendStore, TrialStore, VariantStore,
    WorkspaceRegistry,
};
pub use premise::Premise;
pub use promotion::{
    Begun, DestKind, Phase, PromotionKey, PromotionRequest, PromotionStore, PromotionView,
};
pub use refs::{MAX_REF_KEY_LEN, MAX_REF_VALUE_LEN, RefTag, StoredRef, StoredRejection, parse_refs};
pub use spend::Spend;
pub use standing::{Contender, Standing, standing, undominated_complete};
pub use status::{ON_FRONTIER, REJECTED, SUPERSEDED, UNMEASURED};
pub use tree::{
    EXEC_MODE, EntryKind, FILE_MODE, TREE_MODE, TreeEntry, TreeFile, canonical_tree, decode_tree,
    lookup_file, tree_hash, valid_relative, walk_files,
};
pub use trial::{KeyedInsert, StoredTrial, Trial, canonical_metric, is_complete, validate_score};
pub use variant::{EdgeKind, StoredVariant, Variant};

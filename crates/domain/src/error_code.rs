//! Published error codes. Each code has one hint and one retry flag.
//! Long rationale lives in obsidian-vault/12-Scope-Docs/CD-PRBK-09-erros-com-codigo.md.

use crate::error::Error;

/// The closed catalog. A code outside this enum cannot be built.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCode {
    UnknownMethod,
    UnknownTool,
    UnknownPrompt,
    UnknownResource,
    InvalidRequest,
    InvalidArguments,
    InvalidUsage,
    NotFound,
    RepoNotFound,
    CampaignNotFound,
    VariantNotFound,
    AlreadyExists,
    InvalidInput,
    Conflict,
    IdempotencyConflict,
    NotOnFrontier,
    ForceDenied,
    IntegrityFailure,
    IoFailure,
    StoreSql,
    StoreBusy,
    GitFailure,
    NetworkFailure,
    ProtocolViolation,
    RemoteRefused,
    Internal,
}

impl ErrorCode {
    pub const ALL: [ErrorCode; 26] = [
        ErrorCode::UnknownMethod,
        ErrorCode::UnknownTool,
        ErrorCode::UnknownPrompt,
        ErrorCode::UnknownResource,
        ErrorCode::InvalidRequest,
        ErrorCode::InvalidArguments,
        ErrorCode::InvalidUsage,
        ErrorCode::NotFound,
        ErrorCode::RepoNotFound,
        ErrorCode::CampaignNotFound,
        ErrorCode::VariantNotFound,
        ErrorCode::AlreadyExists,
        ErrorCode::InvalidInput,
        ErrorCode::Conflict,
        ErrorCode::IdempotencyConflict,
        ErrorCode::NotOnFrontier,
        ErrorCode::ForceDenied,
        ErrorCode::IntegrityFailure,
        ErrorCode::IoFailure,
        ErrorCode::StoreSql,
        ErrorCode::StoreBusy,
        ErrorCode::GitFailure,
        ErrorCode::NetworkFailure,
        ErrorCode::ProtocolViolation,
        ErrorCode::RemoteRefused,
        ErrorCode::Internal,
    ];

    pub const fn id(self) -> &'static str {
        match self {
            ErrorCode::UnknownMethod => "unknown_method",
            ErrorCode::UnknownTool => "unknown_tool",
            ErrorCode::UnknownPrompt => "unknown_prompt",
            ErrorCode::UnknownResource => "unknown_resource",
            ErrorCode::InvalidArguments => "invalid_arguments",
            ErrorCode::InvalidRequest => "invalid_request",
            ErrorCode::InvalidUsage => "invalid_usage",
            ErrorCode::NotFound => "not_found",
            ErrorCode::RepoNotFound => "repo_not_found",
            ErrorCode::CampaignNotFound => "campaign_not_found",
            ErrorCode::VariantNotFound => "variant_not_found",
            ErrorCode::AlreadyExists => "already_exists",
            ErrorCode::InvalidInput => "invalid_input",
            ErrorCode::Conflict => "conflict",
            ErrorCode::IdempotencyConflict => "idempotency_conflict",
            ErrorCode::NotOnFrontier => "not_on_frontier",
            ErrorCode::ForceDenied => "force_denied",
            ErrorCode::IntegrityFailure => "integrity_failure",
            ErrorCode::IoFailure => "io_failure",
            ErrorCode::StoreSql => "store_sql",
            ErrorCode::StoreBusy => "store_busy",
            ErrorCode::GitFailure => "git_failure",
            ErrorCode::NetworkFailure => "network_failure",
            ErrorCode::ProtocolViolation => "protocol_violation",
            ErrorCode::RemoteRefused => "remote_refused",
            ErrorCode::Internal => "internal",
        }
    }

    pub const fn hint(self) -> &'static str {
        match self {
            ErrorCode::UnknownMethod => {
                "Use initialize, ping, tools/list, tools/call, prompts/list, prompts/get, resources/list, resources/templates/list, resources/read, resources/subscribe or resources/unsubscribe."
            }
            ErrorCode::UnknownTool => "Call tools/list for the available tool names.",
            ErrorCode::UnknownPrompt => "Call prompts/list for the available prompt names.",
            ErrorCode::UnknownResource => "Call resources/list for the available resource URIs.",
            ErrorCode::InvalidArguments => {
                "Send arguments as a JSON object with the fields tools/list declares."
            }
            ErrorCode::InvalidRequest => {
                "Send one JSON-RPC 2.0 object per frame with jsonrpc, id and method."
            }
            ErrorCode::InvalidUsage => {
                "The command line does not parse; run parabok --help or parabok <command> --help."
            }
            ErrorCode::NotFound => {
                "The hash or path in the context does not exist; check it, or run parabok status (MCP tool status)."
            }
            ErrorCode::RepoNotFound => {
                "Create the repo with parabok init (MCP tool init), or pass --repo to an existing one."
            }
            ErrorCode::CampaignNotFound => {
                "List campaigns with parabok campaign list (MCP tool campaign_list), or create one."
            }
            ErrorCode::VariantNotFound => {
                "List variants with parabok frontier (MCP tool frontier); a prefix needs 8 to 64 hex chars."
            }
            ErrorCode::AlreadyExists => {
                "The name in the context is taken; use the existing item or pass a new name."
            }
            ErrorCode::InvalidInput => "Fix the argument named in the context and send it again.",
            ErrorCode::Conflict => {
                "The current state refuses this request; read it with parabok status or parabok frontier, then change the request."
            }
            ErrorCode::IdempotencyConflict => {
                "This key already holds other metrics for this hypothesis. Send the original metrics to read them back, or use a new key for a new measurement."
            }
            ErrorCode::NotOnFrontier => {
                "Only a hypothesis on the frontier can be promoted. The context names its status and lists frontier ids; read them with parabok why (MCP tool why), or promote one of those."
            }
            ErrorCode::ForceDenied => {
                "Forcing a promote is a human decision and the policy refuses it here. Do not retry; ask the person who owns the repo."
            }
            ErrorCode::IntegrityFailure => {
                "Stored data does not match its hash or format. Do not retry; keep the repo unchanged and report the context."
            }
            ErrorCode::IoFailure => "A file operation failed; check the path and its permissions.",
            ErrorCode::StoreSql => {
                "The database rejected the operation; do not loop on it. Report the message and the op in the context."
            }
            ErrorCode::StoreBusy => {
                "Another writer holds the store. Wait, then send the same command again."
            }
            ErrorCode::GitFailure => {
                "A git command failed; fix what git status reports, then run the command again."
            }
            ErrorCode::NetworkFailure => {
                "A network operation failed; check the address in the context and that the peer runs parabok serve, then retry."
            }
            ErrorCode::ProtocolViolation => {
                "The peer sent a frame outside the protocol; both sides must run the same release of parabok."
            }
            ErrorCode::RemoteRefused => {
                "The remote side refused the request; its message says why. Fix the request."
            }
            ErrorCode::Internal => {
                "An internal state was lost. Run the command in a new process; report it if it repeats."
            }
        }
    }

    pub const fn retryable(self) -> bool {
        matches!(self, ErrorCode::StoreBusy | ErrorCode::NetworkFailure)
    }

    pub fn lookup(id: &str) -> Option<ErrorCode> {
        ErrorCode::ALL.into_iter().find(|code| code.id() == id)
    }
}

pub const UNKNOWN_METHOD: ErrorCode = ErrorCode::UnknownMethod;
pub const UNKNOWN_TOOL: ErrorCode = ErrorCode::UnknownTool;
pub const UNKNOWN_PROMPT: ErrorCode = ErrorCode::UnknownPrompt;
pub const UNKNOWN_RESOURCE: ErrorCode = ErrorCode::UnknownResource;
pub const INVALID_ARGUMENTS: ErrorCode = ErrorCode::InvalidArguments;
pub const INVALID_REQUEST: ErrorCode = ErrorCode::InvalidRequest;
pub const INVALID_USAGE: ErrorCode = ErrorCode::InvalidUsage;
pub const NOT_FOUND: ErrorCode = ErrorCode::NotFound;
pub const REPO_NOT_FOUND: ErrorCode = ErrorCode::RepoNotFound;
pub const CAMPAIGN_NOT_FOUND: ErrorCode = ErrorCode::CampaignNotFound;
pub const VARIANT_NOT_FOUND: ErrorCode = ErrorCode::VariantNotFound;
pub const ALREADY_EXISTS: ErrorCode = ErrorCode::AlreadyExists;
pub const INVALID_INPUT: ErrorCode = ErrorCode::InvalidInput;
pub const CONFLICT: ErrorCode = ErrorCode::Conflict;
pub const IDEMPOTENCY_CONFLICT: ErrorCode = ErrorCode::IdempotencyConflict;
pub const NOT_ON_FRONTIER: ErrorCode = ErrorCode::NotOnFrontier;
pub const FORCE_DENIED: ErrorCode = ErrorCode::ForceDenied;
pub const INTEGRITY_FAILURE: ErrorCode = ErrorCode::IntegrityFailure;
pub const IO_FAILURE: ErrorCode = ErrorCode::IoFailure;
pub const STORE_SQL: ErrorCode = ErrorCode::StoreSql;
pub const STORE_BUSY: ErrorCode = ErrorCode::StoreBusy;
pub const GIT_FAILURE: ErrorCode = ErrorCode::GitFailure;
pub const NETWORK_FAILURE: ErrorCode = ErrorCode::NetworkFailure;
pub const PROTOCOL_VIOLATION: ErrorCode = ErrorCode::ProtocolViolation;
pub const REMOTE_REFUSED: ErrorCode = ErrorCode::RemoteRefused;
pub const INTERNAL: ErrorCode = ErrorCode::Internal;

/// Every code the program can return.
pub const CATALOG: &[ErrorCode] = &ErrorCode::ALL;

pub fn lookup(id: &str) -> Option<ErrorCode> {
    ErrorCode::lookup(id)
}

/// Build an error that carries a catalog code.
pub fn coded(code: &ErrorCode, message: impl Into<String>) -> Error {
    Error::with_code(*code, message)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_unique_snake_case_and_hinted() {
        let mut seen = std::collections::BTreeSet::new();
        for code in CATALOG {
            assert!(seen.insert(code.id()), "duplicate code {}", code.id());
            assert!(!code.hint().is_empty(), "{} has no hint", code.id());
            assert!(
                code.id()
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c == '_')
            );
            assert_eq!(lookup(code.id()), Some(*code));
        }
    }

    #[test]
    fn only_transient_failures_are_retryable() {
        let retryable: Vec<_> = CATALOG.iter().filter(|c| c.retryable()).collect();
        assert_eq!(
            retryable,
            [&ErrorCode::StoreBusy, &ErrorCode::NetworkFailure]
        );
    }

    #[test]
    fn coded_error_carries_the_catalog_entry() {
        let err = coded(&UNKNOWN_TOOL, "unknown tool");
        assert_eq!(err.code(), ErrorCode::UnknownTool);
        assert_eq!(err.hint(), UNKNOWN_TOOL.hint());
        assert_eq!(lookup("nope"), None);
    }
}

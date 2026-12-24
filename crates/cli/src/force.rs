// Forcing a promote is a human act the policy can refuse. obsidian-vault/12-Scope-Docs/CD-PRBK-24-promote-so-da-fronteira.md
use std::io::IsTerminal;

use parabok_domain::{FORCE_DENIED, INVALID_INPUT, Result, coded};

const POLICY_VAR: &str = "PARABOK_FORCE_PROMOTE";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Policy {
    Deny,
    Tty,
    Allow,
}

impl Policy {
    pub fn from_env() -> Result<Self> {
        Self::parse(std::env::var(POLICY_VAR).ok().as_deref())
    }

    fn parse(value: Option<&str>) -> Result<Self> {
        match value.map(str::trim) {
            None | Some("") | Some("deny") => Ok(Policy::Deny),
            Some("tty") => Ok(Policy::Tty),
            Some("allow") => Ok(Policy::Allow),
            Some(other) => Err(coded(&INVALID_INPUT, "unknown force policy")
                .ctx("env", POLICY_VAR)
                .ctx("value", other)
                .ctx("accepted", "deny, tty, allow")),
        }
    }
}

/// The reason to promote with, or None when no force was asked. Refuses what the policy denies.
pub fn reason_for(
    force: bool,
    reason: Option<&str>,
    policy: Policy,
    tty: bool,
) -> Result<Option<String>> {
    let reason = reason.map(str::trim);
    if !force {
        if reason.is_some() {
            return Err(
                coded(&INVALID_INPUT, "--reason only goes with --force").ctx("flag", "--reason")
            );
        }
        return Ok(None);
    }
    let Some(reason) = reason.filter(|text| !text.is_empty()) else {
        return Err(
            coded(&INVALID_INPUT, "--force needs a non-empty --reason").ctx("flag", "--reason")
        );
    };
    let allowed = match policy {
        Policy::Deny => false,
        Policy::Tty => tty,
        Policy::Allow => true,
    };
    if !allowed {
        return Err(
            coded(&FORCE_DENIED, "the policy does not allow --force here")
                .ctx("env", POLICY_VAR)
                .ctx("policy", format!("{policy:?}").to_lowercase())
                .ctx("terminal", tty),
        );
    }
    Ok(Some(reason.to_string()))
}

pub fn stdin_is_terminal() -> bool {
    std::io::stdin().is_terminal()
}

#[cfg(test)]
mod tests {
    use parabok_domain::ErrorCode;

    use super::*;

    #[test]
    fn the_policy_is_deny_unless_named() {
        assert_eq!(Policy::parse(None).unwrap(), Policy::Deny);
        assert_eq!(Policy::parse(Some("")).unwrap(), Policy::Deny);
        assert_eq!(Policy::parse(Some("tty")).unwrap(), Policy::Tty);
        assert_eq!(Policy::parse(Some(" allow ")).unwrap(), Policy::Allow);
        let err = Policy::parse(Some("yes")).unwrap_err();
        assert_eq!(err.code(), ErrorCode::InvalidInput);
    }

    #[test]
    fn no_force_means_no_reason() {
        assert_eq!(reason_for(false, None, Policy::Deny, false).unwrap(), None);
        let err = reason_for(false, Some("why"), Policy::Allow, true).unwrap_err();
        assert_eq!(err.code(), ErrorCode::InvalidInput);
    }

    #[test]
    fn a_force_needs_a_reason_with_text() {
        for reason in [None, Some(""), Some("   ")] {
            let err = reason_for(true, reason, Policy::Allow, true).unwrap_err();
            assert_eq!(err.code(), ErrorCode::InvalidInput);
        }
    }

    #[test]
    fn deny_never_allows_and_tty_needs_a_terminal() {
        let denied = reason_for(true, Some("r"), Policy::Deny, true).unwrap_err();
        assert_eq!(denied.code(), ErrorCode::ForceDenied);
        let no_tty = reason_for(true, Some("r"), Policy::Tty, false).unwrap_err();
        assert_eq!(no_tty.code(), ErrorCode::ForceDenied);
        assert_eq!(
            reason_for(true, Some(" r "), Policy::Tty, true).unwrap(),
            Some("r".to_string())
        );
        assert_eq!(
            reason_for(true, Some("r"), Policy::Allow, false).unwrap(),
            Some("r".to_string())
        );
    }
}

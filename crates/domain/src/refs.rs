// External correlation tags (`--ref key=value`) stored outside hypothesis identity.
use crate::{Hash, INVALID_INPUT, Result, coded};

pub const MAX_REF_KEY_LEN: usize = 64;
pub const MAX_REF_VALUE_LEN: usize = 256;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct RefTag {
    pub key: String,
    pub value: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoredRef {
    pub campaign: String,
    pub entity_kind: String,
    pub entity_id: String,
    pub key: String,
    pub value: String,
    pub created_at: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoredRejection {
    pub variant: Hash,
    pub reason: String,
    pub created_at: i64,
}

impl RefTag {
    pub fn parse(raw: &str) -> Result<Self> {
        let Some((key, value)) = raw.split_once('=') else {
            return Err(coded(&INVALID_INPUT, "ref must be key=value").ctx("ref", raw));
        };
        let key = key.trim();
        let value = value.trim();
        if key.is_empty()
            || key.len() > MAX_REF_KEY_LEN
            || !key
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
        {
            return Err(coded(
                &INVALID_INPUT,
                "ref key must be 1..64 chars of A-Za-z0-9._-",
            )
            .ctx("ref", raw));
        }
        if value.is_empty()
            || value.len() > MAX_REF_VALUE_LEN
            || value
                .bytes()
                .any(|b| b == 0 || b == b'\n' || b == b'\r' || b == b'\t')
        {
            return Err(coded(
                &INVALID_INPUT,
                "ref value must be 1..256 chars without control characters",
            )
            .ctx("ref", raw));
        }
        Ok(Self {
            key: key.to_string(),
            value: value.to_string(),
        })
    }
}

pub fn parse_refs(raw: &[String]) -> Result<Vec<RefTag>> {
    let mut out = Vec::with_capacity(raw.len());
    for item in raw {
        let tag = RefTag::parse(item)?;
        if !out.contains(&tag) {
            out.push(tag);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_refs_and_rejects_invalid_ones() {
        let parsed = RefTag::parse("card=CD-123").unwrap();
        assert_eq!(parsed.key, "card");
        assert_eq!(parsed.value, "CD-123");
        for bad in ["no_equals", "=v", "k=", "bad key=v", "k=a\tb", "k=a\nb"] {
            assert!(RefTag::parse(bad).is_err(), "{bad}");
        }
    }
}

use parabok_domain::{Hash, INVALID_INPUT, Result};

use crate::App;

/// Shortest id an agent can paste back: obsidian-vault/12-Scope-Docs/CD-PRBK-11-context-com-orcamento.md
const FLOOR: usize = 12;
const STEP: usize = 4;

impl App {
    /// A prefix of at least 12 hex chars that resolves to this variant and to no other.
    pub fn short_id(&self, hash: &Hash) -> Result<String> {
        shortest(hash, |prefix| self.ports.variants.resolve(prefix))
    }
}

fn shortest(hash: &Hash, mut resolve: impl FnMut(&str) -> Result<Hash>) -> Result<String> {
    let full = hash.to_hex();
    let mut len = FLOOR;
    while len < full.len() {
        let prefix = &full[..len];
        match resolve(prefix) {
            Ok(found) if found == *hash => return Ok(prefix.to_string()),
            Ok(_) => {}
            Err(err) if err.code() == INVALID_INPUT => {}
            Err(err) => return Err(err),
        }
        len += STEP;
    }
    Ok(full)
}

#[cfg(test)]
mod tests {
    use parabok_domain::coded;

    use super::*;

    fn hash(seed: u8) -> Hash {
        Hash::parse(&format!("{seed:02x}").repeat(32)).unwrap()
    }

    #[test]
    fn a_unique_prefix_stops_at_twelve() {
        let id = hash(0xab);
        assert_eq!(shortest(&id, |_| Ok(id)).unwrap().len(), 12);
    }

    #[test]
    fn an_ambiguous_prefix_grows_until_it_resolves_to_this_variant() {
        let id = hash(0xcd);
        let ambiguous = |prefix: &str| {
            if prefix.len() < 20 {
                Err(coded(&INVALID_INPUT, "variant prefix is ambiguous"))
            } else {
                Ok(id)
            }
        };
        assert_eq!(shortest(&id, ambiguous).unwrap().len(), 20);
    }

    #[test]
    fn a_prefix_that_resolves_to_another_variant_grows_too() {
        let (id, other) = (hash(1), hash(2));
        let found = |prefix: &str| if prefix.len() < 16 { Ok(other) } else { Ok(id) };
        assert_eq!(shortest(&id, found).unwrap().len(), 16);
    }

    #[test]
    fn a_store_failure_is_not_hidden() {
        let id = hash(3);
        let failing = |_: &str| Err(coded(&parabok_domain::IO_FAILURE, "disk"));
        assert!(shortest(&id, failing).is_err());
    }
}

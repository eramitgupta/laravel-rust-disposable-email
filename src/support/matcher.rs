use indexmap::IndexMap;

/// Finds the entry a domain matches.
#[derive(Clone, Copy, Debug, Default)]
pub struct Matcher;

impl Matcher {
    /// The domain itself when the map has it, or else, with `block_subdomains`, the first parent
    /// domain with at least two labels that the map has.
    #[must_use]
    pub fn find<V>(domain: &str, domain_map: &IndexMap<String, V>, block_subdomains: bool) -> Option<String> {
        if domain_map.contains_key(domain) {
            return Some(domain.to_owned());
        }

        if !block_subdomains {
            return None;
        }

        let mut parts: Vec<&str> = domain.split('.').collect();

        while parts.len() > 2 {
            parts.remove(0);
            let parent = parts.join(".");

            if domain_map.contains_key(&parent) {
                return Some(parent);
            }
        }

        None
    }
}

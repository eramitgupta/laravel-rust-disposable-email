use indexmap::IndexMap;

use super::{Cache, Source, SourceMap};
use crate::config::Config;

/// The characters trimmed from both ends of an email, a domain or a list line.
pub(crate) const TRIM_CHARS: [char; 6] = [' ', '\t', '\n', '\r', '\0', '\x0B'];

/// Extracts and validates domains and reads the domain lists.
#[derive(Clone, Copy, Debug, Default)]
pub struct Domain;

impl Domain {
    /// A reader of the configured domain lists.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    /// The lowercased domain of an email address, or the value itself when it has no `@`.
    #[must_use]
    pub fn extract(email_or_domain: &str) -> String {
        let value = email_or_domain.trim_matches(TRIM_CHARS).to_ascii_lowercase();

        if value.is_empty() {
            return String::new();
        }

        let value = value.split_once('@').map_or(value.as_str(), |(_, domain)| domain);

        value.trim_matches(TRIM_CHARS).to_owned()
    }

    /// The extracted domain when it's valid, or an empty string.
    #[must_use]
    pub fn normalize(email_or_domain: &str) -> String {
        let domain = Self::extract(email_or_domain);

        if Self::is_valid(&domain) { domain } else { String::new() }
    }

    /// Whether `domain` matches
    /// `/\A(?=.{1,253}\z)(?:[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?\.)+[a-z]{2,63}\z/`.
    #[must_use]
    pub fn is_valid(domain: &str) -> bool {
        if domain.is_empty() || domain.len() > 253 {
            return false;
        }

        let Some((labels, tld)) = domain.rsplit_once('.') else {
            return false;
        };

        (2..=63).contains(&tld.len())
            && tld.bytes().all(|byte| byte.is_ascii_lowercase())
            && labels.split('.').all(Self::is_valid_label)
    }

    /// Every blocked domain and its source, cached when `cache_enabled` is on.
    ///
    /// # Errors
    ///
    /// Fails when the cache store can't be read or written.
    pub async fn sources(&self) -> laravel::Result<IndexMap<String, Source>> {
        if Config::current().cache_enabled {
            return Cache::remember(Cache::SOURCES, || async { Ok(SourceMap::new().all().await) }).await;
        }

        Ok(SourceMap::new().all().await)
    }

    /// Every blocked domain, cached when `cache_enabled` is on.
    ///
    /// # Errors
    ///
    /// Fails when the cache store can't be read or written.
    pub async fn domains(&self) -> laravel::Result<Vec<String>> {
        if Config::current().cache_enabled {
            return Cache::remember(Cache::PROVIDERS, || async {
                Ok(SourceMap::new().all().await.into_keys().collect())
            })
            .await;
        }

        Ok(SourceMap::new().all().await.into_keys().collect())
    }

    /// The configured whitelist.
    #[must_use]
    pub fn whitelist(&self) -> IndexMap<String, Source> {
        SourceMap::new().whitelist()
    }

    /// The domains of the local list files.
    pub async fn custom(&self) -> IndexMap<String, Source> {
        SourceMap::new().custom().await
    }

    fn is_valid_label(label: &str) -> bool {
        let alphanumeric = |byte: &u8| byte.is_ascii_lowercase() || byte.is_ascii_digit();
        let bytes = label.as_bytes();

        (1..=63).contains(&bytes.len())
            && bytes.first().is_some_and(alphanumeric)
            && bytes.last().is_some_and(alphanumeric)
            && bytes.iter().all(|byte| alphanumeric(byte) || *byte == b'-')
    }
}

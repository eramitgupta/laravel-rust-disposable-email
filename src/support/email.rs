use serde::Serialize;
use serde::de::DeserializeOwned;

use super::{Cache, email_domains};

/// The package's built-in domain list.
#[derive(Clone, Copy, Debug, Default)]
pub struct Email;

impl Email {
    /// Cache a value with the package's cache settings.
    ///
    /// # Errors
    ///
    /// Fails when the cache store can't be read or written, or with the callback's error.
    pub async fn cache<T, F, Fut>(cache_key: &str, callback: F) -> laravel::Result<T>
    where
        T: Serialize + DeserializeOwned + Send + 'static,
        F: FnOnce() -> Fut + Send + 'static,
        Fut: Future<Output = laravel::Result<T>> + Send + 'static,
    {
        Cache::remember(cache_key, callback).await
    }

    /// Forget the cached domain lists.
    ///
    /// # Errors
    ///
    /// Fails when the cache store can't be written.
    pub async fn clear_cache() -> laravel::Result<()> {
        Cache::clear().await
    }

    /// The built-in domains, in their original order, duplicates included.
    #[must_use]
    pub const fn domains() -> &'static [&'static str] {
        email_domains::DOMAINS
    }
}

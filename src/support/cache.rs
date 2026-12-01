use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::config::Config;

/// The package's cache keys and helpers.
#[derive(Clone, Copy, Debug, Default)]
pub struct Cache;

impl Cache {
    /// The cache key of every blocked domain.
    pub const PROVIDERS: &'static str = "erag-unauthorized-email-providers";

    /// The cache key of every blocked domain and its source.
    pub const SOURCES: &'static str = "erag-unauthorized-email-provider-sources";

    /// The cached value, or else the callback's, which is then kept for `cache_ttl` with
    /// `laravel::cache::remember`.
    ///
    /// # Errors
    ///
    /// Fails when the cache store can't be read or written, or with the callback's error.
    pub async fn remember<T, F, Fut>(key: &str, callback: F) -> laravel::Result<T>
    where
        T: Serialize + DeserializeOwned + Send + 'static,
        F: FnOnce() -> Fut + Send + 'static,
        Fut: Future<Output = laravel::Result<T>> + Send + 'static,
    {
        laravel::cache::remember(key, Config::current().cache_ttl, callback).await
    }

    /// Forget both cached lists.
    ///
    /// # Errors
    ///
    /// Fails when the cache store can't be written.
    pub async fn clear() -> laravel::Result<()> {
        laravel::cache::forget(Self::PROVIDERS).await?;
        laravel::cache::forget(Self::SOURCES).await?;

        Ok(())
    }
}

use super::{DisposableEmailResult, Domain, Matcher, Source};
use crate::config::Config;

/// Checks emails and domains against the domain lists.
#[derive(Clone, Copy, Debug, Default)]
pub struct Checker {
    domains: Domain,
}

impl Checker {
    /// A checker of the configured domain lists.
    #[must_use]
    pub const fn new() -> Self {
        Self { domains: Domain::new() }
    }

    /// Check an email address or domain: the whitelist first, then the blocked domains.
    ///
    /// # Errors
    ///
    /// Fails when caching is on and the cache store can't be read or written.
    pub async fn check(&self, email_or_domain: &str) -> laravel::Result<DisposableEmailResult> {
        let domain = Domain::extract(email_or_domain);

        if domain.is_empty() {
            return Ok(DisposableEmailResult::new(false, String::new(), None, None));
        }

        let block_subdomains = Config::current().block_subdomains;

        if let Some(whitelist) = Matcher::find(&domain, &self.domains.whitelist(), block_subdomains) {
            return Ok(DisposableEmailResult::new(
                false,
                domain,
                Some(whitelist),
                Some(Source::Whitelist),
            ));
        }

        let sources = self.domains.sources().await?;
        let Some(matched) = Matcher::find(&domain, &sources, block_subdomains) else {
            return Ok(DisposableEmailResult::new(false, domain, None, None));
        };
        let source = sources.get(&matched).copied().unwrap_or(Source::BuiltIn);

        Ok(DisposableEmailResult::new(true, domain, Some(matched), Some(source)))
    }

    /// Whether an email address is disposable.
    ///
    /// # Errors
    ///
    /// Fails when caching is on and the cache store can't be read or written.
    pub async fn email(&self, email: &str) -> laravel::Result<bool> {
        Ok(self.check(email).await?.disposable())
    }

    /// Whether a domain, or an email address's domain, is disposable.
    ///
    /// # Errors
    ///
    /// Fails when caching is on and the cache store can't be read or written.
    pub async fn domain(&self, email_or_domain: &str) -> laravel::Result<bool> {
        Ok(self.check(email_or_domain).await?.disposable())
    }
}

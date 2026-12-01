use crate::rules::DisposableEmailRule;
use crate::support::DisposableEmailResult;

/// Runtime checks.
///
/// ```no_run
/// use erag_disposable::Disposable;
///
/// # async fn example() -> laravel::Result<()> {
/// if Disposable::email("someone@mailinator.com").await? {
///     // Reject the address...
/// }
///
/// let result = Disposable::check("someone@inbox.mailinator.com").await?;
/// assert_eq!(result.matched_domain(), Some("mailinator.com"));
/// # Ok(()) }
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct Disposable;

impl Disposable {
    /// Whether an email address is disposable.
    ///
    /// # Errors
    ///
    /// Fails when caching is on and the cache store can't be read or written.
    pub async fn email(email: &str) -> laravel::Result<bool> {
        DisposableEmailRule::email(email).await
    }

    /// Whether a domain, or an email address's domain, is disposable.
    ///
    /// # Errors
    ///
    /// Fails when caching is on and the cache store can't be read or written.
    pub async fn domain(email_or_domain: &str) -> laravel::Result<bool> {
        DisposableEmailRule::domain(email_or_domain).await
    }

    /// Check an email address or domain and return the details of the match.
    ///
    /// # Errors
    ///
    /// Fails when caching is on and the cache store can't be read or written.
    pub async fn check(email_or_domain: &str) -> laravel::Result<DisposableEmailResult> {
        DisposableEmailRule::check(email_or_domain).await
    }

    /// The validation rule.
    #[must_use]
    pub fn rule() -> DisposableEmailRule {
        DisposableEmailRule::rule()
    }

    /// The validation rule. Same as [`rule`](Self::rule).
    #[must_use]
    pub fn make() -> DisposableEmailRule {
        DisposableEmailRule::make()
    }
}

use indexmap::IndexMap;
use laravel::validation::{Field, InputValue, RuleError, ValidationRule};

use crate::config::Config;
use crate::support::{Checker, DisposableEmailResult, Domain, Email, Matcher, Source, TRIM_CHARS};

const MISSING_AT: &str = "The :attribute must contain an \"@\" symbol.";
const UNAUTHORIZED: &str = "The :attribute belongs to an unauthorized email provider.";

/// The validation rule, for `#[validate(disposable_email())]`.
///
/// ```
/// use erag_disposable::disposable_email;
/// use laravel::validation::Validate;
///
/// #[derive(serde::Deserialize, Validate)]
/// struct Register {
///     #[validate(required, email, disposable_email())]
///     email: String,
/// }
/// ```
///
/// The parentheses are needed: the derive reads a bare `disposable_email` as a built-in rule.
///
/// ```compile_fail
/// use erag_disposable::disposable_email;
///
/// #[derive(serde::Deserialize, laravel::validation::Validate)]
/// struct Register {
///     #[validate(required, disposable_email)]
///     email: String,
/// }
/// ```
#[must_use]
pub fn disposable_email() -> DisposableEmailRule {
    DisposableEmailRule::new()
}

/// Rejects disposable email addresses.
#[derive(Clone, Debug, Default)]
pub struct DisposableEmailRule {
    unauthorized_email: Vec<String>,
}

impl DisposableEmailRule {
    /// The rule with the configured domain lists, like `new DisposableEmailRule()`.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// A rule that blocks only these domains, like `new DisposableEmailRule([...])`. The
    /// whitelist still applies. An empty list means the configured domain lists.
    #[must_use]
    pub fn only<I>(unauthorized_email: I) -> Self
    where
        I: IntoIterator,
        I::Item: Into<String>,
    {
        Self {
            unauthorized_email: unauthorized_email.into_iter().map(Into::into).collect(),
        }
    }

    /// Whether an email address is disposable.
    ///
    /// # Errors
    ///
    /// Fails when caching is on and the cache store can't be read or written.
    pub async fn email(email: &str) -> laravel::Result<bool> {
        Checker::new().email(email).await
    }

    /// Whether a domain, or an email address's domain, is disposable.
    ///
    /// # Errors
    ///
    /// Fails when caching is on and the cache store can't be read or written.
    pub async fn domain(email_or_domain: &str) -> laravel::Result<bool> {
        Checker::new().domain(email_or_domain).await
    }

    /// Check an email address or domain and return the details of the match.
    ///
    /// # Errors
    ///
    /// Fails when caching is on and the cache store can't be read or written.
    pub async fn check(email_or_domain: &str) -> laravel::Result<DisposableEmailResult> {
        Checker::new().check(email_or_domain).await
    }

    /// The rule with the configured domain lists.
    #[must_use]
    pub fn rule() -> Self {
        Self::new()
    }

    /// The rule with the configured domain lists. Same as [`rule`](Self::rule).
    #[must_use]
    pub fn make() -> Self {
        Self::rule()
    }

    /// Every blocked domain: the built-in list and the local files.
    ///
    /// # Errors
    ///
    /// Fails when caching is on and the cache store can't be read or written.
    pub async fn get_default_unauthorized_providers() -> laravel::Result<Vec<String>> {
        Domain::new().domains().await
    }

    /// The built-in domains.
    #[must_use]
    pub const fn get_built_in_providers() -> &'static [&'static str] {
        Email::domains()
    }

    fn uses_default_providers(&self) -> bool {
        self.unauthorized_email.is_empty()
    }
}

impl ValidationRule for DisposableEmailRule {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let email = value_string(field.value).trim_matches(TRIM_CHARS).to_ascii_lowercase();

        if !email.contains('@') {
            return Err(field.reject(MISSING_AT));
        }

        if self.uses_default_providers() {
            if Checker::new().email(&email).await? {
                return Err(field.reject(UNAUTHORIZED));
            }

            return Ok(());
        }

        let domain = Domain::extract(&email);
        let block_subdomains = Config::current().block_subdomains;

        if Matcher::find(&domain, &Domain::new().whitelist(), block_subdomains).is_some() {
            return Ok(());
        }

        let unauthorized: IndexMap<String, Source> = self
            .unauthorized_email
            .iter()
            .map(|domain| (domain.clone(), Source::Custom))
            .collect();

        if Matcher::find(&domain, &unauthorized, block_subdomains).is_some() {
            return Err(field.reject(UNAUTHORIZED));
        }

        Ok(())
    }
}

/// The value as a string: text as it is, a number written out, `true` as `1`, anything else empty.
fn value_string(value: Option<&InputValue>) -> String {
    match value {
        Some(InputValue::String(value)) => value.clone(),
        Some(InputValue::Number(number)) => number.to_string(),
        Some(InputValue::Bool(true)) => "1".to_owned(),
        _ => String::new(),
    }
}

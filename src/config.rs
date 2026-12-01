use std::path::PathBuf;
use std::time::Duration;

use laravel::config::Section;

/// The list the sync command downloads by default.
pub const DEFAULT_REMOTE_URL: &str =
    "https://raw.githubusercontent.com/eramitgupta/disposable-email/main/disposable_email.txt";

/// The package configuration, read from the `DISPOSABLE_EMAIL_*` variables.
#[derive(Clone, Debug, PartialEq, Eq, Section)]
pub struct Config {
    /// Directory of the local domain list files, relative to the application's base path.
    /// Every `.txt` file in it is read, and the sync command writes there.
    #[env("DISPOSABLE_EMAIL_BLACKLIST_FILE", default = "storage/app/blacklist_file")]
    pub blacklist_file: String,
    /// Remote lists the sync command downloads, comma-separated in the environment.
    #[env("DISPOSABLE_EMAIL_REMOTE_URL", separator = ",", default = vec![DEFAULT_REMOTE_URL.to_owned()])]
    pub remote_url: Vec<String>,
    /// Timeout, in seconds, of the sync command's requests. A value that isn't positive means 30.
    #[env("DISPOSABLE_EMAIL_SYNC_TIMEOUT", default = 30)]
    pub sync_timeout: i64,
    /// Domains that always pass, comma-separated in the environment.
    #[env("DISPOSABLE_EMAIL_WHITELIST", separator = ",")]
    pub whitelist: Vec<String>,
    /// Whether a blocked domain also blocks its subdomains.
    #[env("DISPOSABLE_EMAIL_BLOCK_SUBDOMAINS", default = true)]
    pub block_subdomains: bool,
    /// Whether the domain list is cached in the application's cache store.
    #[env("DISPOSABLE_EMAIL_CACHE_ENABLED", default = false)]
    pub cache_enabled: bool,
    /// How long the cached domain list is kept. The variable is a whole number of seconds.
    #[env("DISPOSABLE_EMAIL_CACHE_TTL", seconds, default = 60)]
    pub cache_ttl: Duration,
}

impl Config {
    /// The application's configuration, or the defaults when the provider isn't registered.
    pub(crate) fn current() -> Self {
        laravel::config().get::<Self>().cloned().unwrap_or_default()
    }

    /// `blacklist_file` resolved against the application's base path.
    pub(crate) fn blacklist_path(&self) -> PathBuf {
        laravel::config().app.base_path.join(&self.blacklist_file)
    }
}

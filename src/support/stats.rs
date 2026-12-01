use laravel::time::Timestamp;

use super::source_map::{list_disk, list_files};
use super::{Domain, Email};
use crate::config::Config;

/// The rows of the `disposable:stats` table.
#[derive(Clone, Copy, Debug, Default)]
pub struct Stats {
    domains: Domain,
}

impl Stats {
    /// Stats of the configured domain lists.
    #[must_use]
    pub const fn new() -> Self {
        Self { domains: Domain::new() }
    }

    /// Each metric and its value.
    ///
    /// # Errors
    ///
    /// Fails when caching is on and the cache store can't be read or written.
    pub async fn rows(&self) -> laravel::Result<Vec<[String; 2]>> {
        let config = Config::current();
        let yes_no = |enabled: bool| if enabled { "yes" } else { "no" }.to_owned();

        Ok(vec![
            ["Built-in domains".to_owned(), number_format(Email::domains().len())],
            [
                "Custom blacklist domains".to_owned(),
                number_format(self.domains.custom().await.len()),
            ],
            [
                "Total domains".to_owned(),
                number_format(self.domains.domains().await?.len()),
            ],
            [
                "Whitelist domains".to_owned(),
                number_format(self.domains.whitelist().len()),
            ],
            ["Remote sources".to_owned(), number_format(config.remote_url.len())],
            ["Cache enabled".to_owned(), yes_no(config.cache_enabled)],
            ["Cache TTL".to_owned(), config.cache_ttl.as_secs().to_string()],
            ["Block subdomains".to_owned(), yes_no(config.block_subdomains)],
            ["Last synced".to_owned(), Self::latest_sync().await],
        ])
    }

    async fn latest_sync() -> String {
        let Some(disk) = list_disk().await else {
            return "never".to_owned();
        };
        let mut latest = None;

        for file in list_files(&disk).await {
            if let Ok(Some(modified_at)) = disk.last_modified(&file).await
                && latest.is_none_or(|latest| modified_at > latest)
            {
                latest = Some(modified_at);
            }
        }

        latest
            .and_then(|modified_at| Timestamp::try_from(modified_at).ok())
            .map_or_else(
                || "never".to_owned(),
                |modified_at| modified_at.strftime("%Y-%m-%d %H:%M:%S").to_string(),
            )
    }
}

/// Format a count with thousands separators, such as `3,759`.
pub(crate) fn number_format(count: usize) -> String {
    let digits = count.to_string();
    let mut formatted = String::with_capacity(digits.len() + digits.len() / 3);

    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            formatted.push(',');
        }
        formatted.push(digit);
    }

    formatted
}

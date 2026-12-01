use std::time::Duration;

use erag_disposable::{Config, DEFAULT_REMOTE_URL};
use laravel::config::Env;

pub fn disposable_email(env: &Env) -> Config {
    Config {
        // Local Domain Blacklist File: the folder of `.txt` domain lists. You can update it
        // manually or with the `erag:sync-disposable-email-list` command.
        blacklist_file: env
            .get("DISPOSABLE_EMAIL_BLACKLIST_FILE")
            .unwrap_or_else(|| "storage/app/blacklist_file".to_owned()),

        // Remote Source URL: the domain lists the sync command downloads.
        remote_url: env
            .get::<String>("DISPOSABLE_EMAIL_REMOTE_URL")
            .map_or_else(|| vec![DEFAULT_REMOTE_URL.to_owned()], |urls| list(&urls)),

        // Sync Request Timeout: how long, in seconds, the sync command waits for each request.
        sync_timeout: env.get("DISPOSABLE_EMAIL_SYNC_TIMEOUT").unwrap_or(30),

        // Allowed Domains: domains that always pass, even when a domain list has them.
        whitelist: env
            .get::<String>("DISPOSABLE_EMAIL_WHITELIST")
            .map_or_else(Vec::new, |domains| list(&domains)),

        // Block Subdomains: a blocked parent domain also blocks its subdomains, so
        // "mail.tempmail.com" is blocked when "tempmail.com" is listed.
        block_subdomains: env.get("DISPOSABLE_EMAIL_BLOCK_SUBDOMAINS").unwrap_or(true),

        // Enable or Disable Caching of the domain list.
        cache_enabled: env.get("DISPOSABLE_EMAIL_CACHE_ENABLED").unwrap_or(false),

        // Cache Time To Live: how long the domain list stays cached. The variable is in seconds.
        cache_ttl: env
            .get("DISPOSABLE_EMAIL_CACHE_TTL")
            .map_or(Duration::from_secs(60), Duration::from_secs),
    }
}

fn list(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(str::to_owned)
        .collect()
}

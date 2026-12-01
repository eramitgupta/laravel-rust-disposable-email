use std::collections::HashSet;
use std::fs::{self, File, OpenOptions};
use std::path::Path;

use laravel::console::{Console, command};
use laravel::http::client;
use laravel::storage::{Disk, NotFound};
use laravel::time::{Span, ToSpan};

use crate::config::Config;
use crate::support::{Cache, ResponseParser, TRIM_CHARS, UrlList, list_disk, number_format, parent_disk};

/// Fetch and update the disposable email domains list
#[command("erag:sync-disposable-email-list")]
pub async fn sync_disposable_email_list(console: &mut Console) -> laravel::Result<u8> {
    let config = Config::current();
    let remote_urls = UrlList::from(&config.remote_url);

    if config.blacklist_file.trim().is_empty() {
        console.error("Invalid disposable-email.blacklist_file config value.");

        return Ok(1);
    }

    if remote_urls.is_empty() {
        console.error("No valid remote URLs configured in disposable-email.remote_url.");

        return Ok(1);
    }

    let directory = config.blacklist_path();

    if !ensure_directory_exists(console, &config.blacklist_file, &directory).await {
        return Ok(1);
    }

    let Some(disk) = list_disk().await else {
        console.error("Invalid disposable-email.blacklist_file config value.");

        return Ok(1);
    };
    let timeout = sync_timeout(&config);
    let mut synced = 0;
    let mut failed = 0;

    for url in &remote_urls {
        if sync_url(console, &disk, url, &directory, timeout).await {
            synced += 1;
        } else {
            failed += 1;
        }
    }

    // Cleared after writing so a lookup during the sync cannot re-cache the old list...
    Cache::clear().await?;

    console.new_line();
    console.info(format!("Sync complete. Synced: {synced}. Failed: {failed}."));

    Ok(u8::from(synced == 0))
}

async fn ensure_directory_exists(console: &mut Console, blacklist_file: &str, directory: &Path) -> bool {
    let (disk, name) = match parent_disk(blacklist_file) {
        Ok(parent) => parent,
        Err(error) => {
            console.error(format!(
                "Unable to create blacklist directory [{}]: {error}",
                directory.display()
            ));

            return false;
        }
    };

    if disk.directory_exists(&name).await.unwrap_or(false) {
        return true;
    }

    match disk.make_directory(&name).await {
        Ok(()) => {
            console.info(format!("Directory created at: {}", directory.display()));

            true
        }
        Err(error) => {
            console.error(format!(
                "Unable to create blacklist directory [{}]: {error}",
                directory.display()
            ));

            false
        }
    }
}

async fn sync_url(console: &mut Console, disk: &Disk, url: &str, directory: &Path, timeout: i64) -> bool {
    console.line(format!("Fetching: {url}"));

    let Some(remote_domains) = download(console, url, timeout).await else {
        return false;
    };

    let file_name = filename(url);
    let file_path = directory.join(&file_name);

    let added_count = match merge(disk, &file_name, &file_path, &remote_domains).await {
        Ok(added_count) => added_count,
        Err(message) => {
            console.error(format!("Unable to write [{}]: {message}", file_path.display()));

            return false;
        }
    };

    if added_count == 0 {
        console.info(format!(
            "No new domains found in [{url}]. {} is already up to date.",
            file_path.display()
        ));

        return true;
    }

    console.info(format!(
        "Added {} new domains to {}",
        number_format(added_count),
        file_path.display()
    ));

    true
}

fn sync_timeout(config: &Config) -> i64 {
    if config.sync_timeout > 0 {
        config.sync_timeout
    } else {
        30
    }
}

fn filename(url: &str) -> String {
    let path = url_path(url).trim_end_matches('/');
    let base = path.rsplit('/').next().unwrap_or_default();
    let stem = base.rsplit_once('.').map_or(base, |(stem, _)| stem);

    let mut name = String::with_capacity(stem.len());
    let mut in_run = false;

    for character in stem.chars() {
        if character.is_ascii_alphanumeric() || character == '_' || character == '-' {
            name.push(character.to_ascii_lowercase());
            in_run = false;
        } else if !in_run {
            name.push('-');
            in_run = true;
        }
    }

    let name = name.trim_matches(['-', '_']);

    format!("{}.txt", if name.is_empty() { "disposable-domains" } else { name })
}

/// The path part of a URL, without decoding.
fn url_path(url: &str) -> &str {
    let rest = url.split_once("://").map_or(url, |(_, rest)| rest);
    let rest = rest.split(['?', '#']).next().unwrap_or_default();

    rest.find('/').map_or("", |start| &rest[start..])
}

/// Download and validate a remote list before any local file is touched.
async fn download(console: &mut Console, url: &str, timeout: i64) -> Option<Vec<String>> {
    let response = match Span::new().try_seconds(timeout) {
        Ok(timeout) => client::get(url).timeout(timeout).retry(2, 500.milliseconds()).await,
        Err(error) => {
            console.error(format!("Request failed for [{url}]: {error}"));

            return None;
        }
    };

    let response = match response {
        Ok(response) => response,
        Err(error) => {
            console.error(format!("Request failed for [{url}]: {error}"));

            return None;
        }
    };

    if !response.successful() {
        console.error(format!(
            "Failed to fetch [{url}]. HTTP status: {}.",
            response.status().as_u16()
        ));

        return None;
    }

    let body = response.text();

    if is_markup(&body) {
        console.error(format!(
            "Received an HTML/XML page instead of a domain list from [{url}]."
        ));

        return None;
    }

    let domains = ResponseParser::parse(&body);

    if domains.is_empty() {
        console.warn(format!("No valid domains found in [{url}]. Skipping write."));

        return None;
    }

    Some(domains)
}

fn is_markup(body: &str) -> bool {
    body.trim_start_matches(|character| character == '\u{FEFF}' || TRIM_CHARS.contains(&character))
        .starts_with('<')
}

/// Add the remote domains missing from the local list, holding an exclusive lock so
/// overlapping syncs cannot drop entries.
async fn merge(disk: &Disk, file_name: &str, file_path: &Path, remote_domains: &[String]) -> Result<usize, String> {
    let _lock = lock(file_path).await?;

    let local_list = read_local_list(disk, file_name).await?;
    let new_domains = new_domains(&local_list, remote_domains);

    if !new_domains.is_empty() {
        replace(disk, file_name, file_path, append_domains(local_list, &new_domains)).await?;
    }

    Ok(new_domains.len())
}

/// Lock a sidecar file rather than the list itself, because the list is swapped out by rename
/// and a lock on the old file would not carry over.
async fn lock(file_path: &Path) -> Result<File, String> {
    let lock_path = file_path.with_added_extension("lock");
    let handle = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&lock_path)
        .map_err(|_| format!("Unable to open lock file [{}].", lock_path.display()))?;

    for attempt in 1..=50 {
        if handle.try_lock().is_ok() {
            return Ok(handle);
        }

        if attempt < 50 {
            laravel::task::sleep(100.milliseconds()).await;
        }
    }

    Err("Another sync is currently updating this list.".to_owned())
}

/// An existing list that cannot be read aborts the sync, so it is never mistaken for an empty
/// list and replaced.
async fn read_local_list(disk: &Disk, file_name: &str) -> Result<Vec<u8>, String> {
    if disk.directory_exists(file_name).await.unwrap_or(false) {
        return Err("The existing list is not a readable file.".to_owned());
    }

    match disk.get(file_name).await {
        Ok(content) => Ok(content.to_vec()),
        Err(error) if error.is::<NotFound>() => Ok(Vec::new()),
        Err(_) => Err("The existing list is not a readable file.".to_owned()),
    }
}

fn new_domains<'a>(local_list: &[u8], remote_domains: &'a [String]) -> Vec<&'a String> {
    let local_domains: HashSet<String> = ResponseParser::parse(&String::from_utf8_lossy(local_list))
        .into_iter()
        .collect();

    remote_domains
        .iter()
        .filter(|domain| !local_domains.contains(*domain))
        .collect()
}

/// Keep the existing list byte for byte and add the new domains at the end.
fn append_domains(mut local_list: Vec<u8>, domains: &[&String]) -> Vec<u8> {
    if !local_list.is_empty() && !local_list.ends_with(b"\n") && !local_list.ends_with(b"\r") {
        local_list.push(b'\n');
    }

    let new_lines: Vec<&str> = domains.iter().map(|domain| domain.as_str()).collect();
    local_list.extend_from_slice(new_lines.join("\n").as_bytes());
    local_list.push(b'\n');

    local_list
}

/// Write the complete list through the disk, which replaces the file only once every byte is
/// written, then restore the previous file's permissions.
async fn replace(disk: &Disk, file_name: &str, file_path: &Path, contents: Vec<u8>) -> Result<(), String> {
    let permissions = fs::metadata(file_path).ok().map(|metadata| metadata.permissions());

    disk.put(file_name, contents).await.map_err(|error| error.to_string())?;

    if let Some(permissions) = permissions {
        fs::set_permissions(file_path, permissions)
            .map_err(|_| "Unable to copy the existing file permissions.".to_owned())?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_safe_filenames_for_remote_urls() {
        assert_eq!(
            filename("https://example.com/lists/Disposable Emails.json"),
            "disposable-emails.txt"
        );
        assert_eq!(filename("https://example.com/"), "disposable-domains.txt");
    }

    #[test]
    fn keeps_the_path_undecoded_like_parse_url() {
        assert_eq!(filename("https://example.com/a%20b.txt"), "a-20b.txt");
        assert_eq!(filename("https://example.com/lists/?page=2"), "lists.txt");
    }

    #[test]
    fn falls_back_to_the_default_sync_request_timeout_for_invalid_values() {
        for timeout in [0, -1] {
            let config = Config {
                sync_timeout: timeout,
                ..Config::default()
            };
            assert_eq!(sync_timeout(&config), 30);
        }
        let config = Config {
            sync_timeout: 15,
            ..Config::default()
        };
        assert_eq!(sync_timeout(&config), 15);
    }

    #[test]
    fn appends_on_a_new_line() {
        let domain = "beta.test".to_owned();
        assert_eq!(
            append_domains(b"alpha.test".to_vec(), &[&domain]),
            b"alpha.test\nbeta.test\n"
        );
    }
}

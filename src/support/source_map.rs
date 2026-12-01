use futures_util::TryStreamExt;
use indexmap::IndexMap;
use laravel::config::filesystems::LocalDisk;
use std::path::Path;

use laravel::storage::{self, Disk};

use super::{Domain, Email, ResponseParser, Source};
use crate::config::Config;

/// Builds the domain lists from the built-in list, the local files and the whitelist.
#[derive(Clone, Copy, Debug, Default)]
pub struct SourceMap;

impl SourceMap {
    /// A builder of the configured domain lists.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    /// The built-in domains, then the local files' domains, which replace a built-in source.
    pub async fn all(&self) -> IndexMap<String, Source> {
        let mut all: IndexMap<String, Source> = Email::domains()
            .iter()
            .map(|domain| ((*domain).to_owned(), Source::BuiltIn))
            .collect();
        all.extend(self.custom().await);

        all
    }

    /// The valid domains in every `.txt` file of the `blacklist_file` directory.
    pub async fn custom(&self) -> IndexMap<String, Source> {
        let mut domains = IndexMap::new();
        let Some(disk) = list_disk().await else {
            return domains;
        };

        for file in list_files(&disk).await {
            let Ok(content) = disk.get(&file).await else {
                continue;
            };

            for line in ResponseParser::lines(&String::from_utf8_lossy(&content)) {
                let domain = Domain::normalize(line);

                if !domain.is_empty() {
                    domains.insert(domain, Source::Custom);
                }
            }
        }

        domains
    }

    /// The valid domains of the configured whitelist.
    #[must_use]
    pub fn whitelist(&self) -> IndexMap<String, Source> {
        Config::current()
            .whitelist
            .iter()
            .map(|value| Domain::normalize(value))
            .filter(|domain| !domain.is_empty())
            .map(|domain| (domain, Source::Whitelist))
            .collect()
    }
}

/// The disk of the `blacklist_file` directory, or `None` when the setting is blank or the
/// directory doesn't exist. Building a disk creates its directory, so existence is checked first.
pub(crate) async fn list_disk() -> Option<Disk> {
    let directory = Config::current().blacklist_file;

    if directory.trim().is_empty() {
        return None;
    }

    let (parent, name) = parent_disk(&directory).ok()?;

    if !parent.directory_exists(&name).await.unwrap_or(false) {
        return None;
    }

    storage::build(LocalDisk::new(directory)).ok()
}

/// The disk of a directory's parent, and the directory's name in it.
pub(crate) fn parent_disk(directory: &str) -> laravel::Result<(Disk, String)> {
    let path = Path::new(directory);
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default()
        .to_owned();

    Ok((storage::build(LocalDisk::new(parent))?, name))
}

/// The `.txt` files directly in the disk's root, sorted by name.
#[allow(
    clippy::case_sensitive_file_extension_comparisons,
    reason = "only lowercase `.txt` files are lists"
)]
pub(crate) async fn list_files(disk: &Disk) -> Vec<String> {
    let mut files: Vec<String> = disk
        .files("")
        .try_collect::<Vec<String>>()
        .await
        .unwrap_or_default()
        .into_iter()
        .filter(|file| file.ends_with(".txt") && !file.starts_with('.'))
        .collect();
    files.sort();

    files
}

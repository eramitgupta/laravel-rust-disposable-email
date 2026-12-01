//! Shared test helpers, in the package guide's shape: `configure()` and `create()` build the test
//! application. The fixtures live in `tests/fixtures/`.

#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};

use erag_disposable::Config;
use erag_disposable::support::ResponseParser;
use laravel::Application;
use laravel::foundation::ApplicationBuilder;
use laravel::testing::TestCommandResult;
use tempfile::TempDir;

pub const REMOTE_URL: &str = "http://github.local/disposable_email.txt";
pub const REMOTE: &str = "github.local/*";
pub const SYNC: &str = "erag:sync-disposable-email-list";
pub const MALFORMED_EMAIL: &str = "malformed email";
pub const VALID_EMAILS: [&str; 4] = [
    "taylor@example.com",
    "jane.doe@gmail.com",
    "ferris@rust-lang.org",
    "someone@outlook.com",
];

/// The test's own list folder. The application owns it, so it's deleted with the application.
#[derive(Debug)]
pub struct Lists(TempDir);

/// The test application, with the fixture whitelist and a faked remote URL.
///
/// Each application gets a temporary list folder holding the fixture lists and the list a sync of
/// the fixture remote writes, so nothing is written into the package's own `storage/`. Add
/// `.with_envs(..)` for a test that needs other settings.
pub fn configure() -> ApplicationBuilder {
    let mut whitelist = fixture_lines("whitelist/main_whitelist.txt");
    whitelist.extend(fixture_lines("whitelist/another_whitelist.txt"));

    let builder = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("DISPOSABLE_EMAIL_REMOTE_URL", REMOTE_URL.to_owned()),
            ("DISPOSABLE_EMAIL_WHITELIST", whitelist.join(",")),
        ])
        .with_providers(|providers| {
            providers.add(erag_disposable::DisposableEmailServiceProvider);
        });

    with_temporary_lists(builder, |folder| {
        for name in ["main_blacklist.txt", "another_blacklist.txt", "blacklist_subdomain.txt"] {
            fs::copy(fixture(&format!("blacklist/{name}")), folder.join(name)).expect("copy fixture");
        }
        let synced = ResponseParser::parse(&fixture_load("github_disposable_email.txt")).join("\n") + "\n";
        fs::write(folder.join("disposable_email.txt"), synced).expect("write the synced list");
    })
}

/// Point `DISPOSABLE_EMAIL_BLACKLIST_FILE` at a new temporary folder that `fill` prepares. The
/// application owns the folder, so it's deleted with the application.
pub fn with_temporary_lists(builder: ApplicationBuilder, fill: impl FnOnce(&Path)) -> ApplicationBuilder {
    let lists = tempfile::tempdir().expect("temporary directory");
    fill(lists.path());
    let folder = lists.path().to_str().expect("UTF-8 path").to_owned();

    builder
        .with_env("DISPOSABLE_EMAIL_BLACKLIST_FILE", folder)
        .with_services(move |services| {
            services.instance(Lists(lists));
        })
}

#[must_use]
pub fn create() -> Application {
    configure().create()
}

/// The current application's list folder.
pub fn lists() -> PathBuf {
    PathBuf::from(&laravel::config().section::<Config>().blacklist_file)
}

pub fn synced_list_path() -> PathBuf {
    lists().join("disposable_email.txt")
}

pub fn synced_list() -> String {
    fs::read_to_string(synced_list_path()).expect("synced list exists")
}

/// Temporary files a write left behind.
pub fn temporary_list_files() -> Vec<String> {
    fs::read_dir(lists())
        .expect("list folder exists")
        .map(|entry| entry.expect("entry").file_name().to_string_lossy().into_owned())
        .filter(|name| {
            name.starts_with(".laravel-storage-")
                || Path::new(name).extension().is_some_and(|extension| extension == "tmp")
        })
        .collect()
}

pub fn fixture(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(path)
}

pub fn fixture_load(path: &str) -> String {
    fs::read_to_string(fixture(path)).expect("fixture exists")
}

/// The fixture's non-empty lines.
pub fn fixture_lines(path: &str) -> Vec<String> {
    fixture_load(path)
        .lines()
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect()
}

pub fn email_at(domain: &str) -> String {
    format!("person@{domain}")
}

pub fn whitelisted_email() -> String {
    email_at(&fixture_lines("whitelist/main_whitelist.txt")[0])
}

pub fn custom_blacklisted_email() -> String {
    email_at(&fixture_lines("blacklist/main_blacklist.txt")[0])
}

pub fn default_blacklisted_email() -> String {
    email_at(&fixture_lines("github_disposable_email.txt")[0])
}

/// Assert that stdout or stderr contains `expected`.
pub fn assert_output(result: &TestCommandResult, expected: &str) {
    let output = format!("{}{}", result.output(), result.error_output());
    assert!(
        output.contains(expected),
        "expected output to contain {expected:?}, got:\n{output}"
    );
}

/// Whether `value` is a valid domain, by the tests' own pattern:
/// `/^(?!\-)(?:[a-zA-Z0-9\-]{0,62}[a-zA-Z0-9]\.)+[a-zA-Z]{2,63}$/`.
pub fn is_valid_domain(value: &str) -> bool {
    if value.starts_with('-') {
        return false;
    }
    let Some((labels, tld)) = value.rsplit_once('.') else {
        return false;
    };
    let label_valid = |label: &str| {
        (1..=63).contains(&label.len())
            && label.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
            && label.bytes().last().is_some_and(|byte| byte.is_ascii_alphanumeric())
    };
    (2..=63).contains(&tld.len())
        && tld.bytes().all(|byte| byte.is_ascii_alphabetic())
        && labels.split('.').all(label_valid)
}

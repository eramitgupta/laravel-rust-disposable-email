//! Keeps `stubs/disposable_email.rs`, the copy-paste config file, in step with `Config`.

mod common;

#[path = "../stubs/disposable_email.rs"]
mod stub;

use erag_disposable::Config;
use laravel::Application;
use laravel::config::Env;
use laravel::testing::MakesConsoleRequests;

const VARIABLES: [(&str, &str); 7] = [
    ("DISPOSABLE_EMAIL_BLACKLIST_FILE", "storage/lists"),
    (
        "DISPOSABLE_EMAIL_REMOTE_URL",
        "https://a.test/one.txt, https://b.test/two.txt,",
    ),
    ("DISPOSABLE_EMAIL_SYNC_TIMEOUT", "15"),
    ("DISPOSABLE_EMAIL_WHITELIST", "trusted.test,partner.test"),
    ("DISPOSABLE_EMAIL_BLOCK_SUBDOMAINS", "false"),
    ("DISPOSABLE_EMAIL_CACHE_ENABLED", "true"),
    ("DISPOSABLE_EMAIL_CACHE_TTL", "120"),
];

#[laravel::test]
fn the_stub_has_the_package_defaults() {
    assert_eq!(stub::disposable_email(&Env::default()), Config::default());
}

#[laravel::test]
fn the_stub_reads_every_variable_like_the_section() {
    let env = Env::from_iter(VARIABLES);

    assert_eq!(stub::disposable_email(&env), Config::from_env(&env));
    env.validate().expect("every variable is valid");
}

/// An application that loads the config file, as `src/app.rs` does.
fn with_the_config_file() -> Application {
    common::configure()
        .with_env(
            "DISPOSABLE_EMAIL_REMOTE_URL",
            "https://a.test/one.txt,https://b.test/two.txt",
        )
        .with_config(|config, env| {
            config.set(stub::disposable_email(env));
        })
        .create()
}

#[laravel::test(app = with_the_config_file)]
async fn the_stub_loads_as_the_application_s_config_file(app: Application) {
    assert_eq!(laravel::config().section::<Config>().remote_url.len(), 2);

    let result = app.command("disposable:stats").await;
    result.assert_successful();
    let row = result
        .output()
        .lines()
        .find(|line| line.contains("Remote sources"))
        .expect("row");
    assert!(row.contains('2'), "{row}");
}

#[laravel::test]
fn the_configuration_guide_shows_the_stub_as_it_is() {
    let stub = include_str!("../stubs/disposable_email.rs");
    let guide = include_str!("../docs/configuration.md");

    assert!(
        guide.contains(stub.trim()),
        "docs/configuration.md must show stubs/disposable_email.rs unchanged"
    );
}

//! The `Disposable` facade and the service provider.

use std::time::Duration;

mod common;

use common::{MALFORMED_EMAIL, VALID_EMAILS, custom_blacklisted_email, default_blacklisted_email, whitelisted_email};
use erag_disposable::support::Email;
use erag_disposable::{Config, Disposable, Source};
use laravel::Application;
use laravel::config::Env;

#[laravel::test(app = common::create)]
async fn disposable_facade_email_check() -> laravel::Result<()> {
    assert!(Disposable::email(&default_blacklisted_email()).await?);
    assert!(Disposable::email(&custom_blacklisted_email()).await?);
    assert!(!Disposable::email(&whitelisted_email()).await?);
    assert!(!Disposable::email(VALID_EMAILS[0]).await?);
    assert!(!Disposable::email(MALFORMED_EMAIL).await?);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn disposable_facade_domain_check() -> laravel::Result<()> {
    for (email, result) in [
        (whitelisted_email(), false),
        (VALID_EMAILS[0].to_owned(), false),
        (default_blacklisted_email(), true),
        (custom_blacklisted_email(), true),
    ] {
        let domain = email.split_once('@').map_or("", |(_, domain)| domain);

        assert_eq!(Disposable::domain(&email).await?, result, "{email}");
        assert_eq!(Disposable::domain(domain).await?, result, "{domain}");
    }

    Ok(())
}

#[laravel::test(app = common::create)]
async fn returns_the_matched_source_in_detailed_checks() -> laravel::Result<()> {
    let built_in = Disposable::check("person@0-mail.com").await?;
    let custom = Disposable::check(&custom_blacklisted_email()).await?;
    let whitelist = Disposable::check(&whitelisted_email()).await?;

    assert_eq!(built_in.source(), Some(Source::BuiltIn));
    assert_eq!(custom.source(), Some(Source::Custom));
    assert_eq!(whitelist.source(), Some(Source::Whitelist));
    assert!(whitelist.whitelisted());
    assert_eq!(built_in.to_array()["source"], "built-in");

    Ok(())
}

fn with_the_cache() -> Application {
    common::configure()
        .with_env("DISPOSABLE_EMAIL_CACHE_ENABLED", "true")
        .create()
}

fn with_a_one_minute_cache() -> Application {
    common::configure()
        .with_envs([
            ("DISPOSABLE_EMAIL_CACHE_ENABLED", "true"),
            ("DISPOSABLE_EMAIL_CACHE_TTL", "60"),
        ])
        .create()
}

#[laravel::test(app = with_the_cache)]
async fn caches_the_domain_list_when_enabled() -> laravel::Result<()> {
    assert!(!Disposable::email("person@late.test").await?);
    std::fs::write(common::lists().join("late.txt"), "late.test\n")?;
    assert!(!Disposable::email("person@late.test").await?);

    Email::clear_cache().await?;
    assert!(Disposable::email("person@late.test").await?);

    Ok(())
}

#[laravel::test(app = with_a_one_minute_cache)]
async fn the_cached_list_expires_after_the_cache_ttl(app: Application) -> laravel::Result<()> {
    assert!(!Disposable::email("person@late.test").await?);
    std::fs::write(common::lists().join("late.txt"), "late.test\n")?;

    app.travel(Duration::from_secs(59));
    assert!(!Disposable::email("person@late.test").await?, "still cached");

    app.travel(Duration::from_secs(2));
    assert!(Disposable::email("person@late.test").await?, "reloaded after the TTL");

    Ok(())
}

#[laravel::test(app = common::create)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "`#[laravel::test]` passes the application by value"
)]
fn registers_the_package_service_provider(app: Application) {
    assert!(
        app.providers()
            .names()
            .any(|name| name.ends_with("DisposableEmailServiceProvider"))
    );
}

fn configured_by_env_and_code() -> Application {
    common::configure()
        .with_envs([
            ("DISPOSABLE_EMAIL_BLACKLIST_FILE", "storage/lists"),
            (
                "DISPOSABLE_EMAIL_REMOTE_URL",
                "https://a.test/one.txt, https://b.test/two.txt",
            ),
            ("DISPOSABLE_EMAIL_SYNC_TIMEOUT", "15"),
            ("DISPOSABLE_EMAIL_WHITELIST", "trusted.test,partner.test"),
            ("DISPOSABLE_EMAIL_BLOCK_SUBDOMAINS", "false"),
            ("DISPOSABLE_EMAIL_CACHE_ENABLED", "true"),
            ("DISPOSABLE_EMAIL_CACHE_TTL", "120"),
        ])
        .with_config(|config, _| {
            config.section_mut::<Config>().cache_ttl = Duration::from_mins(5);
        })
        .create()
}

#[laravel::test(app = configured_by_env_and_code)]
fn reads_the_environment_and_lets_the_application_override_it() {
    let config = laravel::config();
    let config = config.section::<Config>();
    assert_eq!(config.blacklist_file, "storage/lists");
    assert_eq!(config.remote_url, ["https://a.test/one.txt", "https://b.test/two.txt"]);
    assert_eq!(config.sync_timeout, 15);
    assert_eq!(config.whitelist, ["trusted.test", "partner.test"]);
    assert!(!config.block_subdomains);
    assert!(config.cache_enabled);
    assert_eq!(config.cache_ttl, Duration::from_mins(5));
}

#[laravel::test]
fn defaults_match_the_documented_defaults() {
    let config = Config::default();

    assert_eq!(config.blacklist_file, "storage/app/blacklist_file");
    assert_eq!(config.remote_url, [erag_disposable::DEFAULT_REMOTE_URL]);
    assert_eq!(config.sync_timeout, 30);
    assert_eq!(config.whitelist, Vec::<String>::new());
    assert!(config.block_subdomains);
    assert!(!config.cache_enabled);
    assert_eq!(config.cache_ttl, Duration::from_secs(60));
}

#[laravel::test]
fn sync_timeouts_that_are_not_positive_are_kept_for_the_command_to_replace() {
    for (value, expected) in [("0", 0), ("-1", -1), ("15", 15)] {
        let env = Env::from_iter([("DISPOSABLE_EMAIL_SYNC_TIMEOUT", value)]);
        assert_eq!(Config::from_env(&env).sync_timeout, expected, "{value}");
        env.validate().expect("no startup error");
    }
}

#[laravel::test]
fn a_sync_timeout_that_is_not_a_number_stops_the_application() {
    let env = Env::from_iter([("DISPOSABLE_EMAIL_SYNC_TIMEOUT", "invalid")]);
    let _ = Config::from_env(&env);

    let error = env.validate().expect_err("an invalid variable");
    assert!(error.to_string().contains("DISPOSABLE_EMAIL_SYNC_TIMEOUT"), "{error}");
}

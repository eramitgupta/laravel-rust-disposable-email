//! The code examples from the guides at <https://erag.in/laravel-rust-disposable-email/>, exactly
//! as a reader pastes them, inside the files an application created with `laravel new` already
//! has. Each module is one example, named after its guide page. The `run` module at the end runs
//! every example, and the testing guide's `#[laravel::test]` examples run as they are.
//!
//! When a guide's example changes on the website, change it here too.

#![allow(dead_code, missing_docs, unreachable_pub)]

// An application's library is named `app`, which `#[laravel::test]` and the guides rely on...
extern crate self as app;

mod common;

#[path = "../stubs/disposable_email.rs"]
pub mod stub;

/// The reader's `src/console/inspire.rs`, which the scheduling guide's schedule keeps.
pub mod console {
    use laravel::console::{Console, command};

    /// Display an inspiring quote.
    #[command("inspire")]
    async fn inspire(console: &mut Console) -> laravel::Result<u8> {
        console.info("Simplicity is the ultimate sophistication.");

        Ok(0)
    }
}

/// The reader's `src/config/`, holding the copied config file.
pub mod config {
    pub use super::stub as disposable_email;
}

/// The reader's `src/testing.rs`, with the `/register` routes the testing guide assumes, and a
/// temporary list folder so the examples write nothing into the package's own `storage/`.
pub mod testing {
    use erag_disposable::disposable_email;
    use laravel::foundation::ApplicationBuilder;
    use laravel::prelude::*;
    use serde_json::{Value, json};

    #[laravel::input]
    #[validate(anyone)]
    #[derive(Debug)]
    pub struct Register {
        #[transform(lowercase)]
        #[validate(bail, required, email, disposable_email())]
        pub email: String,
    }

    pub async fn store(Valid(_input): Valid<Register>) -> Redirect {
        Redirect::back()
    }

    pub async fn store_json(Valid(input): Valid<Register>) -> Json<Value> {
        Json(json!({ "email": input.email }))
    }

    fn web(route: &mut Router) {
        route.post("/register", store);
        route.post("/subscribe", crate::run::subscribe);
        route.get("/remote-sources", crate::configuration_8::show);
        route.post("/flash-register", crate::validation_8::store);
    }

    fn api(route: &mut Router) {
        route.post("/register", store_json);
    }

    /// The reader's `src/http/middleware/handle_inertia_requests.rs`.
    #[derive(Debug)]
    pub struct HandleInertiaRequests;

    impl laravel::inertia::Middleware for HandleInertiaRequests {}

    pub fn configure() -> ApplicationBuilder {
        let builder = Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .with_providers(|providers| {
                providers.add(erag_disposable::DisposableEmailServiceProvider);
            });

        crate::common::with_temporary_lists(builder, |_| {})
            .with_routing(|routing, _| {
                routing.web(web).api(api);
            })
            .with_middleware(|middleware, _| {
                middleware.web(|web| {
                    web.append(laravel::inertia::middleware(HandleInertiaRequests));
                });
            })
    }

    #[must_use]
    pub fn create() -> Application {
        configure().create()
    }
}

#[allow(
    dead_code,
    unused_imports,
    unused_variables,
    clippy::all,
    clippy::pedantic,
    missing_docs
)]
mod checking_in_code_1 {
    pub(crate) async fn example() -> laravel::Result<()> {
        use erag_disposable::Disposable;

        if Disposable::email("someone@mailinator.com").await? {
            // Ask for a permanent address...
        }

        assert!(Disposable::domain("mailinator.com").await?);
        assert!(Disposable::domain("someone@mailinator.com").await?);

        Ok(())
    }
}

#[allow(
    dead_code,
    unused_imports,
    unused_variables,
    clippy::all,
    clippy::pedantic,
    missing_docs
)]
mod checking_in_code_2 {
    pub(crate) async fn example() -> laravel::Result<()> {
        use erag_disposable::{Disposable, Source};

        let result = Disposable::check("someone@inbox.mailinator.com").await?;

        assert!(result.disposable());
        assert_eq!(result.domain(), "inbox.mailinator.com");
        assert_eq!(result.matched_domain(), Some("mailinator.com"));
        assert_eq!(result.source(), Some(Source::BuiltIn));
        assert!(!result.whitelisted());

        Ok(())
    }
}

#[allow(
    dead_code,
    unused_imports,
    unused_variables,
    clippy::all,
    clippy::pedantic,
    missing_docs
)]
mod checking_in_code_3 {
    pub(crate) async fn example() -> laravel::Result<()> {
        use erag_disposable::Disposable;
        let result = Disposable::check("someone@mailinator.com").await?;

        // {"disposable": true, "domain": "mailinator.com", "matched_domain": "mailinator.com", "source": "built-in"}
        println!("{}", result.to_array());

        Ok(())
    }
}

#[allow(
    dead_code,
    unused_imports,
    unused_variables,
    clippy::all,
    clippy::pedantic,
    missing_docs
)]
mod checking_in_code_4 {
    use erag_disposable::Disposable;
    use laravel::console::{Console, command};

    /// Check whether an email address is disposable.
    #[command("email:check")]
    async fn check_email(
        /// The email address to check.
        email: String,
        console: &mut Console,
    ) -> laravel::Result<u8> {
        let result = Disposable::check(&email).await?;

        if result.disposable() {
            console.error(format!(
                "{email} is disposable ({})",
                result.matched_domain().unwrap_or_default()
            ));

            return Ok(1);
        }

        console.info(format!("{email} is allowed"));

        Ok(0)
    }
}

#[allow(
    dead_code,
    unused_imports,
    unused_variables,
    clippy::all,
    clippy::pedantic,
    missing_docs
)]
mod checking_in_code_5 {
    pub(crate) async fn example() -> laravel::Result<()> {
        use erag_disposable::DisposableEmailRule;

        // The 3,759 built-in entries, duplicates included.
        let built_in = DisposableEmailRule::get_built_in_providers();

        // Every blocked domain: the built-in list, then the list files.
        let all = DisposableEmailRule::get_default_unauthorized_providers().await?;

        println!("{} built-in, {} in total", built_in.len(), all.len());

        Ok(())
    }
}

#[allow(
    dead_code,
    unused_imports,
    unused_variables,
    clippy::all,
    clippy::pedantic,
    missing_docs
)]
mod checking_in_code_6 {
    pub(crate) async fn example() -> laravel::Result<()> {
        use erag_disposable::support::Email;

        Email::clear_cache().await?;

        Ok(())
    }
}

#[allow(
    dead_code,
    unused_imports,
    unused_variables,
    clippy::all,
    clippy::pedantic,
    missing_docs
)]
mod configuration_1 {
    use erag_disposable::Config;
    use laravel::Application;
    use laravel::foundation::ApplicationBuilder;

    pub fn configure() -> ApplicationBuilder {
        Application::configure()
            .with_providers(|providers| {
                providers.add(erag_disposable::DisposableEmailServiceProvider);
            })
            .with_config(|config, _| {
                let disposable = config.section_mut::<Config>();
                disposable.block_subdomains = false;
                disposable.whitelist.push("partner.com".into());
            })
    }
}

#[allow(
    dead_code,
    unused_imports,
    unused_variables,
    clippy::all,
    clippy::pedantic,
    missing_docs
)]
mod configuration_2 {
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
}

#[allow(
    dead_code,
    unused_imports,
    unused_variables,
    clippy::all,
    clippy::pedantic,
    missing_docs
)]
mod configuration_3 {
    use laravel::Application;
    use laravel::foundation::ApplicationBuilder;

    pub fn configure() -> ApplicationBuilder {
        Application::configure()
            .with_providers(|providers| {
                providers.add(erag_disposable::DisposableEmailServiceProvider);
            })
            .with_config(|config, env| {
                config.set(crate::config::disposable_email::disposable_email(env));
            })
    }
}

#[allow(
    dead_code,
    unused_imports,
    unused_variables,
    clippy::all,
    clippy::pedantic,
    missing_docs
)]
mod configuration_4 {
    use erag_disposable::{Config, DEFAULT_REMOTE_URL};
    use std::time::Duration;
    fn list(value: &str) -> Vec<String> {
        value.split(',').map(|item| item.trim().to_owned()).collect()
    }
    pub(crate) fn example(env: &laravel::config::Env) -> Config {
        Config {
            remote_url: env.get::<String>("DISPOSABLE_EMAIL_REMOTE_URL").map_or_else(
                || {
                    vec![
                        DEFAULT_REMOTE_URL.to_owned(),
                        "https://example.com/extra-domains.txt".to_owned(),
                    ]
                },
                |urls| list(&urls),
            ),
            ..Config::from_env(env)
        }
    }
}

#[allow(
    dead_code,
    unused_imports,
    unused_variables,
    clippy::all,
    clippy::pedantic,
    missing_docs
)]
mod configuration_5 {
    use erag_disposable::{Config, DEFAULT_REMOTE_URL};
    use std::time::Duration;
    fn list(value: &str) -> Vec<String> {
        value.split(',').map(|item| item.trim().to_owned()).collect()
    }
    pub(crate) fn example(env: &laravel::config::Env) -> Config {
        Config {
            cache_ttl: env
                .get("DISPOSABLE_EMAIL_CACHE_TTL")
                .map_or(Duration::from_mins(10), Duration::from_secs),
            ..Config::from_env(env)
        }
    }
}

#[allow(
    dead_code,
    unused_imports,
    unused_variables,
    clippy::all,
    clippy::pedantic,
    missing_docs
)]
mod configuration_6 {
    use erag_disposable::Config;
    use laravel::config::Env;

    pub fn disposable_email(env: &Env) -> Config {
        Config {
            cache_enabled: true,
            ..Config::from_env(env)
        }
    }
}

#[allow(
    dead_code,
    unused_imports,
    unused_variables,
    clippy::all,
    clippy::pedantic,
    missing_docs
)]
mod configuration_7 {
    use std::time::Duration;

    use erag_disposable::Config;
    use laravel::Application;

    pub fn configure() -> laravel::foundation::ApplicationBuilder {
        Application::configure()
            .with_providers(|providers| {
                providers.add(erag_disposable::DisposableEmailServiceProvider);
            })
            .with_config(|config, _| {
                let disposable = config.section_mut::<Config>();
                disposable.cache_enabled = true;
                disposable.cache_ttl = Duration::from_mins(10);
            })
    }
}

#[allow(
    dead_code,
    unused_imports,
    unused_variables,
    clippy::all,
    clippy::pedantic,
    missing_docs
)]
mod configuration_8 {
    use erag_disposable::Config;
    use laravel::config::Section;

    pub async fn show(config: Section<Config>) -> String {
        format!("{} remote sources", config.remote_url.len())
    }
}

#[allow(
    dead_code,
    unused_imports,
    unused_variables,
    clippy::all,
    clippy::pedantic,
    missing_docs
)]
mod configuration_9 {
    use erag_disposable::Config;

    pub(crate) fn remote_sources() -> usize {
        laravel::config().section::<Config>().remote_url.len()
    }
}

#[allow(
    dead_code,
    unused_imports,
    unused_variables,
    clippy::all,
    clippy::pedantic,
    missing_docs
)]
mod configuration_10 {
    use erag_disposable::Config;
    use laravel::Application;

    pub(crate) fn with_partner_whitelisted() -> Application {
        Application::configure()
            .with_providers(|providers| {
                providers.add(erag_disposable::DisposableEmailServiceProvider);
            })
            .with_env("DISPOSABLE_EMAIL_WHITELIST", "partner.test")
            .create()
    }
}

#[allow(
    dead_code,
    unused_imports,
    unused_variables,
    clippy::all,
    clippy::pedantic,
    missing_docs
)]
mod custom_lists_1 {
    use erag_disposable::Config;
    use laravel::Application;
    use laravel::foundation::ApplicationBuilder;

    pub fn configure() -> ApplicationBuilder {
        Application::configure()
            .with_providers(|providers| {
                providers.add(erag_disposable::DisposableEmailServiceProvider);
            })
            .with_config(|config, _| {
                config.section_mut::<Config>().whitelist.push("partner.com".into());
            })
    }
}

#[allow(
    dead_code,
    unused_imports,
    unused_variables,
    clippy::all,
    clippy::pedantic,
    missing_docs
)]
mod custom_lists_2 {
    pub(crate) async fn example() -> laravel::Result<()> {
        use erag_disposable::{Disposable, Source};

        let result = Disposable::check("someone@partner.com").await?;

        assert!(!result.disposable());
        assert_eq!(result.source(), Some(Source::Whitelist));

        Ok(())
    }
}

#[allow(
    dead_code,
    unused_imports,
    unused_variables,
    clippy::all,
    clippy::pedantic,
    missing_docs
)]
mod installation_1 {
    use laravel::Application;
    use laravel::foundation::ApplicationBuilder;

    pub fn configure() -> ApplicationBuilder {
        Application::configure().with_providers(|providers| {
            providers.add(erag_disposable::DisposableEmailServiceProvider);
        })
    }
}

#[allow(
    dead_code,
    unused_imports,
    unused_variables,
    clippy::all,
    clippy::pedantic,
    missing_docs
)]
mod installation_2 {
    use laravel::schedule::{self, Schedule};

    #[schedule::tasks]
    fn schedule(schedule: &mut Schedule) {
        schedule.command("erag:sync-disposable-email-list").daily();
    }
}

#[allow(
    dead_code,
    unused_imports,
    unused_variables,
    clippy::all,
    clippy::pedantic,
    missing_docs
)]
mod scheduling_1 {
    use laravel::schedule::{self, Schedule};

    #[schedule::tasks]
    fn schedule(schedule: &mut Schedule) {
        schedule.command("inspire").hourly();

        schedule.command("erag:sync-disposable-email-list").daily();
    }
}

#[allow(
    dead_code,
    unused_imports,
    unused_variables,
    clippy::all,
    clippy::pedantic,
    missing_docs
)]
mod scheduling_2 {
    use laravel::schedule::{self, Schedule};

    #[schedule::tasks]
    fn schedule(schedule: &mut Schedule) {
        schedule
            .command("erag:sync-disposable-email-list")
            .daily_at("03:30")
            .environments(["production"]);
    }
}

#[allow(
    dead_code,
    unused_imports,
    unused_variables,
    clippy::all,
    clippy::pedantic,
    missing_docs
)]
mod scheduling_3 {
    use laravel::schedule::{self, Schedule};

    #[schedule::tasks]
    fn schedule(schedule: &mut Schedule) {
        schedule.use_cache("database");

        schedule
            .command("erag:sync-disposable-email-list")
            .hourly()
            .without_overlapping();
    }
}

#[allow(
    dead_code,
    unused_imports,
    unused_variables,
    clippy::all,
    clippy::pedantic,
    missing_docs
)]
mod scheduling_4 {
    use laravel::schedule::{self, Schedule};

    #[schedule::tasks]
    fn schedule(schedule: &mut Schedule) {
        schedule
            .command("erag:sync-disposable-email-list")
            .daily()
            .append_output_to("storage/logs/disposable-sync.log");
    }
}

#[allow(
    dead_code,
    unused_imports,
    unused_variables,
    clippy::all,
    clippy::pedantic,
    missing_docs
)]
mod scheduling_5 {
    use laravel::event::Event;
    use laravel::schedule::{self, Schedule, TaskResult};

    #[schedule::tasks]
    fn schedule(schedule: &mut Schedule) {
        schedule
            .command("erag:sync-disposable-email-list")
            .daily()
            .append_output_to("storage/logs/disposable-sync.log")
            .on_failure(async |result: Event<TaskResult>| {
                tracing::error!(exit_code = ?result.exit_code, error = ?result.error, "Disposable email sync failed");
            });
    }
}

#[allow(
    dead_code,
    unused_imports,
    unused_variables,
    clippy::all,
    clippy::pedantic,
    missing_docs
)]
mod scheduling_6 {
    use laravel::schedule::{self, Schedule};

    #[schedule::tasks]
    fn schedule(schedule: &mut Schedule) {
        schedule.use_cache("database");

        schedule
            .command("erag:sync-disposable-email-list")
            .daily()
            .on_one_runner()
            .without_overlapping();
    }
}

#[allow(
    dead_code,
    unused_imports,
    unused_variables,
    clippy::all,
    clippy::pedantic,
    missing_docs
)]
mod scheduling_7 {
    use laravel::event::Event;
    use laravel::schedule::{self, Schedule, TaskResult};

    #[schedule::tasks]
    fn schedule(schedule: &mut Schedule) {
        schedule.use_cache("database");

        schedule.command("inspire").hourly();

        schedule
            .command("erag:sync-disposable-email-list")
            .daily_at("03:30")
            .environments(["production"])
            .without_overlapping()
            .append_output_to("storage/logs/disposable-sync.log")
            .on_failure(async |result: Event<TaskResult>| {
                tracing::error!(exit_code = ?result.exit_code, error = ?result.error, "Disposable email sync failed");
            });
    }
}

#[allow(
    dead_code,
    unused_imports,
    unused_variables,
    clippy::all,
    clippy::pedantic,
    missing_docs
)]
mod testing_1 {
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn disposable_emails_are_rejected(app: Application) {
        app.post("/register")
            .from("/register")
            .form([("email", "someone@mailinator.com")])
            .await
            .assert_redirect_back_with_errors(&["email"])
            .assert_invalid(&["email"])
            .assert_invalid_messages(&[("email", "belongs to an unauthorized email provider")])
            .assert_session_has_input("email", "someone@mailinator.com");
    }

    #[laravel::test]
    async fn subdomains_of_disposable_domains_are_rejected(app: Application) {
        app.post("/register")
            .from("/register")
            .form([("email", "someone@a.b.mailinator.com")])
            .await
            .assert_invalid(&["email"]);
    }

    #[laravel::test]
    async fn permanent_emails_are_accepted(app: Application) {
        app.post("/register")
            .from("/register")
            .form([("email", "taylor@example.com")])
            .await
            .assert_redirect_back_without_errors()
            .assert_valid(&["email"]);
    }
}

#[allow(
    dead_code,
    unused_imports,
    unused_variables,
    clippy::all,
    clippy::pedantic,
    missing_docs
)]
mod testing_2 {
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn the_api_rejects_disposable_emails(app: Application) {
        app.post("/api/register")
            .json(json!({ "email": "someone@mailinator.com" }))
            .await
            .assert_status(422)
            .assert_invalid(&["email"])
            .assert_invalid_messages(&[("email", "The email belongs to an unauthorized email provider.")]);
    }
}

#[allow(
    dead_code,
    unused_imports,
    unused_variables,
    clippy::all,
    clippy::pedantic,
    missing_docs
)]
mod testing_3 {
    use laravel::testing::prelude::*;

    fn with_mailinator_whitelisted() -> Application {
        app::testing::configure()
            .with_envs([("DISPOSABLE_EMAIL_WHITELIST", "mailinator.com")])
            .create()
    }

    #[laravel::test(app = with_mailinator_whitelisted)]
    async fn whitelisted_domains_are_accepted(app: Application) {
        app.post("/register")
            .from("/register")
            .form([("email", "someone@mailinator.com")])
            .await
            .assert_valid(&["email"]);
    }
}

#[allow(
    dead_code,
    unused_imports,
    unused_variables,
    clippy::all,
    clippy::pedantic,
    missing_docs
)]
mod testing_4 {
    use std::time::Duration;

    use erag_disposable::Disposable;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn cached_lists_expire_after_the_cache_ttl() -> laravel::Result<()> {
        let lists = tempfile::tempdir()?;
        let app = app::testing::configure()
            .with_envs([
                ("CACHE_STORE", "memory"),
                ("DISPOSABLE_EMAIL_CACHE_ENABLED", "true"),
                ("DISPOSABLE_EMAIL_CACHE_TTL", "60"),
                (
                    "DISPOSABLE_EMAIL_BLACKLIST_FILE",
                    lists.path().to_str().unwrap_or_default(),
                ),
            ])
            .create();

        app.scope(async || {
            assert!(!Disposable::email("someone@new-disposable.test").await?);
            std::fs::write(lists.path().join("manual.txt"), "new-disposable.test\n")?;

            app.travel(Duration::from_secs(59));
            assert!(!Disposable::email("someone@new-disposable.test").await?);

            app.travel(Duration::from_secs(2));
            assert!(Disposable::email("someone@new-disposable.test").await?);

            Ok(())
        })
        .await
    }
}

#[allow(
    dead_code,
    unused_imports,
    unused_variables,
    clippy::all,
    clippy::pedantic,
    missing_docs
)]
mod testing_5 {
    use erag_disposable::Disposable;
    use laravel::http::client;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn synced_domains_are_blocked() -> laravel::Result<()> {
        let lists = tempfile::tempdir()?;
        let app = app::testing::configure()
            .with_envs([(
                "DISPOSABLE_EMAIL_BLACKLIST_FILE",
                lists.path().to_str().unwrap_or_default(),
            )])
            .create();

        app.scope(async || {
            let http = client::fake().with("raw.githubusercontent.com/*", "fresh-disposable.test\n");

            app.command("erag:sync-disposable-email-list")
                .await
                .assert_successful()
                .assert_error_output_contains("Added 1 new domains");

            http.assert_sent(|request| request.url().ends_with("/disposable_email.txt"));
            assert!(Disposable::email("someone@fresh-disposable.test").await?);

            Ok(())
        })
        .await
    }
}

#[allow(
    dead_code,
    unused_imports,
    unused_variables,
    clippy::all,
    clippy::pedantic,
    missing_docs
)]
mod validation_1 {
    use erag_disposable::disposable_email;
    use laravel::prelude::*;

    #[laravel::input]
    #[validate(anyone)]
    pub struct Register {
        #[validate(required, max_length(255))]
        pub name: String,
        #[transform(lowercase)]
        #[validate(bail, required, email, disposable_email())]
        pub email: String,
    }
    pub async fn store(Valid(input): Valid<Register>) -> String {
        format!("Welcome, {}!", input.email)
    }
}

#[allow(
    dead_code,
    unused_imports,
    unused_variables,
    clippy::all,
    clippy::pedantic,
    missing_docs
)]
mod validation_2 {
    use erag_disposable::disposable_email;
    use laravel::prelude::*;
    #[laravel::input]
    #[validate(anyone)]
    pub struct Register {
        #[validate(bail, required, email, disposable_email())]
        pub email: String,
    }
}

#[allow(
    dead_code,
    unused_imports,
    unused_variables,
    clippy::all,
    clippy::pedantic,
    missing_docs
)]
mod validation_3 {
    use erag_disposable::disposable_email;
    use laravel::prelude::*;
    #[laravel::input]
    #[validate(anyone)]
    pub struct Invite {
        // "The work email belongs to an unauthorized email provider."
        #[validate(bail, required, email, disposable_email(), label = "work email")]
        pub email: String,
        // "Please use a permanent backup email."
        #[validate(email, disposable_email().message("Please use a permanent :attribute."), label = "backup email")]
        pub backup_email: Option<String>,
    }
}

#[allow(
    dead_code,
    unused_imports,
    unused_variables,
    clippy::all,
    clippy::pedantic,
    missing_docs
)]
mod validation_4 {
    use erag_disposable::DisposableEmailRule;
    use laravel::prelude::*;

    #[laravel::input]
    #[validate(anyone)]
    pub struct Quote {
        #[validate(bail, required, email, DisposableEmailRule::only(["competitor.com", "rival.test"]))]
        pub email: String,
    }
}

#[allow(
    dead_code,
    unused_imports,
    unused_variables,
    clippy::all,
    clippy::pedantic,
    missing_docs
)]
mod validation_5 {
    use erag_disposable::disposable_email;
    use laravel::http::Request;
    use laravel::validation::{Rule, Rules, Validate, ValidatesRequest};

    #[derive(serde::Deserialize, Validate)]
    pub struct Subscribe {
        #[validate(bail, required, email)]
        pub email: String,
    }

    impl ValidatesRequest for Subscribe {
        async fn authorize(_request: &Request) -> laravel::Result<bool> {
            Ok(true)
        }

        async fn rules(&self, _request: &Request, rules: Rules) -> laravel::Result<Rules> {
            Ok(rules.field("email", [Rule::custom(disposable_email())]))
        }
    }
}

#[allow(
    dead_code,
    unused_imports,
    unused_variables,
    clippy::all,
    clippy::pedantic,
    missing_docs
)]
mod validation_6 {
    pub(crate) async fn example() -> laravel::Result<()> {
        use erag_disposable::Disposable;
        use laravel::validation::{Rule, Rules, ValidationError};

        let rules = Rules::new().field(
            "email",
            [
                Rule::bail(),
                Rule::required(),
                Rule::email(),
                Rule::custom(Disposable::rule()),
            ],
        );

        let input = serde_json::from_value(serde_json::json!({ "email": "not-an-email" }))?;

        if let Err(ValidationError::Invalid(errors)) = rules.validate(&input).await {
            println!("{:?}", errors.errors()["email"]);
        }

        Ok(())
    }
}

#[allow(
    dead_code,
    unused_imports,
    unused_variables,
    clippy::all,
    clippy::pedantic,
    missing_docs
)]
mod validation_7 {
    use erag_disposable::disposable_email;
    use laravel::prelude::*;
    use laravel::validation::Validate;

    #[derive(serde::Deserialize, Validate)]
    pub struct Contact {
        #[validate(required, max_length(255))]
        pub name: String,
        #[validate(bail, required, email, disposable_email())]
        pub email: String,
    }

    #[laravel::input]
    #[validate(anyone)]
    pub struct InviteTeam {
        #[validate(each(email, disposable_email()))]
        pub emails: Vec<String>,
        pub owner: Contact,
    }
}

#[allow(
    dead_code,
    unused_imports,
    unused_variables,
    clippy::all,
    clippy::pedantic,
    missing_docs
)]
mod validation_8 {
    use erag_disposable::disposable_email;
    use laravel::prelude::*;
    #[laravel::input]
    #[validate(anyone)]
    pub struct Register {
        #[validate(bail, required, email, disposable_email())]
        pub email: String,
    }
    use laravel::inertia;

    pub async fn store(Valid(input): Valid<Register>) -> laravel::Result<Redirect> {
        inertia::flash("success", format!("Email is allowed: {}", input.email))?;

        Ok(Redirect::back())
    }
}

/// Runs every example above.
mod run {
    use std::time::Duration;

    use laravel::Application;
    use laravel::config::Env;
    use laravel::testing::prelude::*;
    use laravel::validation::{Valid, Validate, ValidationError};

    use crate::common::with_temporary_lists;

    const UNAUTHORIZED: &str = "The email belongs to an unauthorized email provider.";

    /// The handler for the `Subscribe` input, whose guide shows only its rules.
    pub async fn subscribe(Valid(input): Valid<crate::validation_5::Subscribe>) -> String {
        input.email
    }

    /// An application from a guide's `configure()`, as a test application with a temporary list
    /// folder.
    fn from_guide(builder: laravel::foundation::ApplicationBuilder) -> Application {
        with_temporary_lists(builder.for_testing(env!("CARGO_MANIFEST_DIR")), |_| {}).create()
    }

    /// A test application that also discovers this file's commands and schedules, as an
    /// application discovers its own. The scheduling guide's `use_cache("database")` needs a
    /// database, so it gets an in-memory SQLite one.
    fn with_guide_commands() -> Application {
        crate::testing::configure()
            .with_envs([
                ("DB_CONNECTION", "sqlite"),
                ("DATABASE_URL", "sqlite:file:guide-examples?mode=memory&cache=shared"),
            ])
            .with_services(|services| {
                services.discover(env!("CARGO_CRATE_NAME"));
            })
            .create()
    }

    fn email_errors(result: Result<(), ValidationError>) -> Vec<String> {
        match result {
            Ok(()) => Vec::new(),
            Err(ValidationError::Invalid(errors)) => errors.errors()["email"].clone(),
            Err(error) => panic!("validation could not run: {error}"),
        }
    }

    #[laravel::test(app = crate::testing::create)]
    async fn checking_in_code_examples() -> laravel::Result<()> {
        crate::checking_in_code_1::example().await?;
        crate::checking_in_code_2::example().await?;
        crate::checking_in_code_3::example().await?;
        crate::checking_in_code_5::example().await?;
        crate::checking_in_code_6::example().await
    }

    #[laravel::test(app = with_guide_commands)]
    async fn the_email_check_command(app: Application) {
        app.command("email:check someone@mailinator.com")
            .await
            .assert_exit_code(1)
            .assert_error_output_contains("someone@mailinator.com is disposable (mailinator.com)");
        app.command("email:check taylor@example.com")
            .await
            .assert_exit_code(0)
            .assert_error_output_contains("taylor@example.com is allowed");
    }

    #[laravel::test]
    fn the_config_files() {
        let env = Env::default();

        assert_eq!(
            crate::configuration_2::disposable_email(&env),
            erag_disposable::Config::default()
        );
        assert_eq!(crate::configuration_4::example(&env).remote_url.len(), 2);
        assert_eq!(crate::configuration_5::example(&env).cache_ttl, Duration::from_mins(10));
        assert!(crate::configuration_6::disposable_email(&env).cache_enabled);
    }

    #[laravel::test]
    fn the_application_configurations() {
        let section = |app: &Application| app.config().section::<erag_disposable::Config>().clone();

        let app = from_guide(crate::installation_1::configure());
        assert!(
            app.providers()
                .names()
                .any(|name| name.ends_with("DisposableEmailServiceProvider"))
        );

        let config = section(&from_guide(crate::configuration_1::configure()));
        assert!(!config.block_subdomains);
        assert!(config.whitelist.contains(&"partner.com".to_owned()));

        let config = section(&from_guide(crate::configuration_3::configure()));
        assert_eq!(config.remote_url, [erag_disposable::DEFAULT_REMOTE_URL]);

        let config = section(&from_guide(crate::configuration_7::configure()));
        assert!(config.cache_enabled);
        assert_eq!(config.cache_ttl, Duration::from_mins(10));

        let config = section(&crate::configuration_10::with_partner_whitelisted());
        assert_eq!(config.whitelist, ["partner.test"]);
    }

    #[laravel::test(app = crate::testing::create)]
    async fn reading_the_configuration(app: Application) {
        assert_eq!(crate::configuration_9::remote_sources(), 1);
        app.get("/remote-sources")
            .await
            .assert_ok()
            .assert_see("1 remote sources");
    }

    fn with_partner_whitelisted() -> Application {
        from_guide(crate::custom_lists_1::configure())
    }

    #[laravel::test(app = with_partner_whitelisted)]
    async fn the_whitelist_example() -> laravel::Result<()> {
        crate::custom_lists_2::example().await
    }

    /// The cache tables, which `laravel migrate` creates in an application made with `laravel new`.
    mod cache_tables {
        laravel::cache::tables!();
    }

    #[laravel::test(app = with_guide_commands)]
    async fn the_schedules(app: Application) -> laravel::Result<()> {
        laravel::db::default_connection()?
            .transaction(cache_tables::migrate)
            .await?;

        let result = app.command("schedule:list").await;

        result.assert_successful();
        let output = result.output();
        assert!(output.contains("erag:sync-disposable-email-list"), "{output}");
        assert!(output.contains("0 0 * * *"), "daily: {output}");
        assert!(output.contains("30 3 * * *"), "daily at 03:30: {output}");
        assert!(output.contains("0 * * * *"), "hourly: {output}");

        Ok(())
    }

    #[laravel::test(app = crate::testing::create)]
    async fn the_validation_inputs(app: Application) -> laravel::Result<()> {
        use crate::{validation_1, validation_2, validation_3, validation_4, validation_7};

        let register = |email: &str| validation_1::Register {
            name: "Taylor".into(),
            email: email.into(),
        };
        assert_eq!(
            email_errors(register("someone@mailinator.com").validate().await),
            [UNAUTHORIZED]
        );
        assert_eq!(
            email_errors(register("taylor@example.com").validate().await),
            Vec::<String>::new()
        );
        assert_eq!(
            validation_1::store(Valid(register("taylor@example.com"))).await,
            "Welcome, taylor@example.com!"
        );

        let mut errors = email_errors(
            validation_2::Register {
                email: "not-an-email".into(),
            }
            .validate()
            .await,
        );
        assert_eq!(errors.len(), 1, "bail stops at the first failure: {errors:?}");

        let invite = validation_3::Invite {
            email: "someone@mailinator.com".into(),
            backup_email: None,
        };
        errors = email_errors(invite.validate().await);
        assert_eq!(errors, ["The work email belongs to an unauthorized email provider."]);

        let quote = |email: &str| validation_4::Quote { email: email.into() };
        assert_eq!(
            email_errors(quote("person@competitor.com").validate().await),
            [UNAUTHORIZED]
        );
        assert_eq!(
            email_errors(quote("someone@mailinator.com").validate().await),
            Vec::<String>::new()
        );

        let contact = validation_7::Contact {
            name: "Taylor".into(),
            email: "someone@mailinator.com".into(),
        };
        assert_eq!(email_errors(contact.validate().await), [UNAUTHORIZED]);

        app.post("/flash-register")
            .form([("email", "taylor@example.com")])
            .await
            .assert_redirect();
        app.post("/flash-register")
            .form([("email", "someone@mailinator.com")])
            .await
            .assert_invalid(&["email"]);

        app.post("/subscribe")
            .json(serde_json::json!({ "email": "someone@mailinator.com" }))
            .await
            .assert_invalid(&["email"]);
        app.post("/subscribe")
            .json(serde_json::json!({ "email": "taylor@example.com" }))
            .await
            .assert_ok()
            .assert_see("taylor@example.com");

        crate::validation_6::example().await
    }
}

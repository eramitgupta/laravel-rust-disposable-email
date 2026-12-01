//! The `disposable:stats` command.

mod common;

use common::assert_output;
use erag_disposable::Config;
use laravel::Application;
use laravel::testing::MakesConsoleRequests;

/// A list folder that doesn't exist yet.
fn without_a_list_folder() -> Application {
    common::configure()
        .with_config(|config, _| {
            let section = config.section_mut::<Config>();
            section.blacklist_file = format!("{}/missing", section.blacklist_file);
        })
        .create()
}

#[laravel::test(app = common::create)]
async fn displays_stats_via_the_command(app: Application) {
    let result = app.command("disposable:stats").await;

    result.assert_exit_code(0);
    for label in [
        "Built-in domains",
        "Custom blacklist domains",
        "Total domains",
        "Whitelist domains",
        "Remote sources",
        "Cache enabled",
        "Cache TTL",
        "Block subdomains",
        "Last synced",
    ] {
        assert_output(&result, label);
    }
    assert_output(&result, "3,759");
}

#[laravel::test(app = without_a_list_folder)]
async fn reading_stats_never_creates_the_list_directory(app: Application) {
    let result = app.command("disposable:stats").await;

    result.assert_exit_code(0);
    assert_output(&result, "never");
    assert!(!common::lists().exists());
}

//! The `erag:sync-disposable-email-list` command. The framework's storage writes the list's
//! temporary file and renames it, so those steps aren't faked here.

mod common;

use std::fs;

use common::{
    REMOTE, REMOTE_URL, SYNC, assert_output, fixture_load, synced_list, synced_list_path, temporary_list_files,
};
use erag_disposable::support::ResponseParser;
use laravel::Application;
use laravel::http::client::{self, FakeHandler, Request};
use laravel::testing::{MakesConsoleRequests, TestCommandResult};

/// Run the sync command with the fake remote answering `response`.
async fn sync_with(app: &Application, response: impl Into<FakeHandler>) -> TestCommandResult {
    let _http = client::fake().with(REMOTE, response.into());
    app.command(SYNC).await
}

#[laravel::test(app = common::create)]
async fn updates_the_list_via_the_command(app: Application) {
    let result = sync_with(&app, fixture_load("github_disposable_email.txt")).await;

    result.assert_exit_code(0);
    assert_output(&result, "Sync complete. Synced: 1. Failed: 0.");
}

#[laravel::test(app = common::create)]
async fn appends_only_remote_domains_missing_from_the_local_list(app: Application) {
    fs::write(synced_list_path(), "zeta.test\nlocal-only.test\nalpha.test\n").expect("write list");

    let result = sync_with(&app, "alpha.test\nbeta.test\nzeta.test\ngamma.test").await;

    result.assert_exit_code(0);
    assert_output(&result, "Added 2 new domains");
    assert_eq!(
        synced_list(),
        "zeta.test\nlocal-only.test\nalpha.test\nbeta.test\ngamma.test\n"
    );
}

#[cfg(unix)]
#[laravel::test(app = common::create)]
async fn leaves_the_list_untouched_when_every_remote_domain_already_exists(app: Application) {
    use std::os::unix::fs::MetadataExt;

    let original = synced_list();
    let inode = fs::metadata(synced_list_path()).expect("metadata").ino();

    let result = sync_with(&app, fixture_load("github_disposable_email.txt")).await;

    result.assert_exit_code(0);
    assert_output(&result, "No new domains found");
    assert_output(&result, "Sync complete. Synced: 1. Failed: 0.");
    assert_eq!(synced_list(), original);
    assert_eq!(fs::metadata(synced_list_path()).expect("metadata").ino(), inode);
    assert_eq!(temporary_list_files(), Vec::<String>::new());
}

#[laravel::test(app = common::create)]
async fn compares_remote_domains_with_normalized_local_entries(app: Application) {
    fs::write(synced_list_path(), "Alpha.TEST\nuser@beta.test\n").expect("write list");

    let result = sync_with(&app, "alpha.test\nbeta.test\ngamma.test").await;

    result.assert_exit_code(0);
    assert_output(&result, "Added 1 new domains");
    assert_eq!(synced_list(), "Alpha.TEST\nuser@beta.test\ngamma.test\n");
}

#[laravel::test(app = common::create)]
async fn appends_on_a_new_line_when_the_local_list_has_no_trailing_newline(app: Application) {
    fs::write(synced_list_path(), "alpha.test").expect("write list");

    sync_with(&app, "alpha.test\nbeta.test").await.assert_exit_code(0);

    assert_eq!(synced_list(), "alpha.test\nbeta.test\n");
}

#[laravel::test(app = common::create)]
async fn creates_the_list_from_the_remote_source_on_the_first_sync(app: Application) {
    fs::remove_file(synced_list_path()).expect("remove list");

    let result = sync_with(&app, fixture_load("github_disposable_email.txt")).await;

    result.assert_exit_code(0);
    assert_output(&result, "Added 4 new domains");
    let expected = ResponseParser::parse(&fixture_load("github_disposable_email.txt")).join("\n") + "\n";
    assert_eq!(synced_list(), expected);
}

#[laravel::test(app = common::create)]
async fn adds_a_domain_only_once_when_the_remote_list_repeats_it(app: Application) {
    let result = sync_with(&app, "New.TEST\nnew.test\nuser@new.test\n  new.test  \n").await;

    result.assert_exit_code(0);
    assert_output(&result, "Added 1 new domains");
    assert_eq!(synced_list().matches("new.test").count(), 1);
}

#[laravel::test(app = common::create)]
async fn keeps_the_existing_list_when_the_remote_response_is_unusable(app: Application) {
    let responses: [(&str, FakeHandler); 9] = [
        ("network timeout", client::failed_connection()),
        (
            "server error",
            client::response().status(503).body("Service Unavailable").into(),
        ),
        (
            "not found",
            client::response().status(404).body("404: Not Found").into(),
        ),
        ("empty body", client::response().body("").into()),
        ("whitespace body", client::response().body("\n \r\n\t\n").into()),
        (
            "html error page",
            client::response()
                .body("<!DOCTYPE html>\n<html>\n<body>\nportal.example.com\n</body>\n</html>")
                .into(),
        ),
        (
            "truncated json",
            client::response().body(r#"["mailinator.com", "guerrillamail.c"#).into(),
        ),
        (
            "json error payload",
            client::response()
                .json(serde_json::json!({ "message": "API rate limit exceeded" }))
                .into(),
        ),
        (
            "binary garbage",
            client::response()
                .body(&b"\x00\xFF\xFE\x1F garbage ### not a domain list"[..])
                .into(),
        ),
    ];

    let original = synced_list();
    for (name, response) in responses {
        let result = sync_with(&app, response).await;

        result.assert_exit_code(1);
        assert_output(&result, "Sync complete. Synced: 0. Failed: 1.");
        assert_eq!(synced_list(), original, "{name}");
        assert_eq!(temporary_list_files(), Vec::<String>::new(), "{name}");
    }
}

#[laravel::test(app = common::create)]
async fn never_creates_a_list_from_an_html_page(app: Application) {
    fs::remove_file(synced_list_path()).expect("remove list");

    let result = sync_with(&app, "<html>\n<body>\nportal.example.com\n</body>\n</html>").await;

    result.assert_exit_code(1);
    assert_output(&result, "Received an HTML/XML page instead of a domain list");
    assert!(!synced_list_path().exists());
}

#[laravel::test(app = common::create)]
async fn never_replaces_an_existing_list_it_cannot_read(app: Application) {
    fs::remove_file(synced_list_path()).expect("remove list");
    fs::create_dir(synced_list_path()).expect("create directory");

    let result = sync_with(&app, "new.test").await;

    result.assert_exit_code(1);
    assert_output(&result, "The existing list is not a readable file");
    assert!(synced_list_path().is_dir());
    assert_eq!(temporary_list_files(), Vec::<String>::new());
}

#[cfg(unix)]
#[laravel::test(app = common::create)]
async fn keeps_the_permissions_of_the_existing_list(app: Application) {
    use std::os::unix::fs::PermissionsExt;

    fs::set_permissions(synced_list_path(), fs::Permissions::from_mode(0o640)).expect("chmod");

    sync_with(&app, "new.test").await.assert_exit_code(0);

    let mode = fs::metadata(synced_list_path()).expect("metadata").permissions().mode();
    assert_eq!(mode & 0o777, 0o640);
}

#[laravel::test(app = common::create)]
async fn waits_for_a_concurrent_sync_and_never_writes_while_it_holds_the_lock(app: Application) {
    let original = synced_list();
    let lock_path = synced_list_path().with_added_extension("lock");

    let lock = fs::File::create(&lock_path).expect("lock file");
    lock.lock().expect("lock");
    let result = sync_with(&app, "new.test").await;
    drop(lock);

    result.assert_exit_code(1);
    assert_output(&result, "Another sync is currently updating this list");
    assert_eq!(synced_list(), original);

    let result = sync_with(&app, "new.test").await;

    result.assert_exit_code(0);
    assert_output(&result, "Added 1 new domains");
    let lock = fs::File::create(&lock_path).expect("lock file");
    assert!(lock.try_lock().is_ok());
}

#[laravel::test(app = common::create)]
async fn keeps_domains_another_sync_wrote_while_the_remote_list_was_downloading(app: Application) {
    let original = synced_list();
    let path = synced_list_path();

    let result = sync_with(&app, move |_: &Request| {
        let mut list = fs::read_to_string(&path).expect("list");
        list.push_str("concurrent.test\n");
        fs::write(&path, list).expect("write list");

        "concurrent.test\nremote.test"
    })
    .await;

    result.assert_exit_code(0);
    assert_output(&result, "Added 1 new domains");
    assert_eq!(synced_list(), format!("{original}concurrent.test\nremote.test\n"));
}

#[laravel::test(app = common::create)]
async fn preserves_local_domains_the_remote_source_no_longer_lists(app: Application) {
    let local_list = "# kept as written\nremoved-upstream.test\nManual.Entry.test\n";
    fs::write(synced_list_path(), local_list).expect("write list");

    sync_with(&app, "remote.test").await.assert_exit_code(0);

    assert_eq!(synced_list(), format!("{local_list}remote.test\n"));
}

#[laravel::test(app = common::create)]
async fn the_request_goes_to_the_configured_remote_url(app: Application) {
    let http = client::fake().with(REMOTE, "new.test");
    app.command(SYNC).await.assert_exit_code(0);
    http.assert_sent(|request| request.url() == REMOTE_URL);
}

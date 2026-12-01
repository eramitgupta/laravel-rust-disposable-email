---
title: Testing
weight: 9
---

# Testing

- [Introduction](#introduction)
- [Testing a form](#testing-a-form)
- [Testing a JSON endpoint](#testing-a-json-endpoint)
- [Testing with a whitelist](#testing-with-a-whitelist)
- [Testing the cache](#testing-the-cache)
- [Testing the sync command](#testing-the-sync-command)
    - [Faking the remote list](#faking-the-remote-list)
    - [Keeping list files out of your storage](#keeping-list-files-out-of-your-storage)
- [Testing the package itself](#testing-the-package-itself)

## Introduction

Test the routes that use the rule like any other validation, with the framework's test client and `#[laravel::test]`. These examples assume an application created with `laravel new`, whose `src/testing.rs` provides the test application, with a `POST /register` route that validates `email` with `disposable_email()`.

## Testing a form

A browser form that fails redirects back with the errors. `assert_invalid` checks which fields have errors, and `assert_invalid_messages` checks part of a message:

```rust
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
```

## Testing a JSON endpoint

A JSON request gets a `422` with the errors:

```rust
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
```

## Testing with a whitelist

Set package variables for one test with an application factory of its own:

```rust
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
```

## Testing the cache

With caching on, test expiry with the `memory` store and the framework's time travel, instead of sleeping. `app.travel(...)` moves the application's clock, and the memory store follows it:

```rust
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
            ("DISPOSABLE_EMAIL_BLACKLIST_FILE", lists.path().to_str().unwrap_or_default()),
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
```

## Testing the sync command

### Faking the remote list

The sync command downloads with the framework's HTTP client, so its fake answers the request. Keep the fake in a variable: dropping it ends the fake.

```rust
use erag_disposable::Disposable;
use laravel::http::client;
use laravel::testing::prelude::*;

#[laravel::test]
async fn synced_domains_are_blocked() -> laravel::Result<()> {
    let lists = tempfile::tempdir()?;
    let app = app::testing::configure()
        .with_envs([("DISPOSABLE_EMAIL_BLACKLIST_FILE", lists.path().to_str().unwrap_or_default())])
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
```

### Keeping list files out of your storage

The package reads and writes its list files in the [list folder](configuration.md#what-each-setting-does) through a disk it builds from `blacklist_file`, not through one of your application's named disks. The framework's `storage::fake("local")` replaces a named disk, so it doesn't redirect these files. Point `DISPOSABLE_EMAIL_BLACKLIST_FILE` at a temporary folder instead, as the example above does with the `tempfile` crate, and the test never touches `storage/app/blacklist_file`.

## Testing the package itself

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-targets --all-features
cargo test --locked --doc --all-features
cargo publish --dry-run --locked
```

`tests/common/mod.rs` builds the test application with `configure()` and `create()`, as the framework's [package guide](https://laravel.com/rust/docs/packages) describes. Each test application gets its own temporary list folder, holding the fixture lists from `tests/fixtures/`, so the tests never write to the package's own `storage/`.

The guides show only code you paste into your own files. `build.rs` extracts every Rust example from `docs/`, and `tests/doc_examples.rs` compiles each one inside the files an application already has, such as `src/testing.rs`. The examples on this page run there as real tests.

---

[← Previous: Custom lists](custom-lists.md) · [Next: Troubleshooting →](troubleshooting.md)

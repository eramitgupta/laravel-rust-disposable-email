---
title: Installation
weight: 2
---

# Installation

- [Requirements](#requirements)
- [Adding the dependency](#adding-the-dependency)
- [Registering the service provider](#registering-the-service-provider)
- [Syncing the domain list](#syncing-the-domain-list)
- [Scheduling the sync](#scheduling-the-sync)

## Requirements

- Rust 1.99 or newer.
- A Laravel for Rust application on `laravel-rust` 0.1.
- A database for the cache and sessions, as in any Laravel for Rust application. Without Postgres, use SQLite: see [troubleshooting](troubleshooting.md#running-locally-with-sqlite-instead-of-postgres).

## Adding the dependency

```sh
cargo add laravel-rust-disposable-email
```

This adds the crate to `Cargo.toml`:

```toml
[dependencies]
laravel-rust-disposable-email = "0.1"
```

To use a local copy of the package instead, such as a clone next to your application, give `cargo add` its path:

```sh
cargo add --path ../laravel-rust-disposable-email
```

The library is imported as `erag_disposable`.

## Registering the service provider

Add the provider in your application's `Application::configure()`, in `src/app.rs`:

```rust
use laravel::Application;
use laravel::foundation::ApplicationBuilder;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers.add(erag_disposable::DisposableEmailServiceProvider);
        })
}
```

The provider reads the `DISPOSABLE_EMAIL_*` variables into the package's [configuration](configuration.md) and registers the `erag:sync-disposable-email-list` and `disposable:stats` [commands](commands.md).

The package works with zero configuration, and there's no install command. Change settings with [environment variables](configuration.md#environment-variables), or [copy the package's config file](configuration.md#customizing-with-a-config-file) into `src/config/`.

## Syncing the domain list

The built-in list works right away. Download the maintained list, which grows every day:

```sh
laravel erag:sync-disposable-email-list
```

The first run creates `storage/app/blacklist_file/disposable_email.txt`. Check the result with `laravel disposable:stats`.

## Scheduling the sync

Keep the list current with the framework's scheduler. Add the command to the schedule in `src/console/mod.rs`:

```rust
use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("erag:sync-disposable-email-list").daily();
}
```

In production, run the application's `schedule:run` command every minute, as the framework's scheduling guide describes. Locally, `laravel schedule:work` runs it for you.

[Scheduling the sync](scheduling.md) covers the server's cron line, testing the schedule locally, and options such as a custom time, overlap protection and output logs.

---

[← Previous: Introduction](introduction.md) · [Next: Configuration →](configuration.md)

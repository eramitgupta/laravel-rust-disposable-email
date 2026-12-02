# Laravel Disposable Email for Rust

**Keep fake signups out of your [Laravel for Rust](https://laravel.com/rust) application.**

[![CI](https://img.shields.io/github/actions/workflow/status/eramitgupta/laravel-rust-disposable-email/ci.yml?branch=main&label=CI)](https://github.com/eramitgupta/laravel-rust-disposable-email/actions/workflows/ci.yml)
[![Crates.io](https://img.shields.io/crates/v/laravel-rust-disposable-email)](https://crates.io/crates/laravel-rust-disposable-email)
[![docs.rs](https://img.shields.io/docsrs/laravel-rust-disposable-email)](https://docs.rs/laravel-rust-disposable-email)
[![Rust 1.99+](https://img.shields.io/crates/msrv/laravel-rust-disposable-email)](https://github.com/eramitgupta/laravel-rust-disposable-email/blob/main/Cargo.toml)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](https://github.com/eramitgupta/laravel-rust-disposable-email/blob/main/LICENSE.md)

Detect and block temporary, disposable and throwaway email addresses. The crate ships with 3,759 known disposable domains and syncs about 149,000 more from the daily [Disposable Email Blocklist](https://github.com/eramitgupta/disposable-email). Every check runs on your server against local lists: no external API, no API key.

**[Documentation](https://erag.in/laravel-rust-disposable-email/)** · [crates.io](https://crates.io/crates/laravel-rust-disposable-email) · [docs.rs](https://docs.rs/laravel-rust-disposable-email) · [Changelog](https://github.com/eramitgupta/laravel-rust-disposable-email/blob/main/CHANGELOG.md)

## Features

- **One validation rule.** Add `disposable_email()` to `#[validate(...)]`, next to `required` and `email`.
- **Checks in code.** `Disposable::email()`, `Disposable::domain()` and `Disposable::check()` work in handlers, jobs and commands.
- **Works right away.** The built-in list of 3,759 domains needs no download.
- **A maintained list.** One command syncs the daily blocklist. Only new domains are added, and a failed download never touches your file.
- **Your own lists.** A whitelist, custom blacklist files, subdomain blocking and rules with their own domains.
- **Fast repeated checks** through your application's cache store.
- **Zero configuration,** with `DISPOSABLE_EMAIL_*` variables and a config file for when you need them.

## Requirements

- Rust 1.99 or newer
- A Laravel for Rust application on `laravel-rust` 0.1

## Installation

**1. Add the crate.** The library is imported as `erag_disposable`.

```sh
cargo add laravel-rust-disposable-email
```

**2. Register the service provider** in `src/app.rs`. It reads the settings and registers the commands.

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

**3. Sync the domain list.** The built-in list works without it; the sync adds the maintained list.

```sh
laravel erag:sync-disposable-email-list
```

## Usage

### Validating input

Add the `disposable_email()` rule to your input:

```rust
use erag_disposable::disposable_email;
use laravel::prelude::*;

#[laravel::input]
#[validate(anyone)]
pub struct Register {
    #[transform(lowercase)]
    #[validate(bail, required, email, disposable_email())]
    pub email: String,
}

pub async fn store(Valid(input): Valid<Register>) -> String {
    format!("Welcome, {}!", input.email)
}
```

A disposable address never reaches the handler: the user gets `The email belongs to an unauthorized email provider.`

### Checking in code

The `Disposable` facade answers outside validation. The checks are `async` because the lists come from storage and the cache:

```rust
use erag_disposable::Disposable;

/// Flags an address for review instead of rejecting it.
pub async fn needs_review(email: &str) -> laravel::Result<bool> {
    let result = Disposable::check(email).await?;

    // someone@inbox.mailinator.com matches mailinator.com, from the built-in list.
    println!("{:?} {:?}", result.matched_domain(), result.source());

    Ok(result.disposable())
}
```

### Keeping the list current

The blocklist grows every day. Schedule the sync with the framework's task scheduler, for example `schedule.command("erag:sync-disposable-email-list").daily()` in `src/console/mod.rs`. See [Scheduling the sync](https://erag.in/laravel-rust-disposable-email/scheduling.html).

## How a check works

1. The address is trimmed and lowercased, and the domain is taken from after the first `@`.
2. A domain on the whitelist always passes.
3. The domain is looked up in the built-in list, then in every `.txt` file in your list folder, synced lists included.
4. With subdomain blocking on, `inbox.mailinator.com` fails because `mailinator.com` is listed.

## Configuration

The package works with zero configuration. Change only what you need with environment variables:

```ini
DISPOSABLE_EMAIL_SYNC_TIMEOUT=60
DISPOSABLE_EMAIL_BLOCK_SUBDOMAINS=true
DISPOSABLE_EMAIL_CACHE_ENABLED=true
DISPOSABLE_EMAIL_CACHE_TTL=3600
```

Or [copy the config file](https://erag.in/laravel-rust-disposable-email/configuration.html#customizing-with-a-config-file) from `stubs/disposable_email.rs` into `src/config/`. Every setting is listed in the [configuration guide](https://erag.in/laravel-rust-disposable-email/configuration.html).

## Commands

| Command | What it does |
| --- | --- |
| `laravel erag:sync-disposable-email-list` | Downloads the configured remote lists and adds the new domains to your local file. |
| `laravel disposable:stats` | Shows the domain counts, the settings and when the list was last synced. |

## Documentation

The full documentation is at **[erag.in/laravel-rust-disposable-email](https://erag.in/laravel-rust-disposable-email/)**:

| Getting started | Usage | Help |
| --- | --- | --- |
| [Introduction](https://erag.in/laravel-rust-disposable-email/introduction.html) | [Validation](https://erag.in/laravel-rust-disposable-email/validation.html) | [Testing](https://erag.in/laravel-rust-disposable-email/testing.html) |
| [Installation](https://erag.in/laravel-rust-disposable-email/installation.html) | [Checking emails in code](https://erag.in/laravel-rust-disposable-email/checking-in-code.html) | [Troubleshooting](https://erag.in/laravel-rust-disposable-email/troubleshooting.html) |
| [Configuration](https://erag.in/laravel-rust-disposable-email/configuration.html) | [Commands](https://erag.in/laravel-rust-disposable-email/commands.html) | |
| | [Custom lists](https://erag.in/laravel-rust-disposable-email/custom-lists.html) | |
| | [Scheduling the sync](https://erag.in/laravel-rust-disposable-email/scheduling.html) | |

## Changelog

Please see [CHANGELOG](https://github.com/eramitgupta/laravel-rust-disposable-email/blob/main/CHANGELOG.md) for what has changed recently.

## Contributing

Please see [CONTRIBUTING](https://github.com/eramitgupta/laravel-rust-disposable-email/blob/main/CONTRIBUTING.md). Missing or wrong domains belong in the [blocklist repository](https://github.com/eramitgupta/disposable-email).

## Security vulnerabilities

Please review [the security policy](https://github.com/eramitgupta/laravel-rust-disposable-email/blob/main/SECURITY.md) on how to report security vulnerabilities.

## Credits

- [Er Amiit Gupta](https://github.com/eramitgupta)
- [All Contributors](https://github.com/eramitgupta/laravel-rust-disposable-email/graphs/contributors)

## License

The MIT License (MIT). Please see [License File](https://github.com/eramitgupta/laravel-rust-disposable-email/blob/main/LICENSE.md) for more information.

---

**Building a Laravel application?** [Laravel Disposable Email](https://github.com/eramitgupta/laravel-disposable-email) brings the same protection to Laravel. Read its documentation at [erag.in/laravel-disposable-email](https://erag.in/laravel-disposable-email/).

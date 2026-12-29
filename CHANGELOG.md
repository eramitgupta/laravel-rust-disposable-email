# Changelog

All notable changes to `laravel-rust-disposable-email` will be documented in this file.

## Unreleased

## 0.7.0 - 2026-12-29

### Changed

- **Breaking:** requires Laravel for Rust 0.7 (`laravel-rust` 0.7). Applications still on `laravel-rust` 0.4 keep using 0.4.0. The package's API, configuration and behaviour are unchanged: none of the breaking changes in 0.5, 0.6 and 0.7 touch the APIs it uses.

### Upgrading

1. Upgrade your application to `laravel-rust` 0.7 first, with the [Laravel for Rust upgrade guide](https://github.com/laravel/rust-framework/blob/0.x/docs/upgrade.md).
2. Change the package's version in `Cargo.toml` to `"0.7"`, or run `cargo add laravel-rust-disposable-email@0.7`. No code, configuration or list file changes are needed.

## 0.4.0 - 2026-12-17

### Changed

- Version 0.4 requires Laravel for Rust 0.4. The disposable email rule now reads input through the framework's `InputValue` accessors and keeps the same validation behaviour. Applications on Laravel for Rust 0.3 should stay on the 0.3 release of this package.

### Upgrading

1. Follow the [Laravel for Rust upgrade guide](https://github.com/laravel/rust-framework/blob/0.x/docs/upgrade.md) to update your application to `laravel-rust` 0.4.
2. Run `cargo add laravel-rust-disposable-email@0.4`. Your existing configuration and domain lists continue to work.

## 0.3.0 - 2026-12-10

### Changed

- **Breaking:** requires Laravel for Rust 0.3 (`laravel-rust` 0.3). Applications still on `laravel-rust` 0.2 keep using 0.2.0. The package's API, configuration and behaviour are unchanged: it uses neither the database API nor the CSRF response that 0.3 changed.

### Upgrading

1. Upgrade your application to `laravel-rust` 0.3 first, with the [Laravel for Rust upgrade guide](https://github.com/laravel/rust-framework/blob/0.x/docs/upgrade.md).
2. Change the package's version in `Cargo.toml` to `"0.3"`, or run `cargo add laravel-rust-disposable-email@0.3`. No code, configuration or list file changes are needed.

## 0.2.0 - 2026-12-06

### Changed

- **Breaking:** requires Laravel for Rust 0.2 (`laravel-rust` 0.2). Applications still on `laravel-rust` 0.1 keep using 0.1.1. The package's API, configuration and behaviour are unchanged: it doesn't use `laravel::db::migrations!`, the one API that 0.2 changed.

### Upgrading

1. Upgrade your application to `laravel-rust` 0.2 first, with the [Laravel for Rust upgrade guide](https://github.com/laravel/rust-framework/blob/0.x/docs/upgrade.md).
2. Change the package's version in `Cargo.toml` to `"0.2"`, or run `cargo add laravel-rust-disposable-email@0.2`. No code, configuration or list file changes are needed.

### Documentation

- The documentation link on crates.io now points to [erag.in/laravel-rust-disposable-email](https://erag.in/laravel-rust-disposable-email/), and the README no longer links to docs.rs.

## 0.1.1 - 2026-12-03

### Documentation

- The documentation moved to [erag.in/laravel-rust-disposable-email](https://erag.in/laravel-rust-disposable-email/). The `docs/` folder and `build.rs` left the repository and the crate, and `tests/guide_examples.rs` now runs the guides' code examples. No code changes.
- A new README: features, requirements, the three installation steps, checking emails in code, how a check works, configuration, the commands and a link to Laravel Disposable Email.

## 0.1.0 - 2026-12-01

### Added

- Port of [`erag/laravel-disposable-email`](https://github.com/eramitgupta/laravel-disposable-email) to Laravel for Rust (`laravel-rust` 0.1), with the PHP package's layout: `Checker`, `Domain`, `Matcher`, `ResponseParser`, `SourceMap`, `Email`, `Cache`, `Stats`, `UrlList`, `DisposableEmailResult`, `DisposableEmailRule` and the `Disposable` facade.
- The PHP package's built-in list of 3,759 domains, with list files in storage merged on top.
- `disposable_email()` for `#[validate(...)]`, with the PHP messages and check order, and `DisposableEmailRule::only([...])`.
- `Config`, a framework config section read from `DISPOSABLE_EMAIL_*` variables, and `DisposableEmailServiceProvider`.
- `erag:sync-disposable-email-list`, with the PHP safeguards: validation before writing, append-only merge, atomic writes through the framework's storage, kept permissions and a lock file.
- `disposable:stats`.
- Caching through the application's cache store with `cache::remember`. `cache_ttl` is a `Duration`; `DISPOSABLE_EMAIL_CACHE_TTL` stays in seconds.
- `stubs/disposable_email.rs`, a copy-paste config file with every key, replacing PHP's `vendor:publish`. A test keeps it in step with `Config` and the configuration guide.

### Changed from the PHP package

- Validation modes (`rfc`, `strict`, `dns`, `spoof`, `filter`, `filter_unicode`) aren't available; use the framework's `email` rule.
- The rule is used as `disposable_email()`, because Laravel for Rust has no string rule registry.
- Runtime checks are `async` and return `laravel::Result`.
- A `DISPOSABLE_EMAIL_SYNC_TIMEOUT` that isn't a number stops the application at startup, like every framework variable. `0` or a negative value still means 30.

### Not yet ported

- The `@disposableEmail` Blade directive, the Laravel Boost skill and `erag:install-disposable-email`.

# Changelog

All notable changes to `laravel-rust-disposable-email` will be documented in this file.

## Unreleased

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

# Laravel Disposable Email for Rust

[![CI](https://img.shields.io/github/actions/workflow/status/eramitgupta/laravel-rust-disposable-email/ci.yml?branch=main&label=CI)](https://github.com/eramitgupta/laravel-rust-disposable-email/actions/workflows/ci.yml)
[![Crates.io](https://img.shields.io/crates/v/laravel-rust-disposable-email)](https://crates.io/crates/laravel-rust-disposable-email)
[![docs.rs](https://img.shields.io/docsrs/laravel-rust-disposable-email)](https://docs.rs/laravel-rust-disposable-email)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](https://github.com/eramitgupta/laravel-rust-disposable-email/blob/main/LICENSE.md)

Detect and block temporary, disposable and throwaway email addresses in [Laravel for Rust](https://laravel.com/rust) applications. It has a built-in list of disposable domains and a command that syncs about 149,000 more from the daily [Disposable Email Blocklist](https://github.com/eramitgupta/disposable-email). Checks run locally, with no external API.

## Installation

```sh
cargo add laravel-rust-disposable-email
```

Register the service provider in `src/app.rs`:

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

Then download the maintained list:

```sh
laravel erag:sync-disposable-email-list
```

The package works with zero configuration. Change settings with [`DISPOSABLE_EMAIL_*` variables](https://erag.in/laravel-rust-disposable-email/configuration.html#environment-variables), or [copy the config file](https://erag.in/laravel-rust-disposable-email/configuration.html#customizing-with-a-config-file) from `stubs/disposable_email.rs` into `src/config/`.

## Usage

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

## Documentation

The full documentation is at [erag.in/laravel-rust-disposable-email](https://erag.in/laravel-rust-disposable-email/):

1. [Introduction](https://erag.in/laravel-rust-disposable-email/introduction.html)
2. [Installation](https://erag.in/laravel-rust-disposable-email/installation.html)
3. [Configuration](https://erag.in/laravel-rust-disposable-email/configuration.html)
4. [Validation](https://erag.in/laravel-rust-disposable-email/validation.html)
5. [Checking emails in code](https://erag.in/laravel-rust-disposable-email/checking-in-code.html)
6. [Commands](https://erag.in/laravel-rust-disposable-email/commands.html)
7. [Scheduling the sync](https://erag.in/laravel-rust-disposable-email/scheduling.html)
8. [Custom lists](https://erag.in/laravel-rust-disposable-email/custom-lists.html)
9. [Testing](https://erag.in/laravel-rust-disposable-email/testing.html)
10. [Troubleshooting](https://erag.in/laravel-rust-disposable-email/troubleshooting.html)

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

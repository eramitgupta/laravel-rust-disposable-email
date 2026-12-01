# Laravel Disposable Email for Rust

[![CI](https://img.shields.io/github/actions/workflow/status/eramitgupta/laravel-rust-disposable-email/ci.yml?branch=main&label=CI)](https://github.com/eramitgupta/laravel-rust-disposable-email/actions/workflows/ci.yml)
[![Crates.io](https://img.shields.io/crates/v/laravel-rust-disposable-email)](https://crates.io/crates/laravel-rust-disposable-email)
[![docs.rs](https://img.shields.io/docsrs/laravel-rust-disposable-email)](https://docs.rs/laravel-rust-disposable-email)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE.md)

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

The package works with zero configuration. Change settings with [`DISPOSABLE_EMAIL_*` variables](docs/configuration.md#environment-variables), or [copy the config file](docs/configuration.md#customizing-with-a-config-file) from `stubs/disposable_email.rs` into `src/config/`.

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

1. [Introduction](docs/introduction.md)
2. [Installation](docs/installation.md)
3. [Configuration](docs/configuration.md)
4. [Validation](docs/validation.md)
5. [Checking emails in code](docs/checking-in-code.md)
6. [Commands](docs/commands.md)
7. [Scheduling the sync](docs/scheduling.md)
8. [Custom lists](docs/custom-lists.md)
9. [Testing](docs/testing.md)
10. [Troubleshooting](docs/troubleshooting.md)

## Changelog

Please see [CHANGELOG](CHANGELOG.md) for what has changed recently.

## Contributing

Please see [CONTRIBUTING](CONTRIBUTING.md). Missing or wrong domains belong in the [blocklist repository](https://github.com/eramitgupta/disposable-email).

## Security vulnerabilities

Please review [the security policy](SECURITY.md) on how to report security vulnerabilities.

## Credits

- [Er Amiit Gupta](https://github.com/eramitgupta)
- [All Contributors](https://github.com/eramitgupta/laravel-rust-disposable-email/graphs/contributors)

## License

The MIT License (MIT). Please see [License File](LICENSE.md) for more information.

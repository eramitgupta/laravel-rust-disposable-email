# Contributing

Thanks for your interest in contributing to **Laravel Disposable Email for Rust**! Contributions of all sizes are welcome: bug reports, documentation fixes, tests and code.

Missing or wrongly listed domains belong in the [Disposable Email Blocklist](https://github.com/eramitgupta/disposable-email), which this crate embeds and syncs from.

## Local development

1. Fork the repository and clone your fork:

   ```sh
   git clone https://github.com/YOUR_USERNAME/laravel-rust-disposable-email.git
   cd laravel-rust-disposable-email
   ```

2. Install the stable Rust toolchain. `rust-toolchain.toml` selects it, with `rustfmt` and `clippy`.

3. Make your change, then run the checks in [docs/testing.md](docs/testing.md). CI runs the same commands.

## Pull request guidelines

- Keep changes focused on one issue or improvement.
- Add a regression test for a bug fix, and tests for new behavior.
- Keep the PHP package's behavior unless the change is a deliberate, documented difference.
- Update the README and `docs/` when you change the public API. Show only code a reader pastes, with no hidden `#` lines: `tests/doc_examples.rs` compiles every Rust example in `docs/`, and rustdoc tests the README's. A word after `rust` on the opening fence, such as `async`, picks the wrapper; `build.rs` lists them.
- Add an entry to `CHANGELOG.md` under "Unreleased".
- Follow the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/). Public types implement `Debug`, and expected failures return errors instead of panicking.
- Keep `Cargo.lock` committed so CI is reproducible.

## Updating the built-in list

`src/support/email_domains.rs` is a copy of the PHP package's `Email::domains()` array. Keep it in step with the PHP package rather than editing it by hand; the maintained remote list reaches applications through the sync command.

## Reporting bugs

Include the crate version, your Rust version (`rustc --version --verbose`), what you expected, what happened, and a minimal example.

## Code of conduct

Please follow the [Code of Conduct](CODE_OF_CONDUCT.md).

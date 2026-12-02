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

3. Make your change, then run the checks. CI runs the same commands:

   ```sh
   cargo fmt --all -- --check
   cargo clippy --locked --all-targets --all-features -- -D warnings
   cargo test --locked --all-targets --all-features
   cargo test --locked --doc --all-features
   cargo publish --dry-run --locked
   ```

## Pull request guidelines

- Keep changes focused on one issue or improvement.
- Add a regression test for a bug fix, and tests for new behavior.
- Keep the PHP package's behavior unless the change is a deliberate, documented difference.
- Update the README when you change the public API. Its code runs as doctests, so show only code a reader pastes, with no hidden `#` lines.
- Add an entry to `CHANGELOG.md` under "Unreleased".
- Follow the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/). Public types implement `Debug`, and expected failures return errors instead of panicking.
- Keep `Cargo.lock` committed so CI is reproducible.

## Documentation

The guides live on the website, at [erag.in/laravel-rust-disposable-email](https://erag.in/laravel-rust-disposable-email/), in the `laravel-rust-disposable-email` folder of the [erag.in repository](https://github.com/eramitgupta/erag). This repository has no `docs/` folder.

- A change to the configuration, the validation rule, the commands or the public API needs a matching update to the guides in the erag.in repository. Open that pull request alongside this one.
- `tests/guide_examples.rs` holds every code example from the guides and runs them. When you change an example on the website, change it there too, and the other way round.

## Updating the built-in list

`src/support/email_domains.rs` is a copy of the PHP package's `Email::domains()` array. Keep it in step with the PHP package rather than editing it by hand; the maintained remote list reaches applications through the sync command.

## Releasing

Releases are published to crates.io by `.github/workflows/publish.yml` with [Trusted Publishing](https://crates.io/docs/trusted-publishing), so the repository needs no crates.io token.

1. Bump `version` in `Cargo.toml`, for example to `0.1.1`, and run `cargo check` so `Cargo.lock` picks up the new version.
2. Update `CHANGELOG.md`: rename "Unreleased" to the new version and date, such as `## 0.1.1 - 2026-12-15`, and start a new empty "Unreleased" section above it.
3. Commit and push to `main`:

   ```sh
   git commit -am "Release v0.1.1"
   git push origin main
   ```

4. Push a tag that matches the version, with a `v` in front:

   ```sh
   git tag v0.1.1
   git push origin v0.1.1
   ```

The tag starts the workflow. It checks that the tag matches the version in `Cargo.toml`, runs the same checks as CI, then publishes. A tag that doesn't match the version fails before anything is published.

### One-time setup

Trusted Publishing only works for a crate that already exists on crates.io:

1. Publish the first version by hand with a crates.io API token: `cargo login`, then `cargo publish --locked`.
2. On crates.io, open the crate's **Settings → Trusted Publishing**, choose **Add**, then **GitHub**, and enter the repository owner `eramitgupta`, the repository name `laravel-rust-disposable-email` and the workflow filename `publish.yml`.

Every later release then follows the steps above.

## Reporting bugs

Include the crate version, your Rust version (`rustc --version --verbose`), what you expected, what happened, and a minimal example.

## Code of conduct

Please follow the [Code of Conduct](CODE_OF_CONDUCT.md).

---
title: Configuration
weight: 3
---

# Configuration

- [Introduction](#introduction)
- [Changing settings in code](#changing-settings-in-code)
- [Environment variables](#environment-variables)
    - [Lists](#lists)
    - [What each setting does](#what-each-setting-does)
- [Customizing with a config file](#customizing-with-a-config-file)
    - [Step 1: Create the config file](#step-1-create-the-config-file)
    - [Step 2: Declare the module](#step-2-declare-the-module)
    - [Step 3: Load the config file](#step-3-load-the-config-file)
    - [Step 4: Change what you need](#step-4-change-what-you-need)
    - [Step 5: Check that it worked](#step-5-check-that-it-worked)
    - [Changing only one setting](#changing-only-one-setting)
    - [Common mistakes](#common-mistakes)
- [Caching](#caching)
    - [Choosing a cache store](#choosing-a-cache-store)
- [Which one should I use](#which-one-should-i-use)
- [Reading the configuration](#reading-the-configuration)
- [Configuration in tests](#configuration-in-tests)

## Introduction

The package works with zero configuration: register the [service provider](installation.md#registering-the-service-provider) and every setting has its default.

The settings live in `erag_disposable::Config`, a config section like the framework's own. There are three ways to change them, from the simplest:

1. **In code**: change a setting with `section_mut` inside `with_config`, in `src/app.rs`.
2. **Environment variables**: set `DISPOSABLE_EMAIL_*` variables in `.env`.
3. **A config file**, the advanced way: copy the package's whole config file into `src/config/` and change it there.

There's no install command: the config file is one Rust file you copy.

## Changing settings in code

To change a setting, take the package's section with `section_mut` inside `with_config`, in `src/app.rs`, and set the fields you need:

```rust
use erag_disposable::Config;
use laravel::Application;
use laravel::foundation::ApplicationBuilder;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers.add(erag_disposable::DisposableEmailServiceProvider);
        })
        .with_config(|config, _| {
            let disposable = config.section_mut::<Config>();
            disposable.block_subdomains = false;
            disposable.whitelist.push("partner.com".into());
        })
}
```

The framework runs `with_config` after the service provider has read the [environment variables](#environment-variables), so the settings you don't touch keep their `.env` values and defaults, and the ones you set win over `.env`. [What each setting does](#what-each-setting-does) lists every field.

## Environment variables

The service provider reads these variables when the application starts. Every one is optional:

| Key | Variable | Type | Default |
| --- | --- | --- | --- |
| `blacklist_file` | `DISPOSABLE_EMAIL_BLACKLIST_FILE` | path | `storage/app/blacklist_file` |
| `remote_url` | `DISPOSABLE_EMAIL_REMOTE_URL` | comma-separated URLs | the daily blocklist |
| `sync_timeout` | `DISPOSABLE_EMAIL_SYNC_TIMEOUT` | whole seconds | `30` |
| `whitelist` | `DISPOSABLE_EMAIL_WHITELIST` | comma-separated domains | empty |
| `block_subdomains` | `DISPOSABLE_EMAIL_BLOCK_SUBDOMAINS` | boolean | `true` |
| `cache_enabled` | `DISPOSABLE_EMAIL_CACHE_ENABLED` | boolean | `false` |
| `cache_ttl` | `DISPOSABLE_EMAIL_CACHE_TTL` | whole seconds | `60` |

For example, in `.env`:

```ini
DISPOSABLE_EMAIL_SYNC_TIMEOUT=60
DISPOSABLE_EMAIL_BLOCK_SUBDOMAINS=true
DISPOSABLE_EMAIL_CACHE_ENABLED=true
DISPOSABLE_EMAIL_CACHE_TTL=3600
```

Booleans accept `true`, `false`, `1`, `0`, `yes`, `no`, `on` and `off`. A value that doesn't parse, such as `DISPOSABLE_EMAIL_CACHE_TTL=soon`, stops the application at startup with an error that names the variable, as every framework setting does.

### Lists

`remote_url` and `whitelist` are comma-separated. Spaces around each item and empty items are ignored:

```ini
DISPOSABLE_EMAIL_REMOTE_URL=https://raw.githubusercontent.com/eramitgupta/disposable-email/main/disposable_email.txt,https://example.com/extra-domains.txt
DISPOSABLE_EMAIL_WHITELIST=partner.com, staging.partner.com
```

Setting `DISPOSABLE_EMAIL_REMOTE_URL` replaces the default list, so include the daily blocklist's URL if you still want it. It's also available as `erag_disposable::DEFAULT_REMOTE_URL`.

### What each setting does

- `blacklist_file`: the folder of `.txt` domain lists, relative to the application's base path. The sync command writes there, and you can add your own files. See [custom lists](custom-lists.md#custom-blacklist-files).
- `remote_url`: the lists the [sync command](commands.md#syncing-the-domain-list) downloads, as plain text with one domain per line, or JSON. Invalid URLs are skipped.
- `sync_timeout`: how long the sync command waits for each request. `0` or a negative value means 30.
- `whitelist`: domains that always pass. See [the whitelist](custom-lists.md#the-whitelist).
- `block_subdomains`: whether a listed domain also blocks its subdomains. See [subdomain blocking](custom-lists.md#subdomain-blocking).
- `cache_enabled` and `cache_ttl`: keep the merged domain list in the application's cache. `cache_ttl` is a `Duration`; the variable is in seconds. See [caching](#caching).

## Customizing with a config file

To see and change every setting in one place, copy the package's whole config file into your application. Most applications don't need this: [changing settings in code](#changing-settings-in-code) is shorter. It takes five steps.

### Step 1: Create the config file

Create a new file at **`src/config/disposable_email.rs`** and paste this into it. It's the package's `stubs/disposable_email.rs`, with every setting written out:

```rust
use std::time::Duration;

use erag_disposable::{Config, DEFAULT_REMOTE_URL};
use laravel::config::Env;

pub fn disposable_email(env: &Env) -> Config {
    Config {
        // Local Domain Blacklist File: the folder of `.txt` domain lists. You can update it
        // manually or with the `erag:sync-disposable-email-list` command.
        blacklist_file: env
            .get("DISPOSABLE_EMAIL_BLACKLIST_FILE")
            .unwrap_or_else(|| "storage/app/blacklist_file".to_owned()),

        // Remote Source URL: the domain lists the sync command downloads.
        remote_url: env
            .get::<String>("DISPOSABLE_EMAIL_REMOTE_URL")
            .map_or_else(|| vec![DEFAULT_REMOTE_URL.to_owned()], |urls| list(&urls)),

        // Sync Request Timeout: how long, in seconds, the sync command waits for each request.
        sync_timeout: env.get("DISPOSABLE_EMAIL_SYNC_TIMEOUT").unwrap_or(30),

        // Allowed Domains: domains that always pass, even when a domain list has them.
        whitelist: env
            .get::<String>("DISPOSABLE_EMAIL_WHITELIST")
            .map_or_else(Vec::new, |domains| list(&domains)),

        // Block Subdomains: a blocked parent domain also blocks its subdomains, so
        // "mail.tempmail.com" is blocked when "tempmail.com" is listed.
        block_subdomains: env.get("DISPOSABLE_EMAIL_BLOCK_SUBDOMAINS").unwrap_or(true),

        // Enable or Disable Caching of the domain list.
        cache_enabled: env.get("DISPOSABLE_EMAIL_CACHE_ENABLED").unwrap_or(false),

        // Cache Time To Live: how long the domain list stays cached. The variable is in seconds.
        cache_ttl: env
            .get("DISPOSABLE_EMAIL_CACHE_TTL")
            .map_or(Duration::from_secs(60), Duration::from_secs),
    }
}

fn list(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(str::to_owned)
        .collect()
}
```

Each setting reads its `DISPOSABLE_EMAIL_*` variable first and falls back to the package's default.

### Step 2: Declare the module

Open **`src/config/mod.rs`**. An application created with `laravel new` already declares its own config files there. Add this line among them:

```rust stub-module
pub mod disposable_email;
```

In a new application, the file then looks like this, with the added line marked `+`:

```diff
 mod cors;
 mod database;
+pub mod disposable_email;
 pub mod services;
```

The `pub` matters: `src/app.rs` reads the file from outside the `config` module.

### Step 3: Load the config file

Open **`src/app.rs`**. Find the `with_providers` call that adds the package's provider, and add a `with_config` call right after it:

```diff
 pub fn configure() -> ApplicationBuilder {
     Application::configure()
         .with_providers(|providers| {
             providers.add(erag_disposable::DisposableEmailServiceProvider);
         })
+        .with_config(|config, env| {
+            config.set(crate::config::disposable_email::disposable_email(env));
+        })
         .with_migrations(laravel::db::migrations!("database/migrations"))
```

The part that loads the package's configuration then reads:

```rust
use laravel::Application;
use laravel::foundation::ApplicationBuilder;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers.add(erag_disposable::DisposableEmailServiceProvider);
        })
        .with_config(|config, env| {
            config.set(crate::config::disposable_email::disposable_email(env));
        })
}
```

Your application's other calls, such as `with_migrations` and `with_routing`, stay as they are. `with_config` runs after every service provider, so the file's settings replace the provider's. The framework's `#[config::section]` attribute only accepts the framework's own sections, which is why a package's section is set with `with_config`.

### Step 4: Change what you need

Edit the settings in `src/config/disposable_email.rs`. Settings you don't touch keep their defaults and still read their variables. To download a second list by default, for example, replace the `remote_url` setting with:

```rust field
        remote_url: env
            .get::<String>("DISPOSABLE_EMAIL_REMOTE_URL")
            .map_or_else(
                || {
                    vec![
                        DEFAULT_REMOTE_URL.to_owned(),
                        "https://example.com/extra-domains.txt".to_owned(),
                    ]
                },
                |urls| list(&urls),
            ),
```

To cache the list for ten minutes by default, replace the `cache_ttl` setting with:

```rust field
        cache_ttl: env
            .get("DISPOSABLE_EMAIL_CACHE_TTL")
            .map_or(Duration::from_mins(10), Duration::from_secs),
```

### Step 5: Check that it worked

The `laravel` command rebuilds the application before it runs a command, so there's no separate build step. Run:

```sh
laravel disposable:stats
```

With the second list from step 4, the table shows two remote sources:

```text
│ Remote sources           ┆ 2                   │
```

If the command fails to build, check the [common mistakes](#common-mistakes).

### Changing only one setting

To change one setting and keep the rest from the environment, the config file can start from `Config::from_env` instead of writing out every setting:

```rust
use erag_disposable::Config;
use laravel::config::Env;

pub fn disposable_email(env: &Env) -> Config {
    Config {
        cache_enabled: true,
        ..Config::from_env(env)
    }
}
```

### Common mistakes

- **Forgetting the `mod` line.** Without `pub mod disposable_email;` in `src/config/mod.rs`, Rust skips the file without a warning, and `src/app.rs` fails to build with ``could not find `disposable_email` in `config` ``.
- **Writing `mod` instead of `pub mod`.** The build fails with ``module `disposable_email` is private``.
- **Forgetting the `with_config` line.** The file builds but is never used, so `disposable:stats` still shows the defaults.
- **Adding `with_config` before the provider.** Put it after `with_providers`. The framework runs it after the providers either way, but keeping the order makes the file easy to follow.
- **Using `#[config::section]`.** That attribute only accepts the framework's own sections, and fails with ``isn't one of the framework's config sections``. Load the file with `with_config`, as in step 3.
- **Naming the file differently.** The file name, the `mod` line and the path in `with_config` must all say `disposable_email`.
- **Copying an old stub.** If the package adds a setting, an old copy fails to build with ``missing field``. Add the field from the current `stubs/disposable_email.rs`.

## Caching

With `cache_enabled` off, every check reads the built-in list and the list files. With it on, the merged list is stored in the application's default cache store, set by `CACHE_STORE`, with `cache::remember` for `cache_ttl`. The framework adds `CACHE_PREFIX` to the package's keys.

The sync command forgets the cached list after it writes, so the next check reads the new files. After editing a list file by hand, run `laravel cache:clear`, or wait for `cache_ttl`.

`cache_ttl` is a `Duration`, as framework lifetimes are. In code, set it with `Duration::from_mins(10)` or `Duration::from_secs(3_600)`:

```rust
use std::time::Duration;

use erag_disposable::Config;
use laravel::Application;

pub fn configure() -> laravel::foundation::ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers.add(erag_disposable::DisposableEmailServiceProvider);
        })
        .with_config(|config, _| {
            let disposable = config.section_mut::<Config>();
            disposable.cache_enabled = true;
            disposable.cache_ttl = Duration::from_mins(10);
        })
}
```

### Choosing a cache store

- **`memory`**: each process has its own cache. After a sync in the terminal, a running web server keeps its old copy of the list until `cache_ttl` passes or it restarts. Fine for local development and tests.
- **`database`** or **`redis`**: every process shares one cache, so a sync applies everywhere at once. Use one of these in production.
- **`failover`**: the framework's built-in store that tries `database`, then `memory`. With caching on, every request that uses the validation rule needs the cache store; if it's down, those requests fail. `CACHE_STORE=failover` keeps them working on the memory store while the database is unavailable.

Locally, `CACHE_STORE=memory`, or a [SQLite database](troubleshooting.md#running-locally-with-sqlite-instead-of-postgres), avoids needing Postgres.

## Which one should I use

- Use **`section_mut` in `with_config`** for a few values that belong in your code and should be the same everywhere, such as an extra remote list.
- Use **environment variables** for values that differ between servers, such as the cache TTL in production, or a whitelist for a staging partner.
- Use the **config file** when you want every setting written out in one file.

They work together. Wherever the config file reads a variable with `env.get(...)`, the variable still applies, so `.env` can override a setting the file only defaults.

## Reading the configuration

Take the section as a handler argument with `Section`:

```rust
use erag_disposable::Config;
use laravel::config::Section;

pub async fn show(config: Section<Config>) -> String {
    format!("{} remote sources", config.remote_url.len())
}
```

Anywhere else in the application, read it with `laravel::config()`:

```rust
use erag_disposable::Config;

fn remote_sources() -> usize {
    laravel::config().section::<Config>().remote_url.len()
}
```

## Configuration in tests

Set a variable for one test application with `with_env`. It applies on top of `.env`, and before the config file reads it:

```rust
use erag_disposable::Config;
use laravel::Application;

fn with_partner_whitelisted() -> Application {
    Application::configure()
        .with_providers(|providers| {
            providers.add(erag_disposable::DisposableEmailServiceProvider);
        })
        .with_env("DISPOSABLE_EMAIL_WHITELIST", "partner.test")
        .create()
}
```

In an application created with `laravel new`, start from the test application in `src/testing.rs`, as in [testing with a whitelist](testing.md#testing-with-a-whitelist). To test cache expiry, use the `memory` store and the framework's time travel instead of sleeping, as in [testing the cache](testing.md#testing-the-cache).

---

[← Previous: Installation](installation.md) · [Next: Validation →](validation.md)

---
title: Troubleshooting
weight: 10
---

# Troubleshooting

- [The rule doesn't reject anything](#the-rule-doesnt-reject-anything)
- [A disposable address still passes](#a-disposable-address-still-passes)
- [My own domains are ignored](#my-own-domains-are-ignored)
- [The list file is missing](#the-list-file-is-missing)
- [Cache store errors](#cache-store-errors)
- [The list didn't update after a sync](#the-list-didnt-update-after-a-sync)
- [Running locally with SQLite instead of Postgres](#running-locally-with-sqlite-instead-of-postgres)
- [File permissions](#file-permissions)
- [Another sync is updating the list](#another-sync-is-updating-the-list)
- [Syncing behind a proxy](#syncing-behind-a-proxy)

## The rule doesn't reject anything

- Write the rule as `disposable_email()`, with parentheses, on the field that holds the email.
- Add `required`. Like every custom rule, the package rule skips missing and blank values.
- Check the domain isn't whitelisted: `laravel disposable:stats` shows the whitelist count.
- Settings from `DISPOSABLE_EMAIL_*` need the [service provider](installation.md#registering-the-service-provider). Without it, the package uses its defaults.

## A disposable address still passes

- Run `laravel erag:sync-disposable-email-list`. The built-in list has about 3,750 domains; the synced list has about 149,000.
- With caching on, clear stale lists with `laravel cache:clear`.
- Check what the package decides with [`Disposable::check`](checking-in-code.md#the-detailed-result).
- With `DISPOSABLE_EMAIL_BLOCK_SUBDOMAINS=false`, subdomains of listed domains pass.
- If the domain is missing from the lists, report it to the [blocklist repository](https://github.com/eramitgupta/disposable-email), or add it to a [custom list file](custom-lists.md#custom-blacklist-files).

## My own domains are ignored

- Put the file directly in the list folder, `storage/app/blacklist_file` by default, not in a subfolder.
- Give it a `.txt` extension, and a name that doesn't start with a dot.
- Write one domain per line.
- With caching on, run `laravel cache:clear` after editing.

## The list file is missing

Before the first sync, only the built-in list is used, and `disposable:stats` shows `Last synced: never`. That's not an error: checks still run. Run the sync to create the folder and the file:

```sh
laravel erag:sync-disposable-email-list
```

Reading the lists never creates the folder; only the sync does.

## Cache store errors

The sync command forgets the package's cached list after it writes, in the application's default cache store (`CACHE_STORE`). With `CACHE_STORE=database` and no database running, the sync writes the file and then fails with an error such as:

```text
couldn't acquire a connection to database `postgres`: pool timed out while waiting for an open connection
```

With `cache_enabled` on, checks use the same store. If the store is down, every request that uses the validation rule fails, not only the sync. To keep requests working while the database is unavailable, use the framework's built-in failover store, which tries `database`, then `memory`:

```ini
CACHE_STORE=failover
```

Locally, `CACHE_STORE=memory` or a [SQLite database](#running-locally-with-sqlite-instead-of-postgres) avoids needing Postgres.

## The list didn't update after a sync

With `CACHE_STORE=memory`, each process has its own cache. A sync run from the terminal clears the terminal's cache, not the web server's, so a running web server keeps its old copy of the list until `cache_ttl` passes or it restarts. In production, use a store every process shares, `database` or `redis`, and the sync applies everywhere at once.

## Running locally with SQLite instead of Postgres

A new Laravel for Rust application uses Postgres, and the package needs the application's database even when you never create a model: the cache store and, for browser forms, the session are kept in it by default. To run locally without installing anything, switch to SQLite, as the framework's installation guide describes. In `Cargo.toml`, replace the `database-postgres` feature on `laravel-rust` with `database-sqlite`:

```toml
laravel-rust = { version = "0.1", features = ["database-sqlite", "redis", "sqs"] }
```

Then point `.env` at a SQLite file:

```ini
DB_CONNECTION=sqlite
DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc
```

`?mode=rwc` creates the file the first time the application connects. Create the tables, then check the package:

```sh
laravel migrate
laravel erag:sync-disposable-email-list
laravel disposable:stats
```

Keep `CACHE_STORE=database` and `SESSION_DRIVER=database`: they now use the SQLite file, and `cargo test` works without Postgres too.

## File permissions

- The first sync creates the list file through the framework's storage, which makes new files on a private disk readable by their owner only (`0600`). The application runs as that owner, so it can read the file.
- Later syncs keep the file's current permissions. If you change them, for example with `chmod 644`, they stay. If they can't be restored, the sync fails with `Unable to copy the existing file permissions.`
- The sync also needs to create and lock `disposable_email.txt.lock` next to the list.

## Another sync is updating the list

Two syncs never write the same file at once. A second sync waits up to five seconds for the first, then fails with:

```text
Unable to write [./storage/app/blacklist_file/disposable_email.txt]: Another sync is currently updating this list.
```

Run it again once the first has finished. If no other sync is running, check that nothing else holds `disposable_email.txt.lock`.

## Syncing behind a proxy

The sync command downloads with the framework's HTTP client, which uses the proxy in the standard environment variables:

```sh
HTTPS_PROXY=http://proxy.internal:3128 laravel erag:sync-disposable-email-list
```

`HTTP_PROXY` covers `http://` URLs and `NO_PROXY` lists hosts to reach directly. The client doesn't read the operating system's proxy settings, such as those in macOS System Settings. On a slow connection, raise `DISPOSABLE_EMAIL_SYNC_TIMEOUT`. If the proxy can't reach GitHub, download the list yourself and point `DISPOSABLE_EMAIL_REMOTE_URL` at a copy it can reach, or save it in the list folder as a `.txt` file.

---

[← Previous: Testing](testing.md)

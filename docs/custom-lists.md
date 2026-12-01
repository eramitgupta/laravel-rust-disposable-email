---
title: Custom lists
weight: 8
---

# Custom lists

- [Introduction](#introduction)
- [The whitelist](#the-whitelist)
- [Custom blacklist files](#custom-blacklist-files)
- [Subdomain blocking](#subdomain-blocking)
- [A rule with its own list](#a-rule-with-its-own-list)

## Introduction

Next to the built-in and synced lists, you can let domains through with the whitelist, block more domains with your own list files, and choose whether listed domains also block their subdomains.

## The whitelist

Whitelisted domains always pass, even when a list has them. Set them in `.env`:

```ini
DISPOSABLE_EMAIL_WHITELIST=partner.com,staging.partner.com
```

Or in code, in `src/app.rs`:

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
            config.section_mut::<Config>().whitelist.push("partner.com".into());
        })
}
```

An entry may be a domain or an email address; only its domain counts. Invalid entries are ignored. The whitelist follows [subdomain blocking](#subdomain-blocking), so whitelisting `partner.com` also lets `mail.partner.com` pass.

A whitelisted address shows as such in a [detailed check](checking-in-code.md#the-detailed-result):

```rust async
use erag_disposable::{Disposable, Source};

let result = Disposable::check("someone@partner.com").await?;

assert!(!result.disposable());
assert_eq!(result.source(), Some(Source::Whitelist));
```

## Custom blacklist files

Every `.txt` file in the [list folder](configuration.md#what-each-setting-does), by default `storage/app/blacklist_file`, is a blacklist. Put your own domains in a file of their own, one per line:

```text
abakiss.com
fakemail.org
trashbox.io
```

For example, `storage/app/blacklist_file/manual.txt`. Keep it apart from `disposable_email.txt`, which the sync command writes.

- Each line is trimmed and lowercased, and a line with an email address counts its domain.
- Lines that aren't valid domains, such as comments, are ignored.
- Only `.txt` files directly in the folder are read, not hidden files or subfolders.
- Without caching, a new or changed file applies to the next check. With caching on, [clear the cache](checking-in-code.md#clearing-the-cache) after editing.

Domains from these files report `Source::Custom` in a detailed check, and are counted in `Custom blacklist domains` by [`disposable:stats`](commands.md#showing-statistics).

## Subdomain blocking

With `block_subdomains` on, which is the default, a listed domain also blocks its subdomains. Parent domains are checked down to two labels:

| Address | `mailinator.com` listed, subdomains on | Subdomains off |
| --- | --- | --- |
| `someone@mailinator.com` | blocked | blocked |
| `someone@inbox.mailinator.com` | blocked | allowed |
| `someone@a.b.mailinator.com` | blocked | allowed |

Turn it off to match exact domains only:

```ini
DISPOSABLE_EMAIL_BLOCK_SUBDOMAINS=false
```

## A rule with its own list

To block a specific set of domains in one form, instead of the package's lists, use [`DisposableEmailRule::only`](validation.md#blocking-only-your-own-domains).

---

[← Previous: Scheduling the sync](scheduling.md) · [Next: Testing →](testing.md)

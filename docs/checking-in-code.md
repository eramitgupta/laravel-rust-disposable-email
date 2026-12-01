---
title: Checking emails in code
weight: 5
---

# Checking emails in code

- [Introduction](#introduction)
- [Why the checks are `async`](#why-the-checks-are-async)
- [Checking an email or a domain](#checking-an-email-or-a-domain)
- [The detailed result](#the-detailed-result)
- [Checking in a command](#checking-in-a-command)
- [Reading the lists](#reading-the-lists)
- [Clearing the cache](#clearing-the-cache)

## Introduction

The [validation rule](validation.md) is the normal way to reject disposable addresses, and most applications need nothing else. To check an address somewhere else, such as in a job, a command, or before calling an outside service, use the `Disposable` facade.

## Why the checks are `async`

A check reads the list files from storage, and, with caching on, the cache store. Both are asynchronous in Laravel for Rust, so the checks are `async` functions that you `.await`, and they return `laravel::Result`, which fails only when the cache store can't be reached. Call them inside the application, as handlers, jobs and commands run.

The validation rule awaits the same check for you, which is why the rule needs no `.await`.

## Checking an email or a domain

`Disposable::email` checks an email address, and `Disposable::domain` checks a domain or an email's domain:

```rust async
use erag_disposable::Disposable;

if Disposable::email("someone@mailinator.com").await? {
    // Ask for a permanent address...
}

assert!(Disposable::domain("mailinator.com").await?);
assert!(Disposable::domain("someone@mailinator.com").await?);
```

Both return `false` for a value without a domain, such as `malformed email`. Unlike the validation rule, they don't require an `@`.

## The detailed result

`Disposable::check` explains the decision:

```rust async
use erag_disposable::{Disposable, Source};

let result = Disposable::check("someone@inbox.mailinator.com").await?;

assert!(result.disposable());
assert_eq!(result.domain(), "inbox.mailinator.com");
assert_eq!(result.matched_domain(), Some("mailinator.com"));
assert_eq!(result.source(), Some(Source::BuiltIn));
assert!(!result.whitelisted());
```

| Method | Returns |
| --- | --- |
| `disposable()` | Whether the domain is disposable |
| `domain()` | The checked domain, lowercased |
| `matched_domain()` | The list entry that matched: the domain itself or a parent domain |
| `source()` | `Source::BuiltIn`, `Source::Custom` or `Source::Whitelist`, or `None` when nothing matched |
| `whitelisted()` | Whether the whitelist let the domain pass |
| `to_array()` | The result as JSON |

`Source` prints as `built-in`, `custom` and `whitelist`. `Custom` means a list file, and wins over `BuiltIn` when both have the domain.

`to_array()` gives the result as JSON, for logs or API responses:

```rust async
use erag_disposable::Disposable;
let result = Disposable::check("someone@mailinator.com").await?;

// {"disposable": true, "domain": "mailinator.com", "matched_domain": "mailinator.com", "source": "built-in"}
println!("{}", result.to_array());
```

## Checking in a command

A command can check addresses from the terminal:

```rust
use erag_disposable::Disposable;
use laravel::console::{Console, command};

/// Check whether an email address is disposable.
#[command("email:check")]
async fn check_email(
    /// The email address to check.
    email: String,
    console: &mut Console,
) -> laravel::Result<u8> {
    let result = Disposable::check(&email).await?;

    if result.disposable() {
        console.error(format!("{email} is disposable ({})", result.matched_domain().unwrap_or_default()));

        return Ok(1);
    }

    console.info(format!("{email} is allowed"));

    Ok(0)
}
```

## Reading the lists

`DisposableEmailRule` also has functions that read the lists:

```rust async
use erag_disposable::DisposableEmailRule;

// The 3,759 built-in entries, duplicates included.
let built_in = DisposableEmailRule::get_built_in_providers();

// Every blocked domain: the built-in list, then the list files.
let all = DisposableEmailRule::get_default_unauthorized_providers().await?;

println!("{} built-in, {} in total", built_in.len(), all.len());
```

## Clearing the cache

With caching on, the sync command clears the cached lists after it writes. After changing a list file yourself, clear them in code:

```rust async
use erag_disposable::support::Email;

Email::clear_cache().await?;
```

---

[← Previous: Validation](validation.md) · [Next: Commands →](commands.md)

---
title: Introduction
weight: 1
---

# Introduction

- [What the package does](#what-the-package-does)
- [The domain lists](#the-domain-lists)
    - [The built-in list](#the-built-in-list)
    - [The synced list](#the-synced-list)
    - [How the lists merge](#how-the-lists-merge)
- [How a check works](#how-a-check-works)
- [Where to go next](#where-to-go-next)

## What the package does

Disposable email services hand out inboxes that live for minutes. People use them to claim a free trial twice, skip email verification, or flood a sign-up form. This package checks the domain part of an email address against lists of known disposable providers, and rejects the address in validation or tells you about it in your own code.

The username before `@` doesn't matter. If `temp-mail.example` is listed, `john@temp-mail.example` and `random123@temp-mail.example` are both disposable.

Checks run on your server against local lists. No email address is sent to an outside API, and no API key is needed.

## The domain lists

### The built-in list

The package ships with a built-in list: 3,759 entries (3,751 unique domains). It works the moment you install the package, with nothing to download.

### The synced list

The [Disposable Email Blocklist](https://github.com/eramitgupta/disposable-email) is rebuilt every day from several open-source lists and holds about 149,000 domains. The `erag:sync-disposable-email-list` command downloads it into your application's storage, by default `storage/app/blacklist_file/disposable_email.txt`, and adds the new domains each time it runs.

Every `.txt` file in that folder is read, so you can add your own files next to the synced one. See [custom lists](custom-lists.md).

### How the lists merge

On each check, the package builds one list: the built-in domains first, then every domain in the `.txt` files. A domain in both reports the files as its source, `custom`. The whitelist sits above both: a whitelisted domain always passes.

## How a check works

1. The value is trimmed and lowercased. A value without `@` fails the validation rule straight away.
2. The domain after the first `@` is compared with the whitelist. A match passes.
3. The domain is compared with the merged list. With subdomain blocking, which is on by default, `inbox.mailinator.com` also matches `mailinator.com`.

## Where to go next

Start with [installation](installation.md). Most applications then only need the [validation rule](validation.md).

---

[Next: Installation →](installation.md)

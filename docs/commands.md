---
title: Commands
weight: 6
---

# Commands

- [Introduction](#introduction)
- [Syncing the domain list](#syncing-the-domain-list)
    - [The first sync](#the-first-sync)
    - [Later syncs](#later-syncs)
    - [When a download fails](#when-a-download-fails)
    - [How the sync protects your list](#how-the-sync-protects-your-list)
- [Showing statistics](#showing-statistics)

## Introduction

The service provider registers two commands. Run them with the `laravel` CLI from your application's folder. `laravel list` shows them with your application's other commands:

```text
 disposable
  disposable:stats                 Show disposable email package domain and cache stats

 erag
  erag:sync-disposable-email-list  Fetch and update the disposable email domains list
```

## Syncing the domain list

```sh
laravel erag:sync-disposable-email-list
```

### The first sync

```text
Directory created at: ./storage/app/blacklist_file
Fetching: https://raw.githubusercontent.com/eramitgupta/disposable-email/main/disposable_email.txt
Added 149,011 new domains to ./storage/app/blacklist_file/disposable_email.txt

Sync complete. Synced: 1. Failed: 0.
```

- `Directory created at` appears when the [list folder](configuration.md#what-each-setting-does) didn't exist yet.
- `Fetching` appears once for each [remote URL](configuration.md#what-each-setting-does).
- `Added N new domains to ...` names the file the URL is saved to.
- `Sync complete` counts the URLs that synced and failed. The command exits with `0` when at least one URL synced, and `1` otherwise.

### Later syncs

When the remote list has nothing new, the file isn't touched:

```text
Fetching: https://raw.githubusercontent.com/eramitgupta/disposable-email/main/disposable_email.txt
No new domains found in [https://raw.githubusercontent.com/eramitgupta/disposable-email/main/disposable_email.txt]. ./storage/app/blacklist_file/disposable_email.txt is already up to date.

Sync complete. Synced: 1. Failed: 0.
```

### When a download fails

A failed URL prints one reason and leaves its file as it was:

| Message | Meaning |
| --- | --- |
| `Request failed for [url]: ...` | The request failed after two tries: no connection, a timeout, or an error status such as `404`, which the reason names |
| `Received an HTML/XML page instead of a domain list from [url].` | The URL returned a web page, such as a login or error page |
| `No valid domains found in [url]. Skipping write.` | The response held no valid domain |
| `Unable to write [file]: ...` | The file couldn't be read, locked or written |
| `Invalid disposable-email.blacklist_file config value.` | `blacklist_file` is empty |
| `No valid remote URLs configured in disposable-email.remote_url.` | No `remote_url` is a valid URL |

### How the sync protects your list

- A response is checked before any file is touched. Each request is tried twice, 500 ms apart, with the [sync timeout](configuration.md#what-each-setting-does).
- Only domains your file doesn't have are added, at the end. Existing lines are kept exactly as written, even when the remote list drops them.
- The file is written through the framework's storage, which replaces it only once every byte is written, and keeps its permissions.
- A `.lock` file next to the list stops two syncs from writing it at once. A second sync waits up to five seconds, then fails with `Another sync is currently updating this list.`
- The cached lists are cleared afterwards, so checks see the new domains.

## Showing statistics

```sh
laravel disposable:stats
```

```text
┌──────────────────────────┬─────────────────────┐
│ Metric                   ┆ Value               │
╞══════════════════════════╪═════════════════════╡
│ Built-in domains         ┆ 3,759               │
│ Custom blacklist domains ┆ 149,011             │
│ Total domains            ┆ 149,017             │
│ Whitelist domains        ┆ 0                   │
│ Remote sources           ┆ 1                   │
│ Cache enabled            ┆ no                  │
│ Cache TTL                ┆ 60                  │
│ Block subdomains         ┆ yes                 │
│ Last synced              ┆ 2026-12-01 19:45:41 │
└──────────────────────────┴─────────────────────┘
```

| Row | Meaning |
| --- | --- |
| Built-in domains | Entries in the built-in list, duplicates included |
| Custom blacklist domains | Unique valid domains in the `.txt` files of the list folder |
| Total domains | Unique domains of both, which checks use |
| Whitelist domains | Valid domains in the whitelist |
| Remote sources | Configured remote URLs |
| Cache enabled | Whether `cache_enabled` is on |
| Cache TTL | `cache_ttl`, in seconds |
| Block subdomains | Whether `block_subdomains` is on |
| Last synced | When a list file last changed, in UTC, or `never` |

---

[← Previous: Checking emails in code](checking-in-code.md) · [Next: Scheduling the sync →](scheduling.md)

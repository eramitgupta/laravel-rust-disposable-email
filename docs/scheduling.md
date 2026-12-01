---
title: Scheduling the sync
weight: 7
---

# Scheduling the sync

- [Introduction](#introduction)
- [Step 1: Add the sync to the schedule](#step-1-add-the-sync-to-the-schedule)
- [Step 2: Run the scheduler on your server](#step-2-run-the-scheduler-on-your-server)
- [Step 3: Test the schedule locally](#step-3-test-the-schedule-locally)
- [Advanced options](#advanced-options)
    - [Choosing the time](#choosing-the-time)
    - [Preventing overlapping syncs](#preventing-overlapping-syncs)
    - [Saving the sync's output](#saving-the-syncs-output)
    - [Reacting to a failed sync](#reacting-to-a-failed-sync)
    - [Running on one server](#running-on-one-server)
    - [Laravel Cloud](#laravel-cloud)
    - [Queues](#queues)
- [A complete example](#a-complete-example)
- [Common mistakes](#common-mistakes)

## Introduction

The [sync command](commands.md#syncing-the-domain-list) downloads the newest disposable domains. The blocklist grows every day, so run the command on a schedule instead of by hand. The framework's [task scheduler](https://laravel.com/rust/docs/scheduling) does this with one cron entry on your server; the package needs no extra setup.

## Step 1: Add the sync to the schedule

An application created with `laravel new` defines its schedule in `src/console/mod.rs`. Add one line to its `schedule` function:

```rust
use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();

    schedule.command("erag:sync-disposable-email-list").daily();
}
```

`daily()` runs the sync every day at midnight UTC. `schedule.command` runs the command in its own process, exactly as `laravel erag:sync-disposable-email-list` does in a terminal.

## Step 2: Run the scheduler on your server

The schedule runs only when something calls the application's `schedule:run` command. On your server, add a single cron entry that calls your compiled binary every minute:

```cron
* * * * * cd /path/to/your-app && ./your-app schedule:run >> /dev/null 2>&1
```

Replace `/path/to/your-app` with the application's folder and `./your-app` with its binary. Each minute, `schedule:run` starts the tasks that are due and waits for them. It doesn't make up minutes it missed while the server was down.

## Step 3: Test the schedule locally

You don't need cron on your own computer. List the schedule to check the sync is on it:

```sh
laravel schedule:list
```

```text
Task                             Schedule   Next run (UTC)
inspire                          0 * * * *  2026-12-01 21:00:00
erag:sync-disposable-email-list  0 0 * * *  2026-12-02 00:00:00
```

Pass `-v` to see the full command lines:

```text
Task                             Command                              Schedule   Next run (UTC)
inspire                          app inspire                          0 * * * *  2026-12-01 21:00:00
erag:sync-disposable-email-list  app erag:sync-disposable-email-list  0 0 * * *  2026-12-02 00:00:00
```

To run the scheduler while you develop, start `schedule:work`. It calls `schedule:run` at the start of every minute until you stop it with `Ctrl+C`:

```sh
laravel schedule:work
```

To see a sync happen without waiting until midnight, change `daily()` to `every_minute()` for a moment, and change it back when you're done. `laravel schedule:run` runs whatever is due in the current minute once:

```text
erag:sync-disposable-email-list  4.03s
```

Check the result with `laravel disposable:stats`: the `Last synced` row shows when the list file was written.

## Advanced options

### Choosing the time

Every time is in UTC. Pick a quiet hour with `daily_at`, or another frequency from the [scheduling guide](https://laravel.com/rust/docs/scheduling#frequencies-and-constraints):

```rust
use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule
        .command("erag:sync-disposable-email-list")
        .daily_at("03:30")
        .environments(["production"]);
}
```

- `daily_at("03:30")` runs at 03:30 UTC. `twice_daily(1, 13)` runs at 01:00 and 13:00 UTC.
- `environments(["production"])` skips the sync unless `APP_ENV` is `production`, so local and staging copies don't download the list.

### Preventing overlapping syncs

A sync normally takes seconds, but a slow remote can stretch it up to `DISPOSABLE_EMAIL_SYNC_TIMEOUT` per URL. With `without_overlapping`, a run is skipped while an earlier one is still going:

```rust
use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.use_cache("database");

    schedule
        .command("erag:sync-disposable-email-list")
        .hourly()
        .without_overlapping();
}
```

The lock lives in a cache store. Each `schedule:run` is a separate process, so the store must be shared, such as `database` or `redis`; the `memory` store can't coordinate between runs. `use_cache("database")` picks a shared store for the scheduler when your default `CACHE_STORE` isn't one. The `database` store keeps its locks in the `cache_locks` table, which `laravel migrate` creates in an application made with `laravel new`.

The package's sync command also holds its own file lock while it writes the list, so two syncs never write at the same time. `without_overlapping` skips the second run instead of making it wait.

### Saving the sync's output

The scheduler discards a task's output unless you send it to a file. `append_output_to` keeps every run, and `send_output_to` keeps only the last:

```rust
use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule
        .command("erag:sync-disposable-email-list")
        .daily()
        .append_output_to("storage/logs/disposable-sync.log");
}
```

A relative path is relative to the application's folder. After a run, the file holds the command's output. This application syncs two remote lists:

```text
Fetching: https://raw.githubusercontent.com/eramitgupta/disposable-email/main/disposable_email.txt
No new domains found in [https://raw.githubusercontent.com/eramitgupta/disposable-email/main/disposable_email.txt]. ./storage/app/blacklist_file/disposable_email.txt is already up to date.
Fetching: https://raw.githubusercontent.com/eramitgupta/disposable-email/main/disposable_email.json
No new domains found in [https://raw.githubusercontent.com/eramitgupta/disposable-email/main/disposable_email.json]. ./storage/app/blacklist_file/disposable_email.txt is already up to date.

Sync complete. Synced: 2. Failed: 0.
```

### Reacting to a failed sync

The sync command exits with status `1` when a remote list fails, and the scheduler counts that as a failed task. `on_failure` runs code when that happens, such as writing to the application's log:

```rust
use laravel::event::Event;
use laravel::schedule::{self, Schedule, TaskResult};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule
        .command("erag:sync-disposable-email-list")
        .daily()
        .append_output_to("storage/logs/disposable-sync.log")
        .on_failure(async |result: Event<TaskResult>| {
            tracing::error!(exit_code = ?result.exit_code, error = ?result.error, "Disposable email sync failed");
        });
}
```

With an unreachable remote URL, `laravel schedule:run` reports the failure and exits with status `1`:

```text
erag:sync-disposable-email-list failed  568.3ms
the process exited with status 1
```

The log file shows why:

```text
Fetching: https://lists.invalid/domains.txt
Request failed for [https://lists.invalid/domains.txt]: the HTTP request to https://lists.invalid/domains.txt failed: failed to lookup address information: nodename nor servname provided, or not known

Sync complete. Synced: 0. Failed: 1.
```

A failed sync never changes the existing list, so checks keep using the last good copy. The framework also has `on_success`, `before` and `after` hooks, described in the [scheduling guide](https://laravel.com/rust/docs/scheduling#task-hooks).

### Running on one server

Every server that runs `schedule:run` runs every due task. Whether that's what you want depends on where the list lives:

- **Each server has its own `storage/`**, which is the default. Let every server sync its own copy, and don't add `on_one_runner`: otherwise only one server's list gets updated.
- **The servers share one list folder**, such as a shared volume set with `DISPOSABLE_EMAIL_BLACKLIST_FILE`. Add `on_one_runner` so only one server downloads the list each time:

```rust
use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.use_cache("database");

    schedule
        .command("erag:sync-disposable-email-list")
        .daily()
        .on_one_runner()
        .without_overlapping();
}
```

`on_one_runner` needs the same shared cache store on every server. It only stops two servers from running the same minute, so keep `without_overlapping` too.

### Laravel Cloud

On [Laravel Cloud](https://laravel.com/rust/docs/scheduling#running-the-scheduler), Cloud runs the scheduler for you, so you skip the cron entry in step 2. The schedule in `src/console/mod.rs` stays the same.

### Queues

You don't need a queue for the sync. The [scheduling guide](https://laravel.com/rust/docs/scheduling#scheduling-queued-jobs) suggests a queued job for long work in a scheduled *callback*, because a callback runs inside the `schedule:run` process. `schedule.command` already runs the sync in a process of its own, and `schedule:run` waits for it, so there's nothing to move to a [queue](https://laravel.com/rust/docs/queues).

## A complete example

A production schedule that syncs once a day at a quiet hour, never twice at once, keeps a log, and reports failures:

```rust
use laravel::event::Event;
use laravel::schedule::{self, Schedule, TaskResult};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.use_cache("database");

    schedule.command("inspire").hourly();

    schedule
        .command("erag:sync-disposable-email-list")
        .daily_at("03:30")
        .environments(["production"])
        .without_overlapping()
        .append_output_to("storage/logs/disposable-sync.log")
        .on_failure(async |result: Event<TaskResult>| {
            tracing::error!(exit_code = ?result.exit_code, error = ?result.error, "Disposable email sync failed");
        });
}
```

## Common mistakes

- **No cron entry.** The schedule only defines the task. Without the cron line from [step 2](#step-2-run-the-scheduler-on-your-server), or `laravel schedule:work` locally, nothing runs.
- **Expecting local time.** Every schedule time is UTC. `daily_at("03:30")` is 03:30 UTC, whatever the server's time zone.
- **`without_overlapping` with the `memory` store.** Each run is a new process with its own memory, so the lock never applies. Use a shared store with `use_cache("database")` or `redis`, and run `laravel migrate`.
- **`on_one_runner` with a list on each server.** Only the server that wins the lock gets the new list. Use it only when the servers share the list folder.
- **A web server still using the old list.** The sync clears the package's cached list, but with `CACHE_STORE=memory` it can only clear its own process's cache. With caching on, use a shared store such as `database` or `redis`, as [choosing a cache store](configuration.md#choosing-a-cache-store) explains.
- **Leaving `every_minute()` in after testing.** It downloads the list every minute. Change it back to `daily()` or `daily_at(...)`.
- **Looking for output that was discarded.** Without `append_output_to` or `send_output_to`, the sync's messages are thrown away. Add an output file to see what each run did.

---

[← Previous: Commands](commands.md) · [Next: Custom lists →](custom-lists.md)

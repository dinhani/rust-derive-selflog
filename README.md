# derive-selflog

Rust derive macro that generates methods to log the fields of a struct, once or at an interval.

Methods generated for each level (`trace`, `debug`, `info`, `warn`, `error`):

| Method                                        | Does                                                       |
| --------------------------------------------- | ---------------------------------------------------------- |
| `log_<level>(message)`                        | Logs the message and the fields as `key=value`             |
| `log_<level>_every(scope, interval, message)` | Calls `log_<level>` at each interval until the guard is dropped |

With the `tracing` feature, two more methods take the level as `tracing::Level`:

| Method                                       | Does                         |
| -------------------------------------------- | ---------------------------- |
| `log(level, message)`                        | `log_<level>` at the level   |
| `log_every(level, scope, interval, message)` | `log_<level>_every` at the level |

The struct needs named fields. `#[selflog(...)]` goes on fields.

Every field is logged, except fields with `entry(include = false)`.

| Field type | Logged as                                                                                  |
| ---------- | ------------------------------------------------------------------------------------------ |
| Numeric    | Value. `u8` to `u128`, `usize`, `i8` to `i128`, `isize`, `f32`, `f64`                       |
| Atomic     | Value, read with relaxed ordering. `AtomicU8` to `AtomicU64`, `AtomicUsize`, `AtomicI8` to `AtomicI64`, `AtomicIsize`, `AtomicU128` and `AtomicI128` from `portable-atomic`, `AtomicF32` and `AtomicF64` from `atomic_float` |
| Other      | `Display`. Fields without `Display`, such as `Instant`, need `entry(include = false)`      |

## Interval logs

`log_<level>_every` and `log_every`:

- Run on a thread of the `thread::scope` passed in.
- Return a guard. Dropping the guard stops the logs immediately.
- Need the struct to be `Sync`.

Keep the guard in a named variable (`_progress`, not `_`). `_` drops it immediately.

## Install

```toml
[dependencies]
derive-selflog = { git = "https://github.com/dinhani/rust-derive-selflog", tag = "v0.1.0" }
```

The methods print with `println!`, without the level. With the `tracing` feature they log through `tracing`, and the crate using the derive needs `tracing`:

```toml
[dependencies]
derive-selflog = { git = "https://github.com/dinhani/rust-derive-selflog", tag = "v0.1.0", features = ["tracing"] }
tracing = "0.1"
```

## Usage

```rust
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use std::thread;
use std::time::Duration;

use derive_selflog::SelfLog;

#[derive(Default, SelfLog)]
struct Totals {
    platform: String,
    scanned: AtomicU64,
}

let totals = &Totals { platform: String::from("Atari_2600"), ..Totals::default() };
thread::scope(|scope| {
    let _progress = totals.log_info_every(scope, Duration::from_secs(5), "Scanning");
    for _ in 0..3615 {
        totals.scanned.fetch_add(1, Ordering::Relaxed);
    }
});
// Scanning platform=Atari_2600 scanned=1200   every 5 seconds
totals.log_info("Finished");
// Finished platform=Atari_2600 scanned=3615
```

## Options

Format: `#[selflog(<option>(<argument> = <value>, ...))]`. Arguments are always named.

| Option  | Does                                                    |
| ------- | ------------------------------------------------------- |
| `entry` | Configures the field entry                              |
| `extra` | Adds an entry after the field, computed from the field. Can be repeated |

| Option  | Argument    | Value                                          | Default                           |
| ------- | ----------- | ---------------------------------------------- | --------------------------------- |
| `entry` | `include`   | `true` or `false`                              | `true`                            |
| `entry` | `key`       | Entry key                                      | Field name                        |
| `extra` | `kind`      | `elapsed`, `rate` or `transform`               | Required                          |
| `extra` | `key`       | Entry key                                      | Depends on `kind`                 |
| `extra` | `reference` | Field with `elapsed() -> Duration`. For `rate` | Required for `rate`               |
| `extra` | `value`     | Closure that gets the field value. For `transform` | Required for `transform`      |
| `extra` | `unit`      | `ms`, `s`, `min` or `h`. For `elapsed` and `rate` | Required for `elapsed` and `rate` |
| `extra` | `window`    | Whole number of `unit`s, above 0. For `rate`   | None                              |

| `kind`      | Logs                                                                       | Default `key`            |
| ----------- | -------------------------------------------------------------------------- | ------------------------ |
| `elapsed`   | `<field>.elapsed()` in whole units                                         | `<field>_elapsed_<unit>` |
| `rate`      | Field value divided by `<reference>.elapsed()` in units, one decimal. `0` at the start | `<field>_per_<unit>` |
| `transform` | Closure result                                                             | None, required           |

The `transform` closure gets the value for numeric and atomic fields, and a reference for other fields.

Two entries with the same key are a compile error.

The `reference` field can be any type with `elapsed() -> Duration`, such as `Instant`.

### Rate window

With `window`, the interval logs show the rate over the last `window` units instead of the average since `reference`. `log_<level>` and `log` still show the average, so the last log of a run covers the whole run.

- The window is rounded up to whole intervals.
- The rate is `0` when the value decreased.

```rust
#[derive(SmartDefault, SelfLog)]
struct Totals {
    #[selflog(entry(include = false), extra(kind = elapsed, unit = s, key = elapsed_s))]
    #[default(Instant::now())]
    started: Instant,
    platform: String,
    #[selflog(extra(kind = rate, reference = started, unit = s, window = 10))]
    scanned: AtomicU64,
    #[selflog(entry(include = false))]
    retries: AtomicU64,
    #[selflog(extra(kind = transform, key = saved_mb, value = |saved| saved as f64 / 1e6))]
    saved: AtomicU64,
}

thread::scope(|scope| {
    let _progress = totals.log_info_every(scope, Duration::from_secs(5), "Scanning");
    // scan
});
// Scanning elapsed_s=25 platform=Atari_2600 scanned=3015 scanned_per_s=180.2 saved=2100000 saved_mb=2.1   last 10 seconds
totals.log_info("Finished");
// Finished elapsed_s=30 platform=Atari_2600 scanned=3615 scanned_per_s=120.5 saved=2500000 saved_mb=2.5   average since started
```

The example uses `smart-default` because `Instant` has no `Default`.

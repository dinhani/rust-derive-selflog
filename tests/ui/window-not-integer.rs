use std::sync::atomic::AtomicU64;
use std::time::Instant;

use derive_selflog::SelfLog;

#[derive(SelfLog)]
struct Totals {
    #[selflog(entry(include = false))]
    started: Instant,
    #[selflog(extra(kind = rate, reference = started, unit = s, window = 1.5))]
    scanned: AtomicU64,
}

fn main() {}

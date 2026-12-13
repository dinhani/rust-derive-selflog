use std::sync::atomic::AtomicU64;
use std::time::Instant;

use derive_selflog::SelfLog;

#[derive(SelfLog)]
struct Totals {
    #[selflog(entry(include = false))]
    started: Instant,
    #[selflog(extra(kind = transform, key = scanned_k, value = |scanned| scanned / 1000, window = 60))]
    scanned: AtomicU64,
}

fn main() {}

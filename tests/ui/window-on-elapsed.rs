use std::time::Instant;

use derive_selflog::SelfLog;

#[derive(SelfLog)]
struct Totals {
    #[selflog(entry(include = false))]
    started: Instant,
    #[selflog(entry(include = false), extra(kind = elapsed, unit = s, window = 60))]
    batch: Instant,
}

fn main() {}

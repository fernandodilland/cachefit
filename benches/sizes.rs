//! One pass for every capacity, against simulating a cache of each capacity.
//!
//! ```sh
//! cargo bench
//! ```
use cachefit::LruCurve;
use evenbench::{Comparison, Rng};
use lru::LruCache;
use std::{num::NonZeroUsize, time::Duration};

/// Numbers up to `keys`, where the small ones are much more common.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss
)]
fn accesses(rng: &mut Rng, count: usize, keys: u64) -> Vec<u64> {
    let key = |uniform: f64| (keys as f64).powf(uniform) as u64;
    (0..count).map(|_| key(rng.f64())).collect()
}

fn simulate(keys: &[u64], capacity: usize) -> u64 {
    let mut cache = LruCache::new(NonZeroUsize::new(capacity).unwrap_or(NonZeroUsize::MIN));
    let mut hits = 0;
    for key in keys {
        if cache.get(key).is_some() {
            hits += 1;
        } else {
            cache.put(*key, ());
        }
    }
    hits
}

fn main() {
    for (count, keys) in [(100_000, 10_000), (1_000_000, 1_000_000)] {
        let name = format!("{count} accesses to {keys} keys");
        let capacities =
            |n: usize| (1..=n).map(move |i| usize::try_from(keys).unwrap_or(0) / n * i / 2);
        let report = Comparison::new(name, |rng| accesses(rng, count, keys))
            .arm("cachefit", |keys| {
                keys.iter().copied().collect::<LruCurve<_>>()
            })
            .arm("1 capacity", |keys| {
                capacities(1)
                    .map(|capacity| simulate(keys, capacity))
                    .sum::<u64>()
            })
            .arm("20 capacities", |keys| {
                capacities(20)
                    .map(|capacity| simulate(keys, capacity))
                    .sum::<u64>()
            })
            .time_limit(Duration::from_secs(12))
            .rounds(20)
            .run();
        println!("{report}\n");
    }
}

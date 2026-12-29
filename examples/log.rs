//! Reads the keys of a file, one on each line, and prints the hit ratio of each size.
//!
//! ```sh
//! awk '{ print $7 }' access.log > keys.txt
//! cargo run --release --example log keys.txt
//! ```
//!
//! Without a file, it makes up the visits to a site where a few pages are the most common.
use cachefit::LruCurve;
use std::{env, error::Error, fs};

fn main() -> Result<(), Box<dyn Error>> {
    let keys = match env::args().nth(1) {
        Some(path) => fs::read_to_string(path)?,
        None => made_up(),
    };
    let curve: LruCurve<&str> = keys.lines().collect();

    println!("{} accesses", curve.accesses());
    println!("CAPACITY  HITS");
    let useful = curve.points().last().map_or(0, |(capacity, _)| capacity);
    let mut capacity = 1;
    while capacity < useful {
        println!("{capacity:>8}  {:>4.1}%", 100.0 * curve.hit_ratio(capacity));
        capacity *= 2;
    }
    println!(
        "{useful:>8}  {:>4.1}%, the most",
        100.0 * curve.hit_ratio(useful)
    );

    for ratio in [0.5, 0.8, 0.9] {
        match curve.capacity_for(ratio) {
            Some(capacity) => println!("for {ratio}: {capacity} entries"),
            None => println!("for {ratio}: no cache is large enough"),
        }
    }
    Ok(())
}

#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss
)]
fn made_up() -> String {
    let mut state = 1_u64;
    let mut random = || {
        // The generator of Lehmer with the constants of Park and Miller.
        state = state * 48_271 % 0x7FFF_FFFF;
        state as f64 / 2_147_483_647.0
    };
    let pages = (0..100_000).map(|_| 20_000_f64.powf(random()) as u32);
    let lines: Vec<_> = pages.map(|page| format!("/page/{page}")).collect();
    lines.join("\n")
}

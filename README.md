# cachefit

**English** · [Español](docs/README.es.md) · [Português](docs/README.pt-BR.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [日本語](docs/README.ja.md) · [简体中文](docs/README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](LICENSE)
[![crates.io version](https://img.shields.io/crates/v/cachefit?style=social&logo=rust)](https://crates.io/crates/cachefit)
[![crates.io downloads](https://img.shields.io/crates/d/cachefit?style=social&logo=rust)](https://crates.io/crates/cachefit)
[![docs.rs](https://img.shields.io/docsrs/cachefit?style=social&logo=docsdotrs)](https://docs.rs/cachefit)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/cachefit/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/cachefit/actions/workflows/ci.yml)
[![Paper](https://img.shields.io/badge/paper-10.5281%2Fzenodo.25804663-blue?style=social&logo=doi)](https://doi.org/10.5281/zenodo.25804663)

What size should your cache be? The exact hit ratio of an LRU cache for every size at
once, from the keys that you ask for.

```text
100000 accesses
CAPACITY  HITS
     128  34.7%
     512  51.0%
    2048  67.8%
    8192  83.7%
   13466  86.5%, the most
for 0.8: 5659 entries
for 0.9: no cache is large enough
```

It does not simulate one cache after another. One pass over the keys answers for all of
them.

## Usage

```sh
cargo add cachefit
```

```rust
use cachefit::LruCurve;

let keys = ["home", "about", "home", "news", "home", "about"];

let mut curve = LruCurve::new();
for key in keys {
    curve.access(key);
}

assert_eq!(curve.hits(2), 2); // of 6 accesses, with room for 2 entries
assert_eq!(curve.hits(3), 3);
assert_eq!(curve.capacity_for(0.5), Some(3)); // for half of them
assert_eq!(curve.capacity_for(0.9), None); // the first time is always a miss
```

| To | Use |
|---|---|
| Know the hits of a capacity | `hits`, `hit_ratio` |
| Know the capacity for a hit ratio | `capacity_for` |
| Draw the curve, or find where it stops growing | `points` |
| Count that an entry is invalidated | `remove` |
| Leave out the misses of a cache that starts empty | `reset_counts` |

To try it with a file that has a key on each line, such as the paths of an access log:

```sh
cargo run --release --example log keys.txt
```

## Choosing the size

More capacity never gives fewer hits, but at some point it hardly gives more. If you know
what a miss and an entry cost, the best capacity is one of the `points`:

```rust
use cachefit::LruCurve;

let curve: LruCurve<_> = [1, 2, 1, 2, 3, 1].into_iter().collect();
let miss = 5.0; // for example, milliseconds of the database
let entry = 0.5; // what one more entry is worth to you, in the same unit
let cost = |(capacity, hits): (usize, u64)| {
    (curve.accesses() - hits) as f64 * miss + capacity as f64 * entry
};
let best = curve.points().chain([(0, 0)]).min_by(|a, b| cost(*a).total_cmp(&cost(*b)));
assert_eq!(best, Some((3, 3)));
```

## Paper

The proof that the hits are exact, and a bound on the error when they are estimated from
only some of the keys, are in a preprint by
[Fernando Dilland](https://orcid.org/0009-0009-4639-2082): ["An Error Bound for Sampled Miss-Ratio Curves of LRU Caches"](https://doi.org/10.5281/zenodo.25804663), 2026.

To cite the paper or this crate, use [CITATION.cff](CITATION.cff).

## Before you use it

- **It is exact for LRU, and only for LRU.** Other policies, such as the TinyLFU that
  `moka` uses by default, keep other entries. For them it is a guide.
- **It counts entries, not bytes**, and entries do not expire with time. Call `remove`
  when your program invalidates one.
- **Use real accesses**, in their order and enough of them. A few minutes of the night do
  not say what happens at noon.
- **It is for measuring.** It stores every different key. With `u64` keys, that is
  between 28 and 48 bytes for each one, with the key, and up to 59 while the table
  grows. With larger keys, it is more: if they are long, give it a hash of them.
- **If you remove millions of keys, it gets slower**, because its table does not shrink.
  With 100 keys, after removing ten million, each access took 1.6 µs instead of 28 ns.
  The hits are still exact.
- **It is not shared between threads.** Put it behind a `Mutex`, or record the keys and
  read them later.

## Cost

| | One pass of `cachefit` | 1 capacity | 20 capacities |
|---|---|---|---|
| 100,000 accesses to up to 10,000 keys | 5.8 ms | 1.6 ms | 38 ms |
| 1,000,000 accesses to up to 1,000,000 keys | 101 ms | 77 ms | 1,210 ms |

The other columns simulate each capacity with the [`lru`](https://crates.io/crates/lru)
crate. To know only one capacity, that is faster. Measured with
[evenbench](https://github.com/fernandodilland/evenbench) on a computer with some other
load: `cargo bench`.

## How it is tested

The hits are the same, not similar, as those of the `lru` crate with every capacity, over
thousands of random sequences of accesses, removals and resets. They also match the
published results of the reference strings of Belady and of *Operating System Concepts*.

The method is from [Mattson and others (1970)](https://doi.org/10.1147/sj.92.0078), with
the counting of [Bennett and Kruskal (1975)](https://doi.org/10.1147/rd.194.0353).

## Minimum supported Rust version

Rust 1.88. The crate has no dependencies.

## Contributing

Bug reports, ideas and pull requests are welcome. Read
[CONTRIBUTING.md](CONTRIBUTING.md) first, and use
[Discussions](https://github.com/fernandodilland/cachefit/discussions) for questions.

## License

[cachefit](https://github.com/fernandodilland/cachefit) is released under the [MIT license](LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).

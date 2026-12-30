# cachefit

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · **简体中文**

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/cachefit?style=social&logo=rust)](https://crates.io/crates/cachefit)
[![crates.io downloads](https://img.shields.io/crates/d/cachefit?style=social&logo=rust)](https://crates.io/crates/cachefit)
[![docs.rs](https://img.shields.io/docsrs/cachefit?style=social&logo=docsdotrs)](https://docs.rs/cachefit)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/cachefit/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/cachefit/actions/workflows/ci.yml)
[![Paper](https://img.shields.io/badge/paper-10.5281%2Fzenodo.25804663-blue?style=social&logo=doi)](https://doi.org/10.5281/zenodo.25804663)

你的缓存应该多大？根据你请求的键，一次算出 LRU 缓存在所有容量下的精确命中率。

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

它不会逐个模拟缓存。只需遍历一次键，就能得到所有容量的答案。

## 用法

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

| 目的 | 使用 |
|---|---|
| 了解某个容量的命中次数 | `hits`、`hit_ratio` |
| 了解达到某个命中率所需的容量 | `capacity_for` |
| 绘制曲线，或找出它停止增长的位置 | `points` |
| 计入某个条目失效 | `remove` |
| 排除缓存初始为空时的未命中 | `reset_counts` |

要用每行一个键的文件来试用，例如访问日志中的路径：

```sh
cargo run --release --example log keys.txt
```

## 选择容量

增加容量绝不会减少命中，但到某个点之后几乎不再增加。如果你知道一次未命中和一个条目的成本，最佳容量就是 `points` 之一：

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

## 论文

命中数精确无误的证明，以及只用一部分键来估计时的误差上界，见 [Fernando Dilland](https://orcid.org/0009-0009-4639-2082) 的预印本 ["An Error Bound for Sampled Miss-Ratio Curves of LRU Caches"](https://doi.org/10.5281/zenodo.25804663)（2026 年，英文）。

引用论文或这个 crate 时，请使用 [CITATION.cff](../CITATION.cff)。

## 使用之前

- **它对 LRU 是精确的，而且只对 LRU 精确。** 其他策略，例如 `moka` 默认使用的 TinyLFU，会保留不同的条目。对它们来说，结果仅供参考。
- **它统计的是条目数，而不是字节数**，而且条目不会随时间过期。当你的程序使某个条目失效时，请调用 `remove`。
- **使用真实的访问记录**，保持原有顺序，并且数量要足够。夜里的几分钟说明不了中午的情况。
- **它是用来测量的。** 它会保存每个不同的键。使用 `u64` 键时，每个键占用 28 到 48 字节（包括键本身），表增长期间最多 59 字节，键越大占用越多。如果键很长，请传入它们的哈希值。
- **移除数百万个键之后，它会变慢**，因为它的表不会缩小。移除一千万个键之后，只用 100 个键时，每次访问需要 1.6 µs，而不是 28 ns。命中数仍然精确。
- **它不在线程之间共享。** 请把它放在 `Mutex` 中，或者先记录键，之后再读取。

## 开销

| | `cachefit` 遍历一次 | 1 个容量 | 20 个容量 |
|---|---|---|---|
| 对最多 10,000 个键的 100,000 次访问 | 5.8 ms | 1.6 ms | 38 ms |
| 对最多 1,000,000 个键的 1,000,000 次访问 | 101 ms | 77 ms | 1,210 ms |

其他列使用 [`lru`](https://crates.io/crates/lru) crate 模拟每个容量。如果只想知道一个容量，那样更快。使用 [evenbench](https://github.com/fernandodilland/evenbench) 在一台有少量其他负载的计算机上测得：`cargo bench`。

## 它是如何测试的

在数千个由访问、删除和重置组成的随机序列上，每个容量的命中次数都与 `lru` crate 完全相同，而不只是接近。它们也与 Belady 的引用串以及 *Operating System Concepts* 中引用串的已发表结果一致。

方法出自 [Mattson 等人 (1970)](https://doi.org/10.1147/sj.92.0078)，计数方法出自 [Bennett 和 Kruskal (1975)](https://doi.org/10.1147/rd.194.0353)。

## 最低支持的 Rust 版本

Rust 1.88。本 crate 没有任何依赖。

## 参与贡献

欢迎提交 bug 报告、想法和 pull request。请先阅读 [CONTRIBUTING.md](../CONTRIBUTING.md)，有问题请到 [Discussions](https://github.com/fernandodilland/cachefit/discussions) 提问。

## 许可证

[cachefit](https://github.com/fernandodilland/cachefit) 基于 [MIT 许可证](../LICENSE)发布。Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland)。

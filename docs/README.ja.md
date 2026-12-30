# cachefit

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · **日本語** · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/cachefit?style=social&logo=rust)](https://crates.io/crates/cachefit)
[![crates.io downloads](https://img.shields.io/crates/d/cachefit?style=social&logo=rust)](https://crates.io/crates/cachefit)
[![docs.rs](https://img.shields.io/docsrs/cachefit?style=social&logo=docsdotrs)](https://docs.rs/cachefit)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/cachefit/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/cachefit/actions/workflows/ci.yml)
[![Paper](https://img.shields.io/badge/paper-10.5281%2Fzenodo.25804663-blue?style=social&logo=doi)](https://doi.org/10.5281/zenodo.25804663)

キャッシュはどのくらいの大きさにすべきでしょうか。要求するキーの記録から、LRU キャッシュの正確なヒット率を、あらゆるサイズについて一度に求めます。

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

キャッシュを 1 つずつシミュレートするのではありません。キーを 1 回たどるだけで、すべてのサイズの答えが出ます。

## 使い方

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

| 目的 | 使うもの |
|---|---|
| ある容量でのヒット数を知る | `hits`、`hit_ratio` |
| あるヒット率に必要な容量を知る | `capacity_for` |
| 曲線を描く、または伸びが止まる点を見つける | `points` |
| エントリの無効化を反映する | `remove` |
| 空の状態から始まるキャッシュのミスを除く | `reset_counts` |

アクセスログのパスのように、1 行に 1 つのキーがあるファイルで試すには：

```sh
cargo run --release --example log keys.txt
```

## サイズの選び方

容量を増やしてヒットが減ることはありませんが、ある点からはほとんど増えなくなります。ミスとエントリのコストがわかっていれば、最適な容量は `points` のどれかです。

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

## 論文

ヒット数が正確であることの証明と、一部のキーだけから推定したときの誤差の上限は、[Fernando Dilland](https://orcid.org/0009-0009-4639-2082) のプレプリント ["An Error Bound for Sampled Miss-Ratio Curves of LRU Caches"](https://doi.org/10.5281/zenodo.25804663)（2026 年、英語）にまとめてあります。

論文またはこのクレートを引用するときは、[CITATION.cff](../CITATION.cff) を使ってください。

## 使う前に

- **正確なのは LRU に対してだけです。** `moka` が既定で使う TinyLFU など、ほかの方式は異なるエントリを残します。その場合は目安になります。
- **数えるのはバイト数ではなくエントリ数です**。エントリは時間で期限切れになりません。プログラムがエントリを無効化したら `remove` を呼び出してください。
- **実際のアクセスを使ってください**。順序どおりに、十分な量が必要です。夜の数分間では、昼に何が起きるかはわかりません。
- **計測のためのものです。** 異なるキーをすべて保持します。`u64` のキーでは、キー自体を含めて 1 つにつき 28～48 バイト、テーブルが大きくなる間は最大 59 バイトが必要で、キーが大きいほど増えます。長いキーの場合は、そのハッシュを渡してください。
- **何百万ものキーを取り除くと遅くなります**。テーブルが縮まないためです。1,000 万個を取り除いた後に 100 個のキーを使うと、1 回のアクセスに 28 ns ではなく 1.6 µs かかりました。ヒット数は正確なままです。
- **スレッド間では共有されません。** `Mutex` で包むか、キーを記録して後で読み込ませてください。

## コスト

| | `cachefit` の 1 回の走査 | 容量 1 つ | 容量 20 個 |
|---|---|---|---|
| 最大 10,000 個のキーへの 100,000 回のアクセス | 5.8 ms | 1.6 ms | 38 ms |
| 最大 1,000,000 個のキーへの 1,000,000 回のアクセス | 101 ms | 77 ms | 1,210 ms |

ほかの列は、[`lru`](https://crates.io/crates/lru) クレートで各容量をシミュレートしたものです。1 つの容量だけを知りたい場合は、そのほうが高速です。ほかの負荷が少しあるコンピュータで、[evenbench](https://github.com/fernandodilland/evenbench) を使って計測しました：`cargo bench`。

## テスト方法

アクセス、削除、リセットからなる何千もの無作為な列で、すべての容量について、ヒット数は `lru` クレートと近いのではなく完全に一致します。Belady の参照列と *Operating System Concepts* の参照列の公表結果とも一致します。

手法は [Mattson ほか (1970)](https://doi.org/10.1147/sj.92.0078)、数え上げは [Bennett と Kruskal (1975)](https://doi.org/10.1147/rd.194.0353) によるものです。

## サポートする最小の Rust バージョン

Rust 1.88 です。依存クレートはありません。

## コントリビューション

バグ報告、アイデア、プルリクエストを歓迎します。まず [CONTRIBUTING.md](../CONTRIBUTING.md) をお読みください。質問には [Discussions](https://github.com/fernandodilland/cachefit/discussions) をご利用ください。

## ライセンス

[cachefit](https://github.com/fernandodilland/cachefit) は [MIT ライセンス](../LICENSE)の下で公開されています。Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).

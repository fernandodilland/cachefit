# cachefit

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · **Français** · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/cachefit?style=social&logo=rust)](https://crates.io/crates/cachefit)
[![crates.io downloads](https://img.shields.io/crates/d/cachefit?style=social&logo=rust)](https://crates.io/crates/cachefit)
[![docs.rs](https://img.shields.io/docsrs/cachefit?style=social&logo=docsdotrs)](https://docs.rs/cachefit)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/cachefit/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/cachefit/actions/workflows/ci.yml)
[![Paper](https://img.shields.io/badge/paper-10.5281%2Fzenodo.25804663-blue?style=social&logo=doi)](https://doi.org/10.5281/zenodo.25804663)

Quelle taille doit avoir votre cache ? Le taux de succès exact d'un cache LRU pour toutes les
tailles à la fois, à partir des clés que vous demandez.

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

Il ne simule pas un cache après l'autre. Un seul passage sur les clés répond pour tous.

## Utilisation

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

| Pour | Utilisez |
|---|---|
| Connaître les succès d'une capacité | `hits`, `hit_ratio` |
| Connaître la capacité pour un taux de succès | `capacity_for` |
| Tracer la courbe, ou voir où elle cesse de croître | `points` |
| Compter qu'une entrée est invalidée | `remove` |
| Écarter les échecs d'un cache vide au départ | `reset_counts` |

Pour l'essayer avec un fichier qui contient une clé par ligne, comme les chemins d'un journal
d'accès :

```sh
cargo run --release --example log keys.txt
```

## Choisir la taille

Plus de capacité ne donne jamais moins de succès, mais à partir d'un certain point elle n'en
donne presque plus. Si vous savez ce que coûtent un échec et une entrée, la meilleure
capacité est l'un des `points` :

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

## Article

La démonstration que les succès sont exacts et une borne de l'erreur quand on les estime
avec une partie des clés seulement se trouvent dans une prépublication de
[Fernando Dilland](https://orcid.org/0009-0009-4639-2082) : ["An Error Bound for Sampled Miss-Ratio Curves of LRU Caches"](https://doi.org/10.5281/zenodo.25804663), 2026 (en anglais).

Pour citer l'article ou ce crate, utilisez [CITATION.cff](../CITATION.cff).

## Avant de l'utiliser

- **Il est exact pour LRU, et seulement pour LRU.** D'autres politiques, comme TinyLFU que
  `moka` utilise par défaut, gardent d'autres entrées. Pour elles, c'est une indication.
- **Il compte des entrées, pas des octets**, et les entrées n'expirent pas avec le temps.
  Appelez `remove` quand votre programme en invalide une.
- **Utilisez des accès réels**, dans leur ordre et en nombre suffisant. Quelques minutes de
  la nuit ne disent pas ce qui se passe à midi.
- **Il sert à mesurer.** Il conserve chaque clé différente. Avec des clés `u64`, c'est
  entre 28 et 48 octets pour chacune, clé comprise, et jusqu'à 59 pendant que la table
  grandit. Avec des clés plus grandes, c'est davantage : si elles sont longues,
  donnez-lui un hash de celles-ci.
- **Si vous retirez des millions de clés, il devient plus lent**, car sa table ne
  rétrécit pas. Avec 100 clés, après en avoir retiré dix millions, chaque accès a pris
  1,6 µs au lieu de 28 ns. Les succès restent exacts.
- **Il n'est pas partagé entre threads.** Placez-le derrière un `Mutex`, ou enregistrez les
  clés et lisez-les plus tard.

## Coût

| | Un passage de `cachefit` | 1 capacité | 20 capacités |
|---|---|---|---|
| 100 000 accès à 10 000 clés au plus | 5,8 ms | 1,6 ms | 38 ms |
| 1 000 000 d'accès à 1 000 000 de clés au plus | 101 ms | 77 ms | 1 210 ms |

Les autres colonnes simulent chaque capacité avec le crate [`lru`](https://crates.io/crates/lru). Pour ne connaître qu'une
capacité, c'est plus rapide. Mesuré avec [evenbench](https://github.com/fernandodilland/evenbench) sur un ordinateur ayant une autre charge
légère : `cargo bench`.

## Comment il est testé

Les succès sont les mêmes, et non semblables, que ceux du crate `lru` avec chaque capacité,
sur des milliers de suites aléatoires d'accès, de suppressions et de remises à zéro. Ils
correspondent aussi aux résultats publiés des chaînes de référence de Belady et de
*Operating System Concepts*.

La méthode vient de [Mattson et autres (1970)](https://doi.org/10.1147/sj.92.0078), avec le comptage de
[Bennett et Kruskal (1975)](https://doi.org/10.1147/rd.194.0353).

## Version minimale de Rust prise en charge

Rust 1.88. Le crate n'a aucune dépendance.

## Contribuer

Les signalements de bugs, les idées et les pull requests sont les bienvenus.
Lisez d'abord [CONTRIBUTING.md](../CONTRIBUTING.md), et utilisez les
[Discussions](https://github.com/fernandodilland/cachefit/discussions) pour
vos questions.

## Licence

[cachefit](https://github.com/fernandodilland/cachefit) est distribué
sous la [licence MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).

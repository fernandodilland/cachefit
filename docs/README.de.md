# cachefit

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · **Deutsch** · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/cachefit?style=social&logo=rust)](https://crates.io/crates/cachefit)
[![crates.io downloads](https://img.shields.io/crates/d/cachefit?style=social&logo=rust)](https://crates.io/crates/cachefit)
[![docs.rs](https://img.shields.io/docsrs/cachefit?style=social&logo=docsdotrs)](https://docs.rs/cachefit)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/cachefit/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/cachefit/actions/workflows/ci.yml)
[![Paper](https://img.shields.io/badge/paper-10.5281%2Fzenodo.25804663-blue?style=social&logo=doi)](https://doi.org/10.5281/zenodo.25804663)

Wie groß sollte dein Cache sein? Die exakte Trefferquote eines LRU-Caches für alle Größen auf
einmal, anhand der Schlüssel, die du abfragst.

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

Es simuliert nicht einen Cache nach dem anderen. Ein Durchlauf über die Schlüssel beantwortet
die Frage für alle.

## Verwendung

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

| Um | Nimm |
|---|---|
| Die Treffer einer Kapazität zu erfahren | `hits`, `hit_ratio` |
| Die Kapazität für eine Trefferquote zu erfahren | `capacity_for` |
| Die Kurve zu zeichnen oder zu sehen, wo sie nicht mehr wächst | `points` |
| Zu zählen, dass ein Eintrag ungültig wird | `remove` |
| Die Fehltreffer eines anfangs leeren Caches wegzulassen | `reset_counts` |

Um es mit einer Datei auszuprobieren, die in jeder Zeile einen Schlüssel hat, etwa den Pfaden
eines Zugriffsprotokolls:

```sh
cargo run --release --example log keys.txt
```

## Die Größe wählen

Mehr Kapazität bringt nie weniger Treffer, aber ab einem Punkt kaum noch mehr. Wenn du
weißt, was ein Fehltreffer und ein Eintrag kosten, ist die beste Kapazität einer der
`points`:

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

## Artikel

Der Beweis, dass die Treffer exakt sind, und eine Schranke für den Fehler, wenn man sie nur
aus einem Teil der Schlüssel schätzt, stehen in einem Preprint von
[Fernando Dilland](https://orcid.org/0009-0009-4639-2082): ["An Error Bound for Sampled Miss-Ratio Curves of LRU Caches"](https://doi.org/10.5281/zenodo.25804663), 2026 (auf Englisch).

Um den Artikel oder dieses Crate zu zitieren, verwende [CITATION.cff](../CITATION.cff).

## Bevor du es verwendest

- **Es ist exakt für LRU, und nur für LRU.** Andere Strategien, wie TinyLFU, das `moka`
  standardmäßig verwendet, behalten andere Einträge. Für sie ist es ein Anhaltspunkt.
- **Es zählt Einträge, keine Bytes**, und Einträge laufen nicht mit der Zeit ab. Rufe
  `remove` auf, wenn dein Programm einen ungültig macht.
- **Nimm echte Zugriffe**, in ihrer Reihenfolge und in ausreichender Zahl. Ein paar Minuten
  in der Nacht sagen nicht, was mittags geschieht.
- **Es ist zum Messen da.** Es speichert jeden verschiedenen Schlüssel. Bei
  `u64`-Schlüsseln sind das jeweils zwischen 28 und 48 Bytes, samt Schlüssel, und bis zu
  59, während die Tabelle wächst. Bei größeren Schlüsseln ist es mehr: Sind sie lang,
  gib ihm einen Hash davon.
- **Wenn du Millionen von Schlüsseln entfernst, wird es langsamer**, weil seine Tabelle
  nicht schrumpft. Mit 100 Schlüsseln, nach dem Entfernen von zehn Millionen, dauerte
  jeder Zugriff 1,6 µs statt 28 ns. Die Treffer bleiben exakt.
- **Es wird nicht zwischen Threads geteilt.** Setze es hinter einen `Mutex`, oder zeichne die
  Schlüssel auf und lies sie später.

## Kosten

| | Ein Durchlauf von `cachefit` | 1 Kapazität | 20 Kapazitäten |
|---|---|---|---|
| 100.000 Zugriffe auf bis zu 10.000 Schlüssel | 5,8 ms | 1,6 ms | 38 ms |
| 1.000.000 Zugriffe auf bis zu 1.000.000 Schlüssel | 101 ms | 77 ms | 1.210 ms |

Die anderen Spalten simulieren jede Kapazität mit dem Crate [`lru`](https://crates.io/crates/lru). Für eine einzige Kapazität
ist das schneller. Gemessen mit [evenbench](https://github.com/fernandodilland/evenbench) auf einem Computer mit etwas anderer Last:
`cargo bench`.

## Wie es getestet wird

Die Treffer sind bei jeder Kapazität gleich denen des Crates `lru`, nicht nur ähnlich, über
Tausende zufälliger Folgen von Zugriffen, Entfernungen und Zurücksetzungen. Sie stimmen auch
mit den veröffentlichten Ergebnissen der Referenzfolgen von Belady und aus *Operating System
Concepts* überein.

Die Methode stammt von [Mattson und anderen (1970)](https://doi.org/10.1147/sj.92.0078), mit der Zählung von
[Bennett und Kruskal (1975)](https://doi.org/10.1147/rd.194.0353).

## Minimal unterstützte Rust-Version

Rust 1.88. Das Crate hat keine Abhängigkeiten.

## Mitwirken

Fehlerberichte, Ideen und Pull Requests sind willkommen. Lies zuerst
[CONTRIBUTING.md](../CONTRIBUTING.md) und nutze die
[Discussions](https://github.com/fernandodilland/cachefit/discussions) für
Fragen.

## Lizenz

[cachefit](https://github.com/fernandodilland/cachefit) wird unter der
[MIT-Lizenz](../LICENSE) veröffentlicht.
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).

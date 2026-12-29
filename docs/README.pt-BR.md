# cachefit

[English](../README.md) · [Español](README.es.md) · **Português** · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/cachefit?style=social&logo=rust)](https://crates.io/crates/cachefit)
[![crates.io downloads](https://img.shields.io/crates/d/cachefit?style=social&logo=rust)](https://crates.io/crates/cachefit)
[![docs.rs](https://img.shields.io/docsrs/cachefit?style=social&logo=docsdotrs)](https://docs.rs/cachefit)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/cachefit/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/cachefit/actions/workflows/ci.yml)

Que tamanho o seu cache deve ter? A taxa de acertos exata de um cache LRU para todos os
tamanhos de uma vez, a partir das chaves que você pede.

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

Ele não simula um cache após o outro. Uma única passagem pelas chaves responde por todos.

## Uso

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

| Para | Use |
|---|---|
| Saber os acertos de uma capacidade | `hits`, `hit_ratio` |
| Saber a capacidade para uma taxa de acertos | `capacity_for` |
| Desenhar a curva, ou ver onde ela para de crescer | `points` |
| Contar que uma entrada é invalidada | `remove` |
| Deixar de fora as falhas de um cache que começa vazio | `reset_counts` |

Para experimentar com um arquivo que tenha uma chave em cada linha, como os caminhos de um
log de acessos:

```sh
cargo run --release --example log keys.txt
```

## Como escolher o tamanho

Mais capacidade nunca dá menos acertos, mas em algum ponto quase não dá mais. Se você sabe
quanto custam uma falha e uma entrada, a melhor capacidade é um dos `points`:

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

## Antes de usar

- **É exato para LRU, e só para LRU.** Outras políticas, como a TinyLFU que o `moka` usa por
  padrão, mantêm outras entradas. Para elas, é uma orientação.
- **Conta entradas, não bytes**, e as entradas não expiram com o tempo. Chame `remove`
  quando o seu programa invalidar uma.
- **Use acessos reais**, na ordem deles e em quantidade suficiente. Alguns minutos da noite
  não dizem o que acontece ao meio-dia.
- **É para medir.** Guarda cada chave diferente. Com chaves `u64`, são entre 25 e 50 bytes a
  mais para cada uma, e mais com chaves maiores. Se forem longas, dê a ele um hash delas.
- **Não é compartilhado entre threads.** Coloque-o atrás de um `Mutex`, ou registre as
  chaves e leia-as depois.

## Custo

| | Uma passagem do `cachefit` | 1 capacidade | 20 capacidades |
|---|---|---|---|
| 100.000 acessos a até 10.000 chaves | 5,8 ms | 1,6 ms | 38 ms |
| 1.000.000 de acessos a até 1.000.000 de chaves | 101 ms | 77 ms | 1.210 ms |

As outras colunas simulam cada capacidade com o crate [`lru`](https://crates.io/crates/lru). Para saber uma só capacidade,
isso é mais rápido. Medido com [evenbench](https://github.com/fernandodilland/evenbench) em um computador com alguma outra carga: `cargo bench`.

## Como é testado

Os acertos são iguais, não parecidos, aos do crate `lru` com cada capacidade, em milhares de
sequências aleatórias de acessos, remoções e reinícios. Também coincidem com os resultados
publicados das sequências de referência de Belady e de *Operating System Concepts*.

O método é de [Mattson e outros (1970)](https://doi.org/10.1147/sj.92.0078), com a contagem de
[Bennett e Kruskal (1975)](https://doi.org/10.1147/rd.194.0353).

## Versão mínima de Rust suportada

Rust 1.88. O crate não tem dependências.

## Como contribuir

Relatos de bugs, ideias e pull requests são bem-vindos. Leia primeiro o
[CONTRIBUTING.md](../CONTRIBUTING.md) e use as
[Discussions](https://github.com/fernandodilland/cachefit/discussions) para
perguntas.

## Licença

O [cachefit](https://github.com/fernandodilland/cachefit) é distribuído
sob a [licença MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).

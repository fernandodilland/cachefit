# cachefit

[English](../README.md) · **Español** · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/cachefit?style=social&logo=rust)](https://crates.io/crates/cachefit)
[![crates.io downloads](https://img.shields.io/crates/d/cachefit?style=social&logo=rust)](https://crates.io/crates/cachefit)
[![docs.rs](https://img.shields.io/docsrs/cachefit?style=social&logo=docsdotrs)](https://docs.rs/cachefit)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/cachefit/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/cachefit/actions/workflows/ci.yml)
[![Paper](https://img.shields.io/badge/paper-10.5281%2Fzenodo.25804663-blue?style=social&logo=doi)](https://doi.org/10.5281/zenodo.25804663)

¿De qué tamaño debe ser tu caché? La tasa de aciertos exacta de una caché LRU para todos
los tamaños a la vez, a partir de las claves que pides.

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

No simula una caché tras otra. Una sola pasada por las claves responde por todas.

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

| Para | Usa |
|---|---|
| Saber los aciertos de una capacidad | `hits`, `hit_ratio` |
| Saber la capacidad para una tasa de aciertos | `capacity_for` |
| Dibujar la curva, o ver dónde deja de crecer | `points` |
| Contar que una entrada se invalida | `remove` |
| No contar los fallos de una caché que empieza vacía | `reset_counts` |

Para probarla con un archivo que tenga una clave en cada línea, como las rutas de un
registro de accesos:

```sh
cargo run --release --example log keys.txt
```

## Cómo elegir el tamaño

Más capacidad nunca da menos aciertos, pero llega un punto en que casi no da más. Si sabes
cuánto cuestan un fallo y una entrada, la mejor capacidad es uno de los `points`:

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

## Artículo

La demostración de que los aciertos son exactos y un límite para el error cuando se estiman
con solo una parte de las claves están en un preprint de
[Fernando Dilland](https://orcid.org/0009-0009-4639-2082): ["An Error Bound for Sampled Miss-Ratio Curves of LRU Caches"](https://doi.org/10.5281/zenodo.25804663), 2026 (en inglés).

Para citar el artículo o esta librería, usa [CITATION.cff](../CITATION.cff).

## Antes de usarla

- **Es exacta para LRU, y solo para LRU.** Otras políticas, como la TinyLFU que `moka` usa
  por defecto, conservan otras entradas. Para ellas es una guía.
- **Cuenta entradas, no bytes**, y las entradas no caducan con el tiempo. Llama a `remove`
  cuando tu programa invalide una.
- **Usa accesos reales**, en su orden y en cantidad suficiente. Unos minutos de la noche
  no dicen lo que pasa a mediodía.
- **Es para medir.** Guarda cada clave distinta. Con claves `u64`, son entre 28 y 48
  bytes por cada una, contando la clave, y hasta 59 mientras la tabla crece. Con claves
  más grandes son más: si son largas, dale un hash de ellas.
- **Si quitas millones de claves, se vuelve más lenta**, porque su tabla no se encoge.
  Con 100 claves, después de quitar diez millones, cada acceso tardó 1.6 µs en vez de 28
  ns. Los aciertos siguen siendo exactos.
- **No se comparte entre hilos.** Ponla detrás de un `Mutex`, o registra las claves y
  léelas después.

## Costo

| | Una pasada de `cachefit` | 1 capacidad | 20 capacidades |
|---|---|---|---|
| 100,000 accesos a hasta 10,000 claves | 5.8 ms | 1.6 ms | 38 ms |
| 1,000,000 de accesos a hasta 1,000,000 de claves | 101 ms | 77 ms | 1,210 ms |

Las otras columnas simulan cada capacidad con la crate
[`lru`](https://crates.io/crates/lru). Para conocer una sola capacidad, eso es más rápido.
Medido con [evenbench](https://github.com/fernandodilland/evenbench) en una computadora con
algo de carga: `cargo bench`.

## Cómo se prueba

Los aciertos son iguales, no parecidos, a los de la crate `lru` con cada capacidad, en
miles de secuencias al azar de accesos, borrados y reinicios. También coinciden con los
resultados publicados de las secuencias de referencia de Belady y de *Operating System
Concepts*.

El método es de [Mattson y otros (1970)](https://doi.org/10.1147/sj.92.0078), con el conteo
de [Bennett y Kruskal (1975)](https://doi.org/10.1147/rd.194.0353).

## Versión mínima de Rust

Rust 1.88. La biblioteca no tiene dependencias.

## Cómo contribuir

Los reportes de errores, las ideas y los pull requests son bienvenidos. Primero lee
[CONTRIBUTING.md](../CONTRIBUTING.md), y usa
[Discussions](https://github.com/fernandodilland/cachefit/discussions) para las preguntas.

## Licencia

[cachefit](https://github.com/fernandodilland/cachefit) se publica bajo la [licencia MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).

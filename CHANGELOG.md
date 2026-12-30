# Changelog

All notable changes to this project are documented here. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres
to [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [1.0.1] - 2026-12-30

### Added

- The paper with the proofs and the tests, in the README and in `CITATION.cff`.

### Changed

- The README and the documentation have the memory for each key as measured. The README also says that removing millions of keys makes it slower.

## [1.0.0] - 2026-12-29

First release.

### Added

- `LruCurve`, with the hits of every capacity and the capacity for a hit ratio.
- Removed entries, and counts that can start again without forgetting the keys.

[Unreleased]: https://github.com/fernandodilland/cachefit/compare/v1.0.1...HEAD
[1.0.1]: https://github.com/fernandodilland/cachefit/compare/v1.0.0...v1.0.1
[1.0.0]: https://github.com/fernandodilland/cachefit/releases/tag/v1.0.0

# Public API baseline against `v0.9.0`

<!-- A dated record: its commands keep the spellings of the binaries it records. -->

This record fixes the public Rust API baseline for the 0.10.0 work. It covers the four crates of ruling
[0008](https://github.com/GregoryGelfond/zetesis/blob/main/docs/rulings/0008-preserve-0.9.0.md) Ruling 7 (`zetesis`, `zetesis-solve`, `zetesis-engine`,
`zetesis-cli`), and the four crate roots the 0.10.0 plan changes (`zetesis-ferraris`, `zetesis-algebra`,
`zetesis-stable`, `zetesis-themelios`). Ruling 0008's rustdoc-JSON machine check does not exist yet, so this
is the interim baseline.

Two tools are needed, because each misses what the other finds.

- `cargo semver-checks` compares item kinds, signatures and types.
- `cargo public-api` lists every importable path, re-exports included. A listing diff shows a removed path.

## Commands

From the repository root, with `v0.9.0` and the head each in its own checkout:

```sh
cargo semver-checks --baseline-rev v0.9.0 \
  -p zetesis -p zetesis-solve -p zetesis-engine -p zetesis-cli

cargo +nightly-2026-12-04 public-api -p <package> -s --color never > <package>.txt
```

`-s` omits blanket implementations only; auto-trait and derived implementations stay listed. Default
features are used, as a git consumer receives them.

## Identities

| Item | Value |
| --- | --- |
| Baseline | `v0.9.0`, commit `7da81a06c8666c699803442fd0a896a3248b55d4` |
| Head | `678f57353` (0.10.0 integration branch) |
| Host | Apple M4 Pro, macOS 27.2.1 |
| `cargo-semver-checks` | 0.52.0, on rustc 1.97.1 |
| `cargo-public-api` | 0.53.0, on rustc 1.102.0-nightly (`5989b83b125120725b75332ca63d15fe93c912dd`, 2026-12-03), toolchain `nightly-2026-12-04` |

## Results

`cargo semver-checks`: each of the four crates passes 208 checks, with 71 skipped, and reports "no semver
update required".

`cargo public-api`: the head's listing is byte-identical to the `v0.9.0` listing for all eight crates, as far
as the listings resolve paths (see Limits for the facade's prelude). The `v0.9.0` listings are
retained; each crate name links to its listing:

| Crate | Lines | SHA-256 |
| --- | ---: | --- |
| [`zetesis`](api-v0.9.0/zetesis.txt) | 31 | `dca59b988f2c2e55cedf02dd6236de0ec572dcd380ea67349eb151c7ad158840` |
| [`zetesis-solve`](api-v0.9.0/zetesis-solve.txt) | 1902 | `72a24398c5e396e0e490b3d424fe36757d210a50798a422c764eeeae4c1ea217` |
| [`zetesis-engine`](api-v0.9.0/zetesis-engine.txt) | 131 | `95774a662e65a28f9e9069da4438f6ea791527fc143ca4653e90c8bbc6effe88` |
| [`zetesis-cli`](api-v0.9.0/zetesis-cli.txt) | 1037 | `0248ac3aa0c90862becb5649c5fac79bdd49813b0ca48e0a06156b06c45e8701` |
| [`zetesis-ferraris`](api-v0.9.0/zetesis-ferraris.txt) | 4089 | `4b6a2c8f3c3908fa18d7cb97b096ed973c264015eb154d721804146bec3fd88e` |
| [`zetesis-algebra`](api-v0.9.0/zetesis-algebra.txt) | 1821 | `58ac9e3ec73f0ba01b2f24af1e04c519b74e81ed316678cda41534b1afb6b0e4` |
| [`zetesis-stable`](api-v0.9.0/zetesis-stable.txt) | 1207 | `e3737dfcd6ab31eaa41fe8d13e598c22123aaadda7967982daad2410d1e1e190` |
| [`zetesis-themelios`](api-v0.9.0/zetesis-themelios.txt) | 3880 | `ac470f76e8886c684a1ab5c3f4dbc4a3440a94416bb629138a2e7ccbdfcf25df` |

The facade's listing names its re-exports as importable paths, for example `pub use zetesis::Solver` and
`pub use zetesis::Program`. The [0012 survey](survey-0012.md)'s listing gave definition paths and omitted
these.

## What each tool detects

Three removals from the facade were made in a scratch change and then reverted:

| Change | `cargo semver-checks` | `cargo public-api` listing diff |
| --- | --- | --- |
| `Solver` removed from `pub use zetesis_engine::{…}` | not run: the facade no longer compiles, because it uses `crate::Solver` | not run |
| `SymbolStop` removed from the same list | passes: "no semver update required" | `pub use zetesis::SymbolStop` removed |
| `pub use themelios_query as query;` removed | passes: "no semver update required" | `pub use zetesis::query` removed |

Each of the last two removals breaks a consumer that imports the removed path, and only the listing diff
shows it. `SymbolStop` stays reachable as `zetesis::engine::SymbolStop`, and `query` re-exports an external
crate. An API check for ruling 0008 therefore needs both tools: semver-checks for signatures and types, and
the listing diff for paths.

## Limits

- The facade's prelude re-exports four external preludes by glob. The listing records each glob as written,
  for example `pub use zetesis::prelude::<<themelios_solve::prelude::*>>`, and not the paths it brings in,
  such as `zetesis::prelude::Agent`. If an item leaves one of those preludes, the listing stays
  byte-identical while a consumer that imports the item stops compiling. Such a change arrives only through
  the reviewed `themelios` pin, and the facade's consumer fixture compiles one `use z::prelude::*` test, but
  neither names every item. The listing diff therefore does not cover the glob-imported paths; a resolved
  listing of them is part of ruling 0008's machine check, which does not exist yet.
- Default features only. `gpu` is a default of `zetesis-solve` and `zetesis-cli`, so their GPU items are
  listed. Items behind non-default features, and the surface of the CPU build (`--no-default-features`), are
  not listed separately.
- The Linux run has not been made. Neither listing depends on the host except through `cfg` conditions.

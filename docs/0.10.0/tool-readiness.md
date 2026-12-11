# Tool readiness for 0.10.0

The tools the 0.10.0 work packages use, as checked on 2026-12-10. The host is
an Apple M4 Pro under macOS 27.2 (arm64). Linux is out of scope for now: one
Linux run exists, recorded below.

## Gate tools

| Tool | Version | Used by | State |
| --- | --- | --- | --- |
| Rust | 1.97.1 (`8bab26f4f`) | every Cargo gate | selected by `rust-toolchain.toml` |
| cargo-llvm-cov | 0.8.7 | `check.sh coverage` | ready; the gate requires exactly 0.8.7 |
| llvm-tools component | 1.97.1 | coverage, LCOV export | ready |
| clingo | 5.8.3 | `check.sh oracle` | ready; `CLINGO` and the `clingo` on `PATH` must be the same file |
| Lean | 4.33.1, through elan 4.5.0 | `check.sh proofs` | ready; elan selects it from `proofs/lean-toolchain` |
| mdBook | 0.5.4 | `check.sh book` | ready |
| jq | 1.7.1 | `scripts/byte-identity.sh` | ready |

`scripts/check.sh full` passed at `41ee08cbc` in split form: portable, book,
oracle and proofs; then `cargo clean`; then coverage and the compatibility
report. The `target/` directory reached 21.0 GiB after the book step,
over the 20 GiB host-local limit this Mac holds for the 0.10.0 work (ruling
0012 sets no fixed cap), so a run here needs one more `cargo clean`, between
portable and book. The size an uninterrupted `check.sh full` leaves, which
ruling 0012 §8 compares, is not yet measured on this host.

## Survey and review tools

| Tool | Version | Use | State |
| --- | --- | --- | --- |
| cargo-semver-checks | 0.52.0 | API diff against `v0.9.0` | ready; misses removed re-exports and items: [API baseline](../book/reference/observations/api-baseline-v0.9.0.md) |
| cargo-public-api | 0.53.0 | API listing diff | ready; the listing diff is the check of record |
| cargo-machete | 0.10.1 | unused dependencies | ready |
| cargo-udeps | 0.1.61 | unused dependencies | ready with `+nightly-2026-12-04` |
| Rust nightly | 2026-12-04 (1.102.0-nightly, `5989b83b`) | udeps, public-api | the survey's nightly |
| cargo-mutants | 27.1.0 | mutation testing | installed, not yet run here |
| crapper | 0.1.0 (`fdd0c013`) | CRAP over coverage LCOV | ready; give it only the files the LCOV holds |
| dryer | 0.1.0 (`ad371d46`) | duplicate-code pairs | ready with Python 3.12 and tree-sitter-language-pack 1.29.0 |
| mutator | 0.1.0 (`264dc965`) | mutation testing | installed, not yet run here |
| semgrep | 1.188.0 | repository rules in `.semgrep/` | ready |
| samply | 0.13.1 | sampling profiles | installed, not yet run here |
| hyperfine | 2.0.0 | timing | installed, not yet run here |

crapper scores a source file absent from the LCOV as 0 percent covered.
`cargo llvm-cov` leaves out test modules (`tests.rs`, `*_tests.rs`), files
under `examples/` directories, and the excluded `*-support` crates. A run over
all sources therefore puts those files at the top of the report, so pass
crapper the LCOV's own file list. At `41ee08cbc` the LCOV holds 909 of the
1,672 source files under `crates/*/src`.

## Absent on this host

- valgrind, and iai-callgrind, which ruling 0012 names and which needs
  valgrind: not available on macOS arm64. The repository has no iai-callgrind
  benchmarks yet.
- xctrace: needs a full Xcode install.
- Device coverage (`coverage --metal`) and `check.sh hardware`: not run. GPU
  device code is at 0 percent in the CPU coverage population, so its CRAP
  scores are not meaningful yet.

## Linux

One run of `scripts/check.sh portable` at `678f57353` on a hosted x86_64 runner
(4 CPUs, 15.6 GiB, Rust 1.97.1) exited 0: 13,205 tests passed, 0 failed,
322 ignored. That run did not exercise the other gates. The runner is
third-party, so its timings and sizes are not measurements.

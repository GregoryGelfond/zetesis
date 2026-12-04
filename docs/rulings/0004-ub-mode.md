# 0004 `check.sh ub`: Miri and AddressSanitizer

**Status:** Accepted

**Date:** 2026-12-04

## Decision

Card: "Undefined-behavior checks in zetesis?", 2026-12-04 8:49 AM America/Chicago
Asked: Undefined-behavior checks in zetesis? Options: "ub mode: Miri + ASan, gates releases (recommended)" / "Miri
only, run manually" / "None, the unsafe ban is enough"
Picked: "ub mode: Miri + ASan, gates releases (recommended)"
Meaning: recommendation he selected, prepared by Chief of Staff and Zetesis Architect: add a `ub` mode
to `check.sh` (Miri on non-GPU crates, AddressSanitizer on Linux), gating releases and run on a CI
schedule.

## Context

Nothing in the repository checks for undefined behavior: no Miri, no sanitizer, no `cargo-careful`
(`scripts/check.sh` has the modes `portable`, `coverage`, `oracle`, `proofs`, `book`, `hardware` and `full`, line 6).

Own code gives little for UB to hide in. `unsafe_code = "deny"` is in the workspace lint table
(`Cargo.toml:23`); 16 crates also `#![forbid(unsafe_code)]`, `zetesis-cli` `#![deny(unsafe_code)]`
(`src/lib.rs:16`), and the remaining five inherit the workspace deny. The one `unsafe` block is the macOS
`sysctlbyname` call: `crates/zetesis-cli/src/options.rs:307–341`, `#[expect(unsafe_code)]` at `309`, its
`SAFETY` argument at `325–331`, registered in the audit's exception list
(`crates/zetesis-maintenance/tests/integration/authored_lints.rs`, `EXCEPTIONS`).

The exposure is therefore in dependencies that use `unsafe` and that the solver executes at scale: `rayon`
(the grounding and region workers), `hashbrown`, `self_cell` (workspace dependencies, `Cargo.toml:63–67`) and
the standard library's abstractions, and on the GPU path `wgpu` and `bytemuck` (`70–71`). Miri and
AddressSanitizer test that exposure by running our tests through it. Miri's scheduler exploration also finds
data races and invalid aliasing that a single native run does not.

## Ruling

1. **`scripts/check.sh ub` is a mode.** Its usage line gains `ub`, with `ub [--miri|--asan]`. With no option
   it runs every check the host supports and says which it skipped.
2. **Miri runs on the non-GPU crates**, read from the crate graph, with `zetesis-solve` built
   `--no-default-features`: `zetesis-algebra`, `zetesis-core`, `zetesis-backend`, `zetesis-domain`,
   `zetesis-objective`, `zetesis-ferraris`, `zetesis-stable`, `zetesis-themelios`, `zetesis-solve`,
   `zetesis-engine`, `zetesis-presentation`, `zetesis-telemetry` and the facade `zetesis`. Excluded, with
   reason: `zetesis-wgpu` and the `gpu` feature (device drivers, FFI Miri cannot interpret), `zetesis-cli`,
   `zetesis-bench`, `zetesis-validation` and `zetesis-maintenance` (they spawn processes, which Miri refuses),
   and the `*-support` crates (test code only). Unit tests and integration tests run; doctests are excluded for
   speed.
3. **AddressSanitizer runs on Linux** over the same non-GPU selection `portable` already uses for the CPU
   profile (`-p zetesis-cli -p zetesis-solve -p zetesis-engine -p zetesis --no-default-features`) and the
   non-GPU library crates, on a pinned nightly with `-Zsanitizer=address` and leak detection on. GPU tests are
   excluded: a driver's allocations are not ours to fix.
4. **A pinned nightly, for `ub` only.** Miri and sanitizers need nightly. The mode invokes
   `cargo +$UB_NIGHTLY …` with a dated nightly recorded in `scripts/check.sh` and in CI, with the `miri` and
   `rust-src` components. Bumping it is a reviewed change. The project toolchain (`rust-toolchain.toml`,
   1.97.1) and every release build are unaffected.
5. **It gates releases, locally.** A release is tagged only from a commit on which a local `scripts/check.sh ub` run
   passed, the floor of [0000](0000-standing-rulings.md#the-local-floor). A hosted run is not required and does not
   stand in for it. CONTRIBUTING's
   release section names it beside the other gates, and the release notes' qualification statement names its
   result and the nightly used. A host that cannot run it does not waive it.
6. **A hosted schedule runs when available.** When hosted minutes are available, a workflow runs
   `scripts/check.sh ub` weekly and on demand (`workflow_dispatch`), not on every push or pull request. Suggested
   cadence: Sundays at 07:00 UTC, so a regression surfaces within a week and before the next release candidate. It
   corroborates the local run: a missing scheduled run blocks nothing, and a red one is a finding to fix, never to
   override.
7. **Seeds and flags are explicit.** Miri runs with `-Zmiri-strict-provenance -Zmiri-symbolic-alignment-check`,
   and the concurrent crates (`zetesis-algebra`, `zetesis-solve`, `zetesis-engine`) with several scheduler seeds
   (`-Zmiri-many-seeds`). Property tests use a reduced case count under Miri. A test too slow for Miri is
   skipped with an `#[ignore]` reason that begins `exceeds Miri's budget:`, a resource category the
   `ignored_tests` audit (CONTRIBUTING) gains. A skip is never silent.
8. **The `sysctlbyname` block** is `cfg(target_os = "macos")`, so neither Miri nor ASan on Linux compiles it, and
   Miri cannot interpret the foreign call. It stays the one registered `unsafe` exception, justified by its
   `SAFETY` argument and checked by `the_kernel_reading_matches_the_system_sysctl`
   (`crates/zetesis-cli/src/options/tests.rs:44–57`), which `portable` runs on macOS. `ub` prints that this block
   is outside its coverage. No sanitizer exception or suppression file is added for it. Running ASan on macOS is
   not required by this ruling.

## Consequences

- Release qualification gains a real UB signal. Miri's cost is slowness, so a scheduled or on-demand run, not every push,
  carries it.
- Tests become Miri-aware only where they are too slow, and the reason is audited.
- A failing `ub` run blocks a release until the cause is fixed or shown to be a dependency bug with a
  recorded upstream issue and a pinned workaround. It is never silenced.
- `ub` is **not** added to `full`, which stays the local everything-but-GPU run, so its runtime does not change.

## 0.9.0 compatibility

Not breaking. This is tooling: a new `check.sh` mode, an optional scheduled workflow and a CONTRIBUTING paragraph. It adds a
nightly toolchain for that mode only and changes no crate, feature or release build. The `v0.9.0` tag keeps its
own `check.sh` ([0008](0008-preserve-0.9.0.md)).

## Implementation notes

For Forge, in order, each a scoped PR:

1. `scripts/check.sh`: add `ub` to the usage string (line 6), the mode `case` (line 19) and the option check
   (lines 11–18); implement `--miri` and `--asan`. Acceptance: `scripts/check.sh ub --miri` passes on Linux and
   macOS; `scripts/check.sh ub --asan` passes on Linux and is reported skipped on macOS.
2. A detection canary: a standalone package, outside the main workspace like `validation/reference`, containing one
   test with deliberate UB, run by `ub`. The mode requires Miri to fail on it, so a mode that stopped detecting
   would fail. Acceptance: with the canary present `ub` passes only when Miri reports the UB.
3. The Miri-skip category in the `ignored_tests` audit and its test. Acceptance: `scripts/check.sh portable`
   passes with a test carrying an `exceeds Miri's budget:` reason and fails without a reason.
4. `.github/workflows/ub.yml`: `schedule` (weekly) and `workflow_dispatch`, pinned actions like `checks.yml`,
   the pinned nightly. Acceptance: the workflow has no `pull_request` trigger; when hosted minutes are available, a
   manual run is green.
5. CONTRIBUTING: the release gate and the `ub` mode in "Verification and review"; `AGENTS.md`'s command table
   gains the row. Acceptance: the documentation link check passes.

# 0007 Coverage on macOS, one floor from one report

**Status:** Accepted. One interpretation inside it, marked below, is the drafter's and is offered for the
owner's confirmation.

**Date:** 2026-12-04

## Decision

Card: "Should zetesis CI on macOS match Linux?", 2026-12-04 8:50 AM America/Chicago
Asked: Should zetesis CI on macOS match Linux?
Picked: "Coverage on macOS too, one floor (recommended)"
Meaning: recommendation he selected, prepared by Chief of Staff and Zetesis Architect: run coverage on
macOS too, with one floor from a single report, and keep proofs and book on Ubuntu.

## Context

**Where coverage runs.** Hosted CI runs the `gate` job (`scripts/check.sh portable`) on `ubuntu-latest` and
`macos-latest`. The `coverage`, `book` and `proofs` jobs run on `ubuntu-latest` only
(`.github/workflows/checks.yml:21–26`, `41–81`, `83–120`). The 0.9.0 coverage numbers were measured on macOS.

**Two reports, one number.** `scripts/coverage.sh` builds two separately instrumented profiles and gates **each**
against the same committed floor, `scripts/coverage-floor.txt`, currently 91:

| Profile | Population | 0.9.0 result | Gate |
| --- | --- | --- | --- |
| `workspace` | The whole workspace, `--all-features` | 94.132743% (macOS) | `--fail-under-lines "$floor"`, `coverage.sh:188–194` |
| `cli-cpu` | `zetesis-cli`, `zetesis-solve`, `zetesis-engine`, `zetesis`, `--no-default-features` | 91.952473% | same floor, `coverage.sh:197–203` |

The release record says the two populations "are not merged"
(`docs/book/reference/cpu-0.9.0-release.md:305–314`). The README badge shows the workspace number, "94.13%
(macOS)" (`README.md:9`). `scripts/coverage-ratchet.sh` lets the floor rise and never fall.

**The apparent conflict.** "The floor is 91 but the badge says 94.13%" is not a contradiction: the floor is a
minimum that a change must not go below, and the badge is a measured value. They are easy to confuse because
two reports are measured and one number gates both. A published claim must "identify its measured source
revision, profile and backend scope" (CONTRIBUTING, repository presentation).

## Ruling

1. **Coverage runs on macOS as well as Linux, and the local runs enforce the floor.** A local
   `scripts/check.sh coverage` run on macOS and on Linux, part of `scripts/check.sh full`, is what enforces the floor
   ([0000](0000-standing-rulings.md#the-local-floor)). The hosted `coverage` job runs on a matrix of `ubuntu-latest`
   and `macos-latest`, each running `scripts/coverage.sh gate` and the committed-floor ratchet, with its reports
   retained as artifacts named for the host. It is optional corroboration when hosted minutes are available, not
   the gate.
2. **One floor.** `scripts/coverage-floor.txt` stays the single floor, 91, unchanged. It applies identically on
   each host. It is raised only through the existing ratchet, and never lowered.
3. **From a single report: the workspace `--all-features` report.** That report alone gates, in the local run on each host. It is
   the authoritative report because it contains every line of every crate the workspace builds (the CPU
   profile's four crates are a subset of it), it is the one the badge and release record already state, and it
   is the only profile that can include the Metal- or Vulkan-compiled code and their reviewed physical tests.
   *Interpretation to confirm:* the decision says "a single report". This ruling reads it as this one, which
   means the `cli-cpu` profile stops being a second gate. It may stay as a measured, non-gating report. See the
   consequence below.
4. **The host of record for claims is macOS.** The badge, release notes and release record cite the macOS
   workspace report, and say whether `scripts/check.sh coverage --metal` was used, as CONTRIBUTING requires. The
   Ubuntu report is held to the same floor but is not the cited value, because its platform code differs (Vulkan, not
   Metal). Hosted macOS runners run `coverage gate` without `--metal`. The physical selection stays a local
   hardware stage ([0000](0000-standing-rulings.md) S5).
5. **Proofs and the book stay on Ubuntu.** `proofs` and `book` jobs are unchanged. They do not depend on the host
   OS, and the Lean toolchain installation is pinned for Linux.

## Consequences

- **A population leaves the gate.** The `cli-cpu` profile exercises code compiled only without the `gpu`
  feature (the front shim and CPU-only paths). The all-features workspace report cannot count lines that exist
  only in a build with `gpu` off. Before the second gate is dropped, Forge measures that set (lines in
  `cfg(not(feature = "gpu"))` regions of the four crates). If it is non-empty, the single report must include
  those lines, either as one merged report if `cargo-llvm-cov` 0.8.7 can merge the two builds (its `report`
  rejects feature flags, `coverage.sh:91–92`, so this must be shown, not assumed), or the loss is recorded here
  by the owner. This is the only way the ruling can weaken a gate, and it is not done silently.
- Two hosts double the hosted coverage job's cost, which matters while hosted minutes are limited. The hosted job is
  optional, so the local macOS and Linux runs carry the floor and a hosted macOS number is a cross-check of the
  owner's local measurement.
- The 91 versus 94.13% confusion ends because the README and the release record name the floor and the measured
  value as different things.
- Tests that pin the two-profile schedule change with it
  (`crates/zetesis-maintenance/tests/integration/coverage_workflow.rs`, including
  `portable_profiles_keep_the_exact_separate_schedule` at `9` and `coverage_retains_both_independent_floor_failures`
  at `780`).

## 0.9.0 compatibility

Not breaking. CI and scripts only; no crate, feature or release build changes. The `v0.9.0` tag keeps its workflow
and scripts, and the recorded 0.9.0 numbers (94.132743% workspace, 91.952473% CPU) remain dated records that
describe that release ([0008](0008-preserve-0.9.0.md)). A later badge says which release and host it measures.

## Implementation notes

For Forge, in order, each a scoped PR:

1. Measure the `cfg(not(feature = "gpu"))` line set and test a merged report. Record the result in the PR.
   Acceptance: the PR states whether the single report can include them; if not, the owner decides.
2. `.github/workflows/checks.yml`: matrix `os: [ubuntu-latest, macos-latest]` on the `coverage` job; artifact name
   `${{ matrix.os }}-coverage-${{ github.sha }}`; keep `fetch-depth: 0` and the ratchet step; leave `book` and
   `proofs` on `ubuntu-latest`. Acceptance: when hosted minutes are available, both coverage jobs are green on a PR and a
   macOS run reports the workspace figure; otherwise the local `scripts/check.sh coverage` passes on macOS and
   Linux and the PR says so.
3. `scripts/coverage.sh` and the `coverage_workflow` tests: gate on the workspace report only, keep or drop the
   `cli-cpu` report as step 1 decides, and update `floors.tsv` and the status file accordingly. Acceptance:
   `cargo test -p zetesis-maintenance` passes; lowering `coverage-floor.txt` still fails the ratchet.
4. README and CONTRIBUTING: the badge text names release, profile and host; the floor is described as a floor.
   Acceptance: the documentation link check passes.

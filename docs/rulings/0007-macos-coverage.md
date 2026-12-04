# 0007 Coverage on macOS, one floor from one report

**Status:** Confirmed. Coverage runs on macOS as well as Linux, with one floor from a single report, the
`cli-cpu` profile, enforced by local `scripts/check.sh` on both hosts. The workspace `--all-features` report is
produced and reported and is not a gate.

**Date:** 2026-12-04

## Decision

Card: "Should zetesis CI on macOS match Linux?", 2026-12-04 8:50 AM America/Chicago
Asked: Should zetesis CI on macOS match Linux? Options: "Coverage on macOS too, one floor (recommended)" / "Every
job on both" / "Leave CI as is"
Picked: "Coverage on macOS too, one floor (recommended)"
Meaning: recommendation he selected, prepared by Chief of Staff and Zetesis Architect: run coverage on
macOS too, with one floor from a single report, and keep proofs and book on Ubuntu.

Card: "Gate zetesis coverage on the workspace all-features report alone?", 2026-12-04 10:45 AM America/Chicago
Asked: Gate zetesis coverage on the workspace all-features report alone? Options: "Yes, the workspace report is the
single report" / "No, keep both reports gating"
Picked, typed (no option chosen): "I think we should on some level focus on the CPU work, since I think for zetesis we may have to revisit our use of wgpl and potentially use bespoke backends"
Meaning: operationalization by Zetesis Architect: he did not confirm the workspace `--all-features` report as
the sole gate. The single gating report is the CPU-path report, the `cli-cpu` profile in `scripts/coverage.sh`
(`gpu` feature off). That is still one floor from a single report, consistent with the 8:50 pick, and it is
enforced by local `scripts/check.sh` on macOS and Linux ([0000](0000-standing-rulings.md#the-local-floor)). The
workspace all-features (GPU-inclusive) report is not the authority. It is still produced and reported. Whether
it also gates was left open in this answer and is closed by the card below.

Card: "Should the workspace all-features report also gate zetesis coverage?", 2026-12-04 10:49 AM America/Chicago
Asked: Should the workspace all-features report also gate zetesis coverage? Options: "No: only cli-cpu gates;
workspace is reported, not a gate (recommended)" / "Yes: keep a second, workspace floor as well"
Picked: "No: only cli-cpu gates; workspace is reported, not a gate (recommended)"
Meaning: recommendation he selected, prepared by Zetesis Architect: the workspace `--all-features` report is
produced and reported but is not a gate, and the existing workspace floor check is retired.

## Context

**Where coverage runs.** Hosted CI runs the `gate` job (`scripts/check.sh portable`) on `ubuntu-latest` and
`macos-latest`. The `coverage`, `book` and `proofs` jobs run on `ubuntu-latest` only
(`.github/workflows/checks.yml:21–26`, `41–81`, `83–120`). The 0.9.0 coverage numbers were measured on macOS.
The local floor is [0000](0000-standing-rulings.md#the-local-floor): a local `scripts/check.sh coverage` run,
part of `scripts/check.sh full`, on macOS and on Linux, is what enforces the floor. Hosted coverage jobs are
optional corroboration when minutes are available.

**Two reports, one number.** `scripts/coverage.sh` builds two separately instrumented profiles and today gates
**each** against the same committed floor, `scripts/coverage-floor.txt`, currently 91:

| Profile | Population | 0.9.0 result | Gate today |
| --- | --- | --- | --- |
| `workspace` | The whole workspace, `--all-features` (GPU-inclusive) | 94.132743% (macOS) | `--fail-under-lines "$floor"`, `coverage.sh:188–194` |
| `cli-cpu` | `zetesis-cli`, `zetesis-solve`, `zetesis-engine`, `zetesis`, `--no-default-features` (`gpu` off) | 91.952473% | same floor, `coverage.sh:197–203` |

The release record says the two populations "are not merged"
(`docs/book/reference/cpu-0.9.0-release.md:305–314`). The README badge shows the workspace number, "94.13%
(macOS)" (`README.md:9`). `scripts/coverage-ratchet.sh` lets the floor rise and never fall. The committed 91 is
one number applied to both reports. It sits just under the 0.9.0 `cli-cpu` result and well under the workspace
result, so it is already tight to the CPU report, not taken from the all-features figure.

**The apparent conflict.** "The floor is 91 but the badge says 94.13%" is not a contradiction: the floor is a
minimum that a change must not go below, and the badge is a measured value. They are easy to confuse because
two reports are measured and one number gates both. A published claim must "identify its measured source
revision, profile and backend scope" (CONTRIBUTING, repository presentation).

## Ruling

1. **Coverage runs on macOS as well as Linux, and the local runs enforce the floor.** A local
   `scripts/check.sh coverage` run on macOS and on Linux, part of `scripts/check.sh full`, is what enforces the
   floor ([0000](0000-standing-rulings.md#the-local-floor)). The hosted `coverage` job runs on a matrix of
   `ubuntu-latest` and `macos-latest`, each running `scripts/coverage.sh gate` and the committed-floor ratchet,
   with its reports retained as artifacts named for the host. It is optional corroboration when hosted minutes
   are available, not the gate.
2. **One floor from a single report: the `cli-cpu` profile.** `scripts/coverage.sh` names this profile
   `cli-cpu` (`coverage.sh:181`). It instruments `zetesis-cli`, `zetesis-solve`, `zetesis-engine` and `zetesis`
   with `--no-default-features` (the `gpu` feature off). That report alone is the confirmed gate, in the local
   run on each host. This is still "one floor from a single report", the 8:50 pick. Forge re-measures `cli-cpu`
   locally on macOS and Linux and sets the floor in `scripts/coverage-floor.txt` from that fresh baseline. The
   number is not guessed and is not copied from the workspace figure. The ratchet still never lowers the floor
   without a ruling.
3. **The workspace `--all-features` report is produced and reported, and is not a gate.** It is the only
   profile that can include Metal- or Vulkan-compiled code and the reviewed physical tests attached by
   `scripts/check.sh coverage --metal` or `--vulkan`. The existing workspace floor check is retired. The
   single floor in `scripts/coverage-floor.txt` applies only to `cli-cpu`.
4. **The host of record for claims is macOS.** The badge, release notes and later release records cite the
   macOS `cli-cpu` report, and name the profile, as CONTRIBUTING requires. The 0.9.0 badge and release record
   stay as dated records of that release ([0008](0008-preserve-0.9.0.md)). A published workspace figure, when
   given, names its profile and says whether `--metal` or `--vulkan` was used; it is not the cited floor value.
   A Ubuntu `cli-cpu` run is held to the same floor but is not the cited value. Hosted macOS runners run
   `coverage gate` without `--metal`. The physical selection stays a local hardware stage
   ([0000](0000-standing-rulings.md) S5).
5. **Proofs and the book stay on Ubuntu.** `proofs` and `book` jobs are unchanged. They do not depend on the
   host OS, and the Lean toolchain installation is pinned for Linux.

## Consequences

- The confirmed gate is the CPU-path population, including lines that exist only with `gpu` off (the front shim
  and CPU-only paths). The earlier draft, which would have dropped that gate in favour of the workspace report,
  is withdrawn.
- The workspace report continues to be measured and may be published with its profile named. It does not
  gate, and its floor check is retired.
- The README badge for post-0.9.0 claims names the `cli-cpu` profile, the host and the measured value. The
  0.9.0 badge is left as a record of that release.
- Two hosts double the hosted coverage job's cost, which matters while hosted minutes are limited. The hosted
  job is optional, so the local macOS and Linux runs carry the floor and a hosted macOS number is a cross-check
  of the owner's local measurement.
- Tests that pin the two-profile schedule
  (`crates/zetesis-maintenance/tests/integration/coverage_workflow.rs`, including
  `portable_profiles_keep_the_exact_separate_schedule` at `9` and `coverage_retains_both_independent_floor_failures`
  at `780`) change when the workspace floor check is retired: the `cli-cpu` gate remains, and a workspace
  miss no longer fails the run.

## Open items

- **Direction to explore, not a ruling.** The 10:45 Picked line in Decision is noted and is not interpreted
  here. A design session is to be proposed through Chief of Staff. It bears on
  [0009](0009-performance-mandate.md) and the linden handoff.

## 0.9.0 compatibility

Not breaking. CI and scripts only; no crate, feature or release build changes. The `v0.9.0` tag keeps its workflow
and scripts, and the recorded 0.9.0 numbers (94.132743% workspace, 91.952473% CPU) remain dated records that
describe that release ([0008](0008-preserve-0.9.0.md)). A later badge says which release, profile and host it
measures.

## Implementation notes

For Forge, in order, each a scoped PR:

1. Re-measure the `cli-cpu` report locally on macOS and on Linux, and set `scripts/coverage-floor.txt` from that
   fresh baseline (or confirm that 91 is still the right floor for this report alone). Do not guess, and do not
   copy the workspace figure. The ratchet must still refuse a lower floor. Acceptance: the PR records both
   hosts' `cli-cpu` percentages and the floor written; lowering `coverage-floor.txt` still fails the ratchet.
2. README and CONTRIBUTING: post-0.9.0 coverage claims and the badge name the `cli-cpu` profile, the host and
   the measured value; the floor is described as a floor. The 0.9.0 badge and release record are left unchanged.
   Acceptance: the documentation link check passes.
3. `.github/workflows/checks.yml`: matrix `os: [ubuntu-latest, macos-latest]` on the `coverage` job; artifact
   name `${{ matrix.os }}-coverage-${{ github.sha }}`; keep `fetch-depth: 0` and the ratchet step; leave `book`
   and `proofs` on `ubuntu-latest`. The job still retains the workspace report as an artifact
   (`.github/workflows/checks.yml:115–116`). Acceptance: when hosted minutes are available, the coverage jobs
   are green on a PR and a macOS run reports the `cli-cpu` figure; otherwise the local `scripts/check.sh
   coverage` passes on macOS and Linux and the PR says so.
4. Retire the workspace floor check, leaving the workspace report in place. The check lives in
   `scripts/coverage.sh:184–206`: in `gate` mode the workspace population is held to `--fail-under-lines`
   (`187–194`), its verdict is written to `target/coverage/floors.tsv` (`194`), and a non-zero
   `workspace_floor_exit` fails the script (`204–206`) before the `cli-cpu` verdict is considered. The
   workspace report itself is still built at `coverage.sh:178`. `scripts/check.sh` has no separate floor
   logic: its `coverage` mode (`check.sh:194`) only invokes `coverage.sh`. The hosted job fails by running
   `./scripts/coverage.sh gate` (`.github/workflows/checks.yml:101`). `scripts/coverage-ratchet.sh` ratchets
   the single file `scripts/coverage-floor.txt` and does not itself apply a per-profile floor; after this
   change that file is the `cli-cpu` floor only. CONTRIBUTING (`368–370`, and the "both independent 91% line
   coverage floors" sentence at `331`) still describes two gates and is updated in the same change as step 2.
   Update `crates/zetesis-maintenance/tests/integration/coverage_workflow.rs`, including
   `coverage_retains_both_independent_floor_failures` at `780`. Acceptance: `cargo test -p zetesis-maintenance`
   passes; missing the `cli-cpu` floor still fails the run; missing a workspace percentage does not.

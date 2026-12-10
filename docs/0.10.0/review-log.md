# 0.10.0 review log

A branch working document. Each topic branch is reviewed before it merges
into `perf/clingo6-lessons/integration`. Severity is the reviewer's: P1 must
fix, P2 should fix, P3 consider.

Review command, run in the branch's worktree:
`codex review --base perf/clingo6-lessons/integration` (model
`gpt-6.2-astra`, read-only sandbox, as its header prints).

## Tally

| Count | Value |
| --- | ---: |
| Defects the review caught | 14 |
| Defects that slipped past it, found later | 0 |

A slip is counted when a later check (Crucible, a Mac or Linux gate, a test)
finds a defect in a change the review passed.

## 1. PR #57, `survey-0012` (the 0012 survey)

- Head reviewed: `5c9bd4b1e99e60ebc0f8efc77e6b1c31a19b4f1d`.
- Verdict: the survey cannot yet serve as the cleanup baseline.
- Disposition: merged unchanged as a dated observation (`6d9bae146`), on
  the owner's word; each finding is fixed as an addition on the WP-00 branch.

| # | Sev. | Finding | Disposition |
| --- | --- | --- | --- |
| 1 | P1 | The API listing omits re-exports and gives definition paths, not importable ones | Open: WP-00's API baseline lists reachable paths |
| 2 | P1 | No CRAP scores with coverage | Open: WP-00, with `crapper` over the 0007 LCOV |
| 3 | P1 | No `target/` size after `check.sh full` on either host | Open: macOS row here; Linux row requested |
| 4 | P2 | 68 dryer pairs left AMBIGUOUS | Open: WP-00 addendum |
| 5 | P2 | dryer run at 0.82, not the 0.80 the review asks for | Open: WP-00 addendum |
| 6 | P2 | Commands carry machine-local paths | Open: WP-00 addendum |
| 7 | P3 | udeps command does not pin its nightly | Open: WP-00 addendum |

## 2. PR #59, `clingo-version-source` (one source for the clingo pin)

- Head reviewed: `1571ebe908b637e0265c5b6f0ca51caa77088b8c`.
- Verdict: the new test breaks non-Unix builds and does not verify that a
  refused oracle leaves no campaign records.
- Disposition: absorbed into `perf/clingo6-lessons/wp-01-clingo-pin`; fixed
  in `0f8ad9385`.

| # | Sev. | Finding | Disposition |
| --- | --- | --- | --- |
| 1 | P2 | Shell-based test calls a Unix-only helper unconditionally | Fixed: the shell test left the crate |
| 2 | P2 | Refusal test reads the wrong stream and runs against the real checkout | Fixed: fixture tests check the message, no campaign and no records |
| 3 | P3 | No test that the shell gate follows a changed pin | Fixed: fixture with pin 9.9.9; two script mutants each fail it |

## 3. `perf/clingo6-lessons/wp-01-clingo-pin`

- Absorbs #59, fixes entry 2, moves the pin to clingo 5.8.3, and keeps the
  sealed scalability manifest's 5.8.2 as history.
- Head reviewed: `06ddc3d23`.
- Verdict: the pin moves, but four live oracle tests still require 5.8.2.
- Disposition: fixed in `cc55d2753`; re-reviewed once, as finding 1 is a
  must-fix (findings 3 and 4).

| # | Sev. | Finding | Disposition |
| --- | --- | --- | --- |
| 1 | P1 | Four oracle tests compare the live `Solver` line with a 5.8.2 capture | Fixed: compared with the pinned `VERSION`; with 5.8.3 the four failed before and pass after |
| 2 | P2 | Pin test asserts shell source text, not gate behavior | Fixed: source-text assertions removed; the fixture refusal names the changed pin |
| 3 | P2 | Re-review: two replay tests no longer check the fixtures' recorded 5.8.2 | Fixed in `556b7a90c`: checked beside the live pin |
| 4 | P3 | Re-review: no test that a missing pin file stops the gate | Fixed in `556b7a90c`: a fallback mutant fails the new test |

- Checks on `556b7a90c` and before it: `scripts/check.sh oracle` with clingo
  5.8.3 passed on `cc55d2753` (15 campaigns, each exit 0); the touched
  ignored oracle tests pass with 5.8.3 on `556b7a90c`; strict Clippy on the
  four touched crates passes. The portable gate has not run on this branch.

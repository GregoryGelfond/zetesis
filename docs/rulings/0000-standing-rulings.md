# 0000 Standing rulings of the Codex handoff

**Status:** Confirmed with amendments. The owner decided that this ruling lists every standing ruling as
ratified, amended or retired, and that `HANDOFF-CODEX.md` is deleted. He then reviewed the individual
dispositions, confirmed them largely as proposed, and amended two rows, S5 and S7 (second block of the Decision
section). The dispositions below are the drafter's wording of the owner's answer.

**Date:** 2026-12-04

## Decision

Card: "How should zetesis's rulings start?", 2026-12-04 8:49 AM America/Chicago
Asked: How should zetesis's rulings start? Options: "Ruling 0000 reviews old rules, delete HANDOFF (recommended)" /
"Start fresh at 0001, keep HANDOFF as history"
Picked: "Ruling 0000 reviews old rules, delete HANDOFF (recommended)"
Meaning: recommendation he selected, prepared by Chief of Staff and Zetesis Architect: ruling 0000 lists
each standing ruling as ratified, amended or retired, and `HANDOFF-CODEX.md` is deleted.

Card: "Confirm ruling 0000's dispositions of the old zetesis rules?", 2026-12-04 10:02 AM America/Chicago
Asked: Confirm ruling 0000's dispositions of the old zetesis rules? Options: "Confirm as written" / "Change one or
more rows"
Picked, typed (no option chosen): "I am largely fine with these BUT if we can find a way to not require the CDNL-style that's preferable, and also we need to be mindful that I am not paying for github so our remote CI will be limited so we need to use local coverage and CI tests as our "real floor" with the remote GitHub CI being used when available."
Meaning: operationalization by Zetesis Architect: every row is confirmed as proposed except two. S7: a bounded
CDNL-style leaf is a last resort; pure algebra specializations are preferred, and a CDNL-style leaf needs recorded
evidence that no algebra route works. S5: the proposed amendment is reversed; local `scripts/check.sh` runs,
coverage included, on macOS and Linux are the floor, and hosted GitHub CI is corroboration when it is available.

## Context

`HANDOFF-CODEX.md` is a handoff written on 2026-11-20 for a Codex agent working on the 0.9.0 performance
branch. Its section 3 "Gregory's standing rulings" (lines 81–101) is the only written home of the owner's
standing decisions. The rest of the file is a status snapshot of that branch: merged pull requests #20–#32
(lines 6–65), local follow-up branches (67–79), known gaps (103–121) and a prior-art backlog (123–138). 0.9.0
shipped on 2026-11-30, so that snapshot is stale. The file also conflicts with [AGENTS.md](../../AGENTS.md),
which keeps "development diaries, private continuation notes, machine-local paths and temporary session
instructions outside" the repository.

This ruling ends the Codex workflow. There are no Codex workflows going forward: nothing in the repository
addresses, hands off to or assumes a Codex agent, and work is directed by rulings, design notes and the
contributor guide.

## Ruling

1. This directory is the home of standing decisions ([README](README.md)). Section 3 of the handoff moves
   here, one disposition at a time, as listed below.
2. Once this ruling is Accepted, `HANDOFF-CODEX.md` is deleted in the same change that records the
   acceptance. Its history stays in git. Nothing links to it today (`grep` of the tree at `7da81a06` finds no
   reference), so no link needs repair. The deletion changes no code and no 0.9.0 artifact.
3. Each standing rule gets one disposition and a one-line reason. Rules the handoff states outside section 3
   are listed too, so that deleting the file loses none.

### The local floor

This is the one place that states the floor (S5); other rulings link here. What decides landing is a local
`scripts/check.sh full` run, green on macOS and on Linux, coverage included. Hosted GitHub CI
(`.github/workflows/checks.yml`) corroborates when minutes are available, because the owner does not pay for GitHub
and hosted CI is limited. A missing hosted run blocks nothing. A red hosted run is a finding to fix, never to
override. The physical `hardware` stage and, for releases, the `ub` stage ([0004](0004-ub-mode.md)) run where their
prerequisites exist, and their results are reported with the change. CONTRIBUTING alone carries the rule's text;
`AGENTS.md`, the README and the `scripts/check.sh` header describe the workflow and point to it (see the
implementation notes).

### Section 3 rules (`HANDOFF-CODEX.md:83–101`)

| # | Standing rule (handoff lines) | Disposition | Reason |
| --- | --- | --- | --- |
| S1 | Wins at one thread first; parallelism should magnify them. Report t1 and t14 side by side (83–84). | **Ratified** | It is how the 0.9.0 record is built and the basis of the [0009](0009-performance-mandate.md) measurement. |
| S2 | No timeouts. A timeout is a top-priority gap and a hard gate for turning anything on by default (85–86). | **Amended** | Keep the gate. State it measurably: under [0009](0009-performance-mandate.md) a timeout counts as a loss, never as "unavailable", and no default-on change may add one at the corpus budget. |
| S3 | Bit packing is the default layout everywhere; unpacked layouts need a justification (87). | **Ratified** | It agrees with the packed representations CONTRIBUTING already justifies and costs nothing to keep. |
| S4 | Beat or tie clingo on the Guerin problems and the 330+ program corpus. A loss within 10× is acceptable while clear wins outnumber such losses; losses of 10× or more are gaps (88–89). | **Amended** | Replace with [0009](0009-performance-mandate.md): close every loss, then aim for at least 100× wins. The 10× tolerance is retired. The 0.9.0 record shows 114 losses at one worker; none is acceptable going forward. |
| S5 | CI is local, on macOS and Linux: `portable`, `proofs`, `book` (macOS) and `oracle`. GitHub Actions is not the gate. Never weaken a gate or hide a regression (90–91). | **Amended** (owner, 10:02 AM) | The handoff's rule stands in substance and the earlier proposal to make hosted CI the gate is reversed. The local floor is stated in [The local floor](#the-local-floor): a green local `check.sh full` on macOS and Linux decides; hosted CI corroborates when available. CONTRIBUTING's "Do not substitute local results for hosted CI status" is replaced to match. "Never weaken a gate or hide a regression" is ratified unchanged. |
| S6 | No SAT/CDNL migration, no encoding-specific shortcuts; keep the CPU path beside the GPU path (92). | **Ratified** | AGENTS.md already carries the first clause ("Do not migrate these operations to a SAT/CDNL solver architecture"); the ruling is recorded once there and cited here. [0009](0009-performance-mandate.md) must be met within it. |
| S7 | Size-specialized implementations of algebra operations are allowed, including packed-bitset enumeration and a bounded CDNL-style leaf below a measured cutoff, framed as algebra operations, each needing a Lean refinement proof before default-on (93–96). | **Amended** (owner, 10:02 AM) | Pure algebra specializations, such as packed-bitset enumeration, are the preferred route to speed inside S6. A bounded CDNL-style leaf is a last resort: it needs recorded evidence, in a ruling or a design note with measurements, that no algebra route works, and it keeps the Lean refinement proof before default-on and the S6 framing as an algebra operation. Only the handoff states the proof-before-default-on condition; AGENTS.md asks for "an explicit preservation argument" for specialized algorithms. Add the Lean-refinement condition and the last-resort condition to AGENTS.md so each is stated once, in the guide. |
| S8 | Single-shot solving at the full horizon is the planning goal; no multi-shot needed (97). | **Ratified** | It names the long-horizon planning cluster that [0009](0009-performance-mandate.md) targets. |
| S9 | Measure each change on its own against a common base, then combined; verify answers, not just timing. PGO only with gains across the whole corpus. Distributed build flags and target-cpu are Gregory's call (98–100). | **Amended** | Keep the method and fold it into [0009](0009-performance-mandate.md). Reword the last sentence for a public document: a change to distributed build flags or `target-cpu` needs the owner's explicit approval. |
| S10 | Commit as Gregory Gelfond <gregory_gelfond@fastmail.com> with no trailers (101). | **Ratified** | Add it to CONTRIBUTING's verification-and-review section, where it is currently absent. |

### Other standing rules in the handoff

| # | Rule (handoff lines) | Disposition | Reason |
| --- | --- | --- | --- |
| O1 | An experimental learning mode is not enabled unless it wins at t1 with no timeouts (77). | **Ratified** | It is S1 and S2 applied to default-on; keep it as the example in [0009](0009-performance-mandate.md). |
| O2 | A parallel Join's charged work must be independent of thread count: t1 and t14 receipts must agree (78). | **Ratified** | The 0.9.0 record relies on it: grounding receipts agree for all 393 pairs (`cpu-0.9.0-release.md`, "Unavailable and unscheduled cases"). Keep it as an acceptance criterion for any parallel change. |
| O3 | Clingo head-to-head timings use the CPU-only front build: `cargo build --release -p zetesis-cli --no-default-features --features front` (114–118). | **Ratified** | GPU-linked binaries add about 2 ms of startup that dominates small programs. It becomes part of the [0009](0009-performance-mandate.md) measurement. |
| O4 | Measurement scripts and logs live outside the repository on Gregory's Mac (119–121). | **Retired** | It contradicts AGENTS.md ("keep durable design arguments and reproducible fixtures in the repository"). [0002](0002-corpus-consolidation.md) brings the measured inputs in. |
| O5 | The prior-art top-10 follow-ups (123–138). | **Retired as a ruling; kept as backlog** | They are candidate techniques, not decisions. The attached study lives outside the repository. Carry each into a [0009](0009-performance-mandate.md) plan when a plan needs it, with its own evidence. |
| O6 | The 0.9.0 integration and merge notes, local follow-up branch table and known-gaps list (1–79, 103–113). | **Retired** | A branch snapshot of work that has shipped. The current gaps are in the [0.9.0 release record](../book/reference/cpu-0.9.0-release.md) and [0009](0009-performance-mandate.md). |

## Consequences

- Section 3 survives only as the table above. Five rules change text (S2, S4, S5, S7, S9); S4 now points to
  [0009](0009-performance-mandate.md), S5's rule lives in CONTRIBUTING and S7's conditions in AGENTS.md. The owner
  confirmed each row, with the S5 and S7 amendments recorded in the Decision section.
- Verification rests on the owner's machines. Local runs are the floor and hosted runs are a bonus, so no ruling
  makes a hosted run a condition of landing or release.
- The handoff's status content is retired, not migrated. The facts still worth keeping are in the release
  record and in 0009.
- A reader who looks for a standing decision looks here only.

## 0.9.0 compatibility

Not breaking. The change is documentation only: it deletes a markdown file on `main` and touches no code,
Cargo manifest, script or workflow. The `v0.9.0` tag keeps its own copy of the file, and the release is
untouched ([0008](0008-preserve-0.9.0.md)).

## Implementation notes

Remaining implementation work (for Forge):

- The owner's amendments to S5 and S7 are already applied in the table above. Change the status to Accepted when
  this ruling's pull request is accepted.
- Delete `HANDOFF-CODEX.md` in the same commit. Acceptance criterion: `grep -r HANDOFF-CODEX .` finds nothing
  outside `docs/rulings/`; `scripts/check.sh portable` passes, including the
  zetesis-maintenance `live_documents_link_only_to_what_the_repository_holds` test.
- Apply the amended texts where they live: S10 into CONTRIBUTING "Verification and review"; S4 and S9's method
  into the [0009](0009-performance-mandate.md) measurement section (already drafted there); O3 into
  `docs/book/reference/benchmarking.md`.
- S5, in CONTRIBUTING: replace the sentence "Do not substitute local results for hosted CI status." in "Repository
  presentation" (`CONTRIBUTING.md:465`) and state the floor once, in "Verification and review", as a new paragraph
  after the one that ends "weaken gates to accommodate a feature" (`CONTRIBUTING.md:376`): a local
  `scripts/check.sh full` run, green on macOS and on Linux, decides landing; hosted CI corroborates when minutes are
  available; a missing hosted run blocks nothing; a red one is a finding to fix, never to override. `AGENTS.md`
  (command table: a `full` row), the README and the `scripts/check.sh` header comment only describe the workflow
  and link to that paragraph. Acceptance: `grep -rn -i "hosted" CONTRIBUTING.md AGENTS.md README.md scripts`
  finds no text that makes a hosted run a gate, and the documentation link check passes.
- S7, in AGENTS.md: beside "Specialized algorithms need an explicit preservation argument" (`AGENTS.md:27`) add that
  a size-specialized algorithm needs a Lean refinement proof before it is on by default, that pure algebra
  specializations are preferred, and that a bounded CDNL-style leaf is a last resort needing recorded evidence that
  no algebra route works.
- Do not edit the rules' substance beyond the dispositions above without a superseding ruling.

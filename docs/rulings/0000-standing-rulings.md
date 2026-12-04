# 0000 Standing rulings of the Codex handoff

**Status:** Proposed for the disposition of each ruling below; the structure is Accepted. The owner decided
that this ruling lists every standing ruling as ratified, amended or retired, and that
`HANDOFF-CODEX.md` is deleted. He did **not** decide the individual dispositions. They are the drafter's
proposals and **need Gregory Gelfond's confirmation** before this ruling becomes Accepted.

**Date:** 2026-12-04

## Decision

Card: "How should zetesis's rulings start?", 2026-12-04 8:49 AM America/Chicago
Asked: How should zetesis's rulings start?
Picked: "Ruling 0000 reviews old rules, delete HANDOFF (recommended)"
Meaning: recommendation he selected, prepared by Chief of Staff and Zetesis Architect: ruling 0000 lists
each standing ruling as ratified, amended or retired, and `HANDOFF-CODEX.md` is deleted.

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

### Section 3 rules (`HANDOFF-CODEX.md:83–101`)

| # | Standing rule (handoff lines) | Proposed disposition | Reason |
| --- | --- | --- | --- |
| S1 | Wins at one thread first; parallelism should magnify them. Report t1 and t14 side by side (83–84). | **Ratified** | It is how the 0.9.0 record is built and the basis of the [0009](0009-performance-mandate.md) measurement. |
| S2 | No timeouts. A timeout is a top-priority gap and a hard gate for turning anything on by default (85–86). | **Amended** | Keep the gate. State it measurably: under [0009](0009-performance-mandate.md) a timeout counts as a loss, never as "unavailable", and no default-on change may add one at the corpus budget. |
| S3 | Bit packing is the default layout everywhere; unpacked layouts need a justification (87). | **Ratified** | It agrees with the packed representations CONTRIBUTING already justifies and costs nothing to keep. |
| S4 | Beat or tie clingo on the Guerin problems and the 330+ program corpus. A loss within 10× is acceptable while clear wins outnumber such losses; losses of 10× or more are gaps (88–89). | **Amended** | Replace with [0009](0009-performance-mandate.md): close every loss, then aim for at least 100× wins. The 10× tolerance is retired. The 0.9.0 record shows 114 losses at one worker; none is acceptable going forward. |
| S5 | CI is local, on macOS and Linux: `portable`, `proofs`, `book` (macOS) and `oracle`. GitHub Actions is not the gate. Never weaken a gate or hide a regression (90–91). | **Amended** | Hosted CI already runs `portable` on Ubuntu and macOS, `book`, `proofs` and `coverage` (`.github/workflows/checks.yml:20–120`), and CONTRIBUTING forbids substituting local results for hosted status. Hosted CI is a gate for the checks it runs. `oracle` (needs clingo 5.8.2) and `hardware` (needs a device) stay local. "Never weaken a gate or hide a regression" is ratified unchanged. |
| S6 | No SAT/CDNL migration, no encoding-specific shortcuts; keep the CPU path beside the GPU path (92). | **Ratified** | AGENTS.md already carries the first clause ("Do not migrate these operations to a SAT/CDNL solver architecture"); the ruling is recorded once there and cited here. [0009](0009-performance-mandate.md) must be met within it. |
| S7 | Size-specialized implementations of algebra operations are allowed, including packed-bitset enumeration and a bounded CDNL-style leaf below a measured cutoff, framed as algebra operations, each needing a Lean refinement proof before default-on (93–96). | **Ratified** | It is the sanctioned route to speed inside S6. Only the handoff states the proof-before-default-on condition; AGENTS.md asks for "an explicit preservation argument" for specialized algorithms. Add the Lean-refinement condition to AGENTS.md so it is stated once, in the guide. |
| S8 | Single-shot solving at the full horizon is the planning goal; no multi-shot needed (97). | **Ratified** | It names the long-horizon planning cluster that [0009](0009-performance-mandate.md) targets. |
| S9 | Measure each change on its own against a common base, then combined; verify answers, not just timing. PGO only with gains across the whole corpus. Distributed build flags and target-cpu are Gregory's call (98–100). | **Amended** | Keep the method and fold it into [0009](0009-performance-mandate.md). Reword the last sentence for a public document: a change to distributed build flags or `target-cpu` needs the owner's explicit approval. |
| S10 | Commit as Gregory Gelfond <gregory_gelfond@fastmail.com> with no trailers (101). | **Ratified** | Add it to CONTRIBUTING's verification-and-review section, where it is currently absent. |

### Other standing rules in the handoff

| # | Rule (handoff lines) | Proposed disposition | Reason |
| --- | --- | --- | --- |
| O1 | An experimental learning mode is not enabled unless it wins at t1 with no timeouts (77). | **Ratified** | It is S1 and S2 applied to default-on; keep it as the example in [0009](0009-performance-mandate.md). |
| O2 | A parallel Join's charged work must be independent of thread count: t1 and t14 receipts must agree (78). | **Ratified** | The 0.9.0 record relies on it: grounding receipts agree for all 393 pairs (`cpu-0.9.0-release.md`, "Unavailable and unscheduled cases"). Keep it as an acceptance criterion for any parallel change. |
| O3 | Clingo head-to-head timings use the CPU-only front build: `cargo build --release -p zetesis-cli --no-default-features --features front` (114–118). | **Ratified** | GPU-linked binaries add about 2 ms of startup that dominates small programs. It becomes part of the [0009](0009-performance-mandate.md) measurement. |
| O4 | Measurement scripts and logs live outside the repository on Gregory's Mac (119–121). | **Retired** | It contradicts AGENTS.md ("keep durable design arguments and reproducible fixtures in the repository"). [0002](0002-corpus-consolidation.md) brings the measured inputs in. |
| O5 | The prior-art top-10 follow-ups (123–138). | **Retired as a ruling; kept as backlog** | They are candidate techniques, not decisions. The attached study lives outside the repository. Carry each into a [0009](0009-performance-mandate.md) plan when a plan needs it, with its own evidence. |
| O6 | The 0.9.0 integration and merge notes, local follow-up branch table and known-gaps list (1–79, 103–113). | **Retired** | A branch snapshot of work that has shipped. The current gaps are in the [0.9.0 release record](../book/reference/cpu-0.9.0-release.md) and [0009](0009-performance-mandate.md). |

## Consequences

- Section 3 survives only as the table above. Four rules change text (S2, S4, S5, S9), S7 gains a sentence in AGENTS.md, and S4 now points to
  [0009](0009-performance-mandate.md). Confirming this ruling means confirming each row, not the structure.
- The handoff's status content is retired, not migrated. The facts still worth keeping are in the release
  record and in 0009.
- A reader who looks for a standing decision looks here only.

## 0.9.0 compatibility

Not breaking. The change is documentation only: it deletes a markdown file on `main` and touches no code,
Cargo manifest, script or workflow. The `v0.9.0` tag keeps its own copy of the file, and the release is
untouched ([0008](0008-preserve-0.9.0.md)).

## Implementation notes

For Forge, after the owner confirms the dispositions:

- Change the status of this ruling to Accepted, applying any dispositions the owner changes.
- Delete `HANDOFF-CODEX.md` in the same commit. Acceptance criterion: `grep -r HANDOFF-CODEX .` finds nothing
  outside `docs/rulings/`; `scripts/check.sh portable` passes, including the
  zetesis-maintenance `live_documents_link_only_to_what_the_repository_holds` test.
- Apply the amended texts where they live: S10 into CONTRIBUTING "Verification and review"; S4 and S9's method
  into the [0009](0009-performance-mandate.md) measurement section (already drafted there); O3 into
  `docs/book/reference/benchmarking.md`.
- Do not edit the rules' substance beyond the dispositions above without a superseding ruling.

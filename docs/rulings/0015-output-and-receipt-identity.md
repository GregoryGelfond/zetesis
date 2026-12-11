# 0015 What stays identical: answers, printing, order and receipts

**Status:** Proposed. Drafted for the owner's confirmation. It binds nobody and is not implemented.

**Date:** 2026-12-10

## Decision

Card: "Ruling 0008 §6 requires --all output AND grounding receipts to stay byte-identical. Performance work like composite indexes and join planning changes work receipts while keeping answers identical. How should the plan treat that?", 2026-12-08
Asked: Ruling 0008 §6 requires --all output AND grounding receipts to stay byte-identical. Performance work like composite indexes and join planning changes work receipts while keeping answers identical. How should the plan treat that? Options: "Outputs identical, receipts may change (Recommended)" / "Keep receipts identical" / "Decide per work package"
Picked: "Outputs identical, receipts may change (Recommended)"

Card: "Phase 1's plan still lists D1–D14 as recommendations pending your confirmation (D12 answer order, D13 receipt families and D14 the S7 evidence burden among them). How should the docket record them?", 2026-12-09
Asked: Phase 1's plan still lists D1–D14 as recommendations pending your confirmation (D12 answer order, D13 receipt families and D14 the S7 evidence burden among them). How should the docket record them? Options: "Record as recommended (Recommended)" / "Record D1–D11 only" / "Leave all pending"
Picked: "Record as recommended (Recommended)"

Meaning: operationalization by the 0.10.0 implementer: answers stay identical; work receipts may change
when accounting integrity is kept and grounding receipts agree at one and many workers (O2). The second
pick confirms the plan's D12 and D13 as recommended: four contracts (semantic identity, representation
identity, enumeration order, accounting integrity) and three receipt families. The precise rule is this
ruling; the plan's wording of D12 and D13 is quoted in Context.

Card: none (typed)
Asked: none (typed)
Picked, 2026-12-11, before 10:06 AM America/Chicago: "I think we should record receipts at 1 and 14 workers. The idea is that we want to be "flagship quality and performance" at 1 worker all the way up through 14. Does this make sense?"
Picked, 2026-12-11, 10:06 AM America/Chicago: "go ahead"
Picked, 2026-12-11, after 10:06 AM America/Chicago: "the big issue is that I don't want to overindex on 14 workers, while that is the default for running on this platform, the worker count varies from one platform to another, but if we can outperform clingo at 1 worker as dramatically as my goals are, then at 14 workers and more we stand only to gain a wider delta"
Meaning: operationalization by the 0.10.0 implementer, of three messages typed on 2026-12-11. The first
answered the open question of Ruling 5 on S receipts at many workers; the implementer replied with a reading,
and the second confirmed it: S receipts are required equal to the base at one worker, where they are
deterministic, and recorded at many workers beside the base's own variation, where a strict comparison fails on
scheduling alone. The third sets the weight: one worker is the primary target; the many-worker count is the
host's default (14 on the reference Mac) and varies by platform, so no rule is tied to 14. Quality and
performance are a measured target of the performance work under ruling 0009, not a receipt identity.

## Context

The two cards' answer times are not recoverable, so the Card lines carry dates only. The OD-2 card
was answered on 2026-12-08 before 6:23 PM America/Chicago; the D1–D14 card on 2026-12-09 after 6:14 PM.

[0008](0008-preserve-0.9.0.md) Ruling 6 requires that "the CPU corpus's `--all` output and the grounding
receipts" stay "unchanged at one and many workers". [0012](0012-cleanup-and-optimization.md) §5 repeats it
for cleanup. [0009](0009-performance-mandate.md)'s 0.9.0 compatibility paragraph makes work and byte
receipts part of the public contract. [0000](0000-standing-rulings.md) O2 requires a parallel Join's charged
work to be independent of the worker count.

The [byte-identity baseline at `0e2888fc6`](../book/reference/observations/byte-identity-0e2888fc6.md)
measured the base against itself, at one and at 14 workers, with five repeats:

- At one worker, the normalized `--all` text, the semantic family and every receipt family are identical
  across runs on all 94 corpus programs.
- At 14 workers, the semantic family is identical on all 94. The printed answer order varies between
  identical runs on nine programs: the six n-queens variants and three task-allocation programs.
- Grounding receipts are equal at one and 14 workers on all 94 programs, so O2 holds.
- Search receipts vary between identical 14-worker runs on 17 to 19 programs, and differ between one and 14
  workers on 81. Storage receipts vary on two.

`solve --help-all` and the outcomes chapter of the manual promise no answer order under more than one
worker. Read literally, 0008 Ruling 6 asks the base for an order it does not reproduce itself. The 0.10.0
plan therefore separates four contracts (D12) and three receipt families (D13). Its revision 1.1, §A2.8,
words them as follows; the owner confirmed them as recommended on 2026-12-09.

> **D12.** Proposed ruling 0015 distinguishes four contracts: semantic identity, representation identity,
> enumeration order and accounting integrity. Semantic identity is exact: answer families, multiplicities,
> costs, optimum ties and completion status, checked per mode (all, bounded `-n`, projection, optimization)
> by that mode's API semantics, not only by comparing whole families. Representation identity covers atom
> and term printing. Enumeration order may differ for an enabled mechanism (and, after the ruling, by
> default) wherever no deterministic order is documented. Accounting integrity means charges for attempted
> work and typed refusals (O13). Until decided, OD-2's byte identity governs (A2.3).
>
> **D13.** Receipt families G/S/M as in A2.3, and the reading of 0009 actions 3 and 5's "receipts equal at t1
> and tN" as family G (O2's subject). Search and storage receipts report the work actually performed.

## Ruling

1. **Semantic identity, exact and mode by mode.** At one and at many workers, a change keeps the
   answer-set family, multiplicities, costs, every optimal tie and the completion status. Each mode is
   checked by its own semantics:
   - `--all`: the whole family;
   - bounded (`--answers N`): distinct members of the family, as many as `N` allows, with the same status;
   - projection: the projected family;
   - optimization: optimality, the optimal costs and the set of tied optima.
2. **Representation identity.** Atom and term printing is unchanged.
3. **Enumeration order (D12).** Normalized `--all` text is byte-identical to the base at one worker. At
   many workers, the order may differ wherever no deterministic order is documented, for an enabled
   mechanism and by default, and Ruling 1 must hold. An order-only difference is reported, not hidden.
   Byte identity at every worker count is not required: at the base it does not hold on nine programs at
   14 workers, and it would need a documented deterministic order under parallel search.
4. **Normalization.** The only normalization of `--all` text is the removal of lines that start with
   `Backend: ` or `Time: `. The check is `scripts/byte-identity.sh`. Production code does not sort or
   materialize answer families to restore byte identity.
5. **Receipts by family.** Every statistics field belongs to one class in
   `scripts/byte-identity/receipt-families.tsv`. A field without a class fails the check.
   - **G (grounding and Join work and bytes):** byte-identical to the base at each worker count, and equal
     at one and many workers (O2). This keeps 0008 Ruling 6 for grounding receipts.
   - **S (search, membership and model construction):** may change only for a recorded mechanism. The
     change is named in the pull request that makes it. S reports the work actually performed. It is
     compared with the base at one worker, where it is deterministic. At many workers it is recorded,
     with the base's own variation between repeats, and not required: the base itself varies there, and
     on the 2026-12-11 baseline one executable differed from itself on 16 to 18 of 94 programs. Agreement
     between one and many workers is recorded, not required. "Many workers" is the host's count, not a
     fixed number. Performance, first at one worker, is measured under ruling 0009, not here.
   - **M (storage and peak bytes):** reports actual ownership and capacity. It is compared with the base
     at one worker. It is never required to be equal across worker counts.
6. **Accounting integrity.** A charge is made for work attempted, whether or not the work succeeds.
   Exhausting a limit is a typed refusal, never a claim of unsatisfiability, exhaustive enumeration or
   proved optimality. No receipt is removed or given a new meaning.
7. **API-visible receipt changes** follow 0008's staging. In 0.9.x, fields are added; none is removed or
   reinterpreted. A change to an existing S or M receipt, under Ruling 5, is recorded in the changelog
   with its mechanism.

This ruling amends 0008 Ruling 6, 0012 §5's second bullet and 0009's 0.9.0 compatibility paragraph in the
points above. It leaves the rest of each unchanged.

## Consequences

- Grounding receipts and the one-worker text keep their byte identity, as today.
- A parallel change is not held to an answer order the base does not reproduce, under 3(b).
- A search mechanism may change the search work it reports, once it is recorded and checked by the harness.
- Every new statistics field needs a class before the check passes.

## 0.9.0 compatibility

Not breaking. It describes what stays identical. The `v0.9.0` tag, its release and `release/0.9` are
untouched. Receipt changes follow 0008's additive staging (Ruling 7).

## Implementation notes

1. Name `scripts/byte-identity.sh` in CONTRIBUTING as the check for Rulings 1 to 5. *Accept:* the contributor
   guide names the command, the required verdicts and the meaning of `unstable`.
2. Record each mechanism that changes S or M receipts in its pull request and in the changelog. *Accept:* the
   harness run of that pull request shows the change only in the named fields.

# 0015 What stays identical: answers, printing, order and receipts

**Status:** Proposed. Drafted for the owner's confirmation. It binds nobody and is not implemented.

**Date:** 2026-12-10

## Decision

Card: to be recorded: the owner's 2026-12-08 decision recorded as OD-2 in the 0.10.0 implementation plan
Asked: to be recorded with the card
Picked: not recorded
Record: The owner's words are not in the repository or in the 0.10.0 work packet; the plan records only a
paraphrase (OD-2). They are to be copied here verbatim, with the card or typed form, before confirmation.
Meaning: operationalization by the 0.10.0 implementation plan, revision 1.1 (OD-2, D12, D13): answers and
`--all` output stay byte-identical; work receipts may change, provided accounting integrity is preserved and
receipts at one and many workers still agree. Until this ruling is accepted, every receipt-changing
mechanism stays off by default.

## Context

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
plan therefore separates four contracts (D12) and three receipt families (D13).

## Ruling

1. **Semantic identity, exact and mode by mode.** At one and at many workers, a change keeps the
   answer-set family, multiplicities, costs, every optimal tie and the completion status. Each mode is
   checked by its own semantics:
   - `--all`: the whole family;
   - bounded (`--answers N`): distinct members of the family, as many as `N` allows, with the same status;
   - projection: the projected family;
   - optimization: optimality, the optimal costs and the set of tied optima.
2. **Representation identity.** Atom and term printing is unchanged.
3. **Enumeration order.** The owner is asked to pick one:
   - **(a) Byte-identical at every worker count.** Normalized `--all` text stays byte-identical at one and
     many workers. At the base this does not hold on nine programs at 14 workers. It would need a
     documented deterministic answer order under parallel search, which is a production change in its own
     right.
   - **(b) Byte-identical at one worker; free where no order is documented.** Normalized `--all` text is
     byte-identical to the base at one worker. At many workers, the order may differ where no
     deterministic order is documented, and Ruling 1 must hold. An order-only difference is reported,
     not hidden.

   The draft recommends (b). It is what the base delivers today and what the solver documents.
4. **Normalization.** The only normalization of `--all` text is the removal of lines that start with
   `Backend: ` or `Time: `. The check is `scripts/byte-identity.sh`. Production code does not sort or
   materialize answer families to restore byte identity.
5. **Receipts by family.** Every statistics field belongs to one class in
   `scripts/byte-identity/receipt-families.tsv`. A field without a class fails the check.
   - **G (grounding and Join work and bytes):** byte-identical to the base at each worker count, and equal
     at one and many workers (O2). This keeps 0008 Ruling 6 for grounding receipts.
   - **S (search, membership and model construction):** may change only for a recorded mechanism. The
     change is named in the pull request that makes it. S reports the work actually performed. It is
     compared with the base at one worker. Agreement between one and many workers is recorded, not
     required. The owner is asked to pick for many workers:
     - **(a)** compared with the base at the same worker count; or
     - **(b)** recorded only, since the base itself varies there.

     The draft recommends (b).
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

1. Before confirmation, record the Decision lines verbatim from the owner's 2026-12-08 decision.
2. Name `scripts/byte-identity.sh` in CONTRIBUTING as the check for Rulings 1 to 5. *Accept:* the contributor
   guide names the command, the required verdicts and the meaning of `unstable`.
3. Record each mechanism that changes S or M receipts in its pull request and in the changelog. *Accept:* the
   harness run of that pull request shows the change only in the named fields.

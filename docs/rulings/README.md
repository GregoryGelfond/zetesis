# Design rulings

A ruling records one standing design decision of the project owner, Gregory Gelfond: the decision
(recorded in the Decision section's provenance lines), the context that forced it, the
precise rule that follows, what it costs, and how it is implemented and checked. **Rulings are the single source of truth for standing design decisions.** A
decision that is not here is not standing. Where a contributor guide, handoff, design note or review
comment disagrees with an accepted ruling, the ruling governs and the other text is corrected.

Rulings decide direction and constraints. [Design notes](../design/README.md) argue a design and record its
measured evidence; the [manual](../book/index.md) documents supported behavior. A ruling links the notes and
pages it depends on instead of restating them.

## Numbering and files

- One file per ruling, named `NNNN-short-title.md`, numbered in order of acceptance from `0000`. A number is
  never reused.
- A ruling is changed by a later ruling that supersedes it. The old file stays, its status becomes
  `Superseded by NNNN`, and the new ruling names what it replaces. Typographical and link repairs are the only
  edits to an accepted ruling.
- Each ruling has these sections in this order: Status, Date, Decision, Context, Ruling, Consequences,
  0.9.0 compatibility, Implementation notes. Dates are America/Chicago.

## Decision provenance

The Decision section is the single place in the repository where Gregory is quoted. Every Decision carries
these lines, each starting at the beginning of a line:

- `Card:` the card title and time (America/Chicago), or `none (typed)` when he typed the decision.
- `Asked:` the question as it was put to him.
- `Picked:` the exact label he picked, or exactly what he typed, in quotation marks. When there is more than
  one answer, one `Picked:` line each, in order, with a withdrawn answer marked.
- `Meaning:` the operational content, credited to its author (for example, the recommendation he selected,
  prepared by Chief of Staff and Zetesis Architect, or an operationalization by Zetesis Architect).

Words in `Picked:` are his, verbatim and unedited. `Meaning` is not: it is the recommendation or
operationalization he selected, or the design of record that follows from what he typed. Everything below
Decision is drafting: the owner decided the cited pick or the typed words, not the drafting around them,
and a ruling says so where it fills gaps. The line names follow typelog's provenance template
([typelog#12](https://github.com/GregoryGelfond/typelog/issues/12)).

Outside `docs/rulings/`, documents state rules in our own words and link to the ruling; they never quote
Gregory. A `scripts/check.sh` gate that enforces the provenance lines and this quotation rule is planned;
Forge implements it later.

## Status values

| Status | Meaning |
| --- | --- |
| Proposed | Drafted for the owner's confirmation. It binds nobody and is not implemented. |
| Confirmed | The owner confirmed the ruling. It binds as Accepted does, and becomes Accepted when its pull request is accepted. |
| Confirmed with amendments | The owner confirmed the ruling's dispositions with changes to named rows, which the ruling's Decision records. It binds as Accepted does, and becomes Accepted when its pull request is accepted. |
| Confirmed in part | The owner confirmed a named part of the ruling. An open fork remains, recorded in the Decision and in Open items, and awaits a further card. The confirmed part binds as Accepted does. |
| Accepted | The owner has decided it. It binds now, and its implementation is scheduled work. |
| Accepted-deferred-to-`<version>` | Accepted, but the part that cannot land without a breaking change waits for the named release. Its additive preparation lands first, in the earlier release line. |
| Superseded | Replaced by a later ruling, which it names. Kept for the record. |

A ruling whose status is Accepted binds the code once its implementation merges; until then the repository
may disagree with it, and that disagreement is the implementation's backlog, not a defect in the ruling.

## 0.9.0 is fixed

[Ruling 0008](0008-preserve-0.9.0.md) applies to every other ruling: the published 0.9.0 tag, release and
public API stay intact. Each ruling states under "0.9.0 compatibility" whether it is breaking and, if so, when
and how it lands.

## Index

| # | Title | Status | Breaking for 0.9.0 callers |
| --- | --- | --- | --- |
| [0000](0000-standing-rulings.md) | Standing rulings of the Codex handoff | Confirmed with amendments | No |
| [0001](0001-single-session-api.md) | One session API, one `WorldView`, one `Grounder` | Accepted-deferred-to-0.10.0 | Stage B only |
| [0002](0002-corpus-consolidation.md) | One corpus under `validation/corpus` | Accepted-deferred-to-0.10.0 | Stage B only |
| [0003](0003-license-mit.md) | MIT license only | Accepted | No |
| [0004](0004-ub-mode.md) | `check.sh ub`: Miri and AddressSanitizer | Accepted | No |
| [0005](0005-deny-allow-attributes.md) | Deny `allow_attributes` | Accepted | No |
| [0006](0006-themelios-pin.md) | The Cargo pin is the themelios source of truth | Accepted | No |
| [0007](0007-macos-coverage.md) | Coverage on macOS with one floor from one report | Confirmed | No |
| [0008](0008-preserve-0.9.0.md) | Preserve the 0.9.0 release | Accepted | No |
| [0009](0009-performance-mandate.md) | Performance mandate against clingo | Confirmed with amendments | No |
| [0010](0010-standing-bar.md) | Standing bar: mission-critical, KR-first, MVC | Accepted | No |
| [0011](0011-gpu-backends.md) | GPU backends: one contract, native hosts, Metal first | Confirmed with amendments | Stage B only |
| [0012](0012-cleanup-and-optimization.md) | The 0.10.0 cleanup and optimization pass | Accepted | Stage B only |
| [0013](0013-krml-consumer.md) | KRML as a consumer | Accepted | No |
| [0014](0014-rulings-check.md) | Shared ruling-card check: standalone repo | Accepted | No |
| [0015](0015-output-and-receipt-identity.md) | What stays identical: answers, printing, order and receipts | Proposed | No |
| [0016](0016-rust-api-clean-break.md) | Rust API breaks in 0.10.0: deprecate first or clean break | Proposed | No |
| [0017](0017-corpus-index-and-linden-import.md) | The corpus index before Stage B, and a curated linden import | Proposed | No |
| [0018](0018-an-asp-corpus-in-kr-domains-form.md) | An ASP corpus, filed by problem, complete before the 0.10.0 solver work | Confirmed | Measurement interfaces only |
| [0019](0019-arithmetic-failures-in-a-rule.md) | An arithmetic failure in a rule: omit what has no value, refuse what cannot be held | Confirmed | No |
| [0020](0020-names-levels-and-the-literature.md) | Names are words of the theory; two levels joined by proofs | Confirmed | In 0.10.0 only |

# 0016 Rust API breaks in 0.10.0: deprecate first or clean break

**Status:** Proposed. Drafted for the owner's confirmation. It binds nobody and is not implemented.

**Date:** 2026-12-10

## Decision

Card: none (typed)
Asked: none (typed)
Picked, 6:23 PM America/Chicago: "Breaking a public API for version 0.10.0 is acceptable so long as it's an actual improvement"
Picked, 6:26 PM America/Chicago: "I don't mind deprecate-first but I also don't mind a clean break and replacement since we have almost no users to my knowledge (of the API itself) and zetesis has always been clearly marked as experimental"
Picked, 6:28 PM America/Chicago: "this can be left to a discussion between me and implementing agent"
Meaning: operationalization by the 0.10.0 implementer, of three messages typed on 2026-12-08: a breaking
change to the public Rust API is acceptable in 0.10.0 when it is an actual improvement, by either route:
deprecate first, as 0008 stages it, or a clean break and replacement. The third message answered whether the
allowance also covers CLI flags and output, JSON fields, exit statuses, manifest formats and receipts: that is
settled case by case between the owner and the implementer, and until they agree those surfaces stay under
0008.

## Context

[0008](0008-preserve-0.9.0.md) Ruling 4 schedules every breaking change for 0.10.0 after a deprecation
ships additively in 0.9.x, and Ruling 5 holds Stage B until that 0.9.x release exists.
[0012](0012-cleanup-and-optimization.md) applies the same staging to the 0.10.0 cleanup. Its card of
2026-12-04 on how far the cleanup may cut the public API settled on deprecation in 0.9.x and removal in
0.10.0, and its §5 states the rule: no removal without a deprecation first. 0008's Context
already records that "the Rust API is experimental, not SemVer-stable", and no crate is published to a
registry: a consumer depends on the source tree by git or path.

The 0.10.0 plan expects some Rust API changes to be improvements whose deprecation-first route would cost
a 0.9.x release and a period of carrying both forms, for an API with almost no users. OD-5 admits a second
route for those changes. Because it changes 0008 Rulings 4 and 5 and 0012 §5, it is recorded here as a ruling
before any clean break merges to `main`.

## Ruling

1. **Scope: the Rust API.** This ruling covers Rust items a consumer reaches from a crate root of the
   workspace, as 0008's Context defines them, and the consumer fixture
   `crates/zetesis/tests/fixtures/consumer`. Surfaces beyond the Rust API are governed by item 7.
2. **Two routes in 0.10.0.** A breaking Rust API change in 0.10.0 takes one of two routes:
   - **deprecate first**, as 0008 Rulings 4 and 5 and 0012 §5 state; or
   - **clean break and replacement**, without a 0.9.x deprecation release, when the owner accepts the
     particular break as an improvement. The acceptance is recorded with the change: the item, its
     replacement and the reason it is an improvement.
3. **What a clean break carries.** The pull request that makes it:
   - adds migration notes to the changelog and to the affected manual pages: the old item, its
     replacement and how to move;
   - updates every workspace consumer and the consumer fixture, so `scripts/check.sh full` stays green;
   - leaves outputs and receipts as [0008](0008-preserve-0.9.0.md) Ruling 6 and, once accepted, proposed
     ruling [0015](0015-output-and-receipt-identity.md) require. A Rust API break does not license an
     output or receipt change.
4. **`main` becomes the 0.10.0 line.** Once the first clean break merges to `main`, `main` is the 0.10.0
   line. A 0.9.x fix is then cut from `release/0.9`, made at the last 0.9.x tag.
5. **Amended.** This ruling amends 0008 Rulings 4 and 5, 0012 §5's first bullet, and the Meaning of 0012's
   2026-12-04 card on the public API, only by adding the clean-break route of Ruling 2. For every other
   change, deprecate-first stays the rule.
6. **Unchanged.** 0008 Rulings 1 and 2 (the tag is never touched and stays reproducible) and Ruling 6
   (outputs) stand. 0008 Ruling 7's machine check applies to 0.10.0 in this form: the release's public
   API diff against `v0.9.0` lists exactly the breaks its changelog names, and additions.
7. **Surfaces beyond the Rust API.** CLI flags and output, JSON fields, exit statuses, record and manifest
   formats and receipts stay under 0008, unless the owner and the implementer agree on a particular case;
   the agreement is recorded with that case. The owner is asked to pick one of these for the statistics
   output:
   - **(a)** No standing extension: every case is agreed separately.
   - **(b)** The human-readable `--stats` text on standard error may be redesigned in 0.10.0, as a clean
     break, for legibility to users who are not specialists. The `--stats --json` statistics stay
     additive: fields are added, none removed or reinterpreted, under 0008 and proposed 0015.

   The draft recommends (b). It follows the owner's direction of 2026-12-10 that the 0.10.x statistics
   be meaningful and legible to ordinary users, not only to specialists; that reading is the drafter's,
   not the owner's ruling.

## Consequences

- A Rust API improvement no longer waits for a 0.9.x deprecation release when the owner accepts it as a
  clean break.
- Consumers that depend on the Rust API by git follow the migration notes when they move to 0.10.0.
- After the first clean break, 0.9.x fixes come only from `release/0.9`.
- Output, JSON and receipt compatibility does not change because of this ruling.

## 0.9.0 compatibility

Not breaking for 0.9.0. The `v0.9.0` tag, its release and `release/0.9` are untouched. A clean break lands
only on the 0.10.0 line.

## Implementation notes

1. Add to CONTRIBUTING the clean-break checklist of Ruling 3 and the 0.10.0 form of the API-diff check of
   Ruling 5. *Accept:* the checklist names the changelog entry, the migration notes, the consumer
   fixture and `scripts/check.sh full`.
2. Record each accepted clean break in the changelog with the owner's acceptance. *Accept:* the 0.10.0
   API diff against `v0.9.0` and the changelog name the same breaks.

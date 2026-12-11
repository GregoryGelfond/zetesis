# 0017 The corpus index before Stage B, and a curated linden import

**Status:** Proposed. Drafted for the owner's confirmation. It binds nobody and is not implemented.

**Date:** 2026-12-11

## Decision

Card: none (typed)
Asked: none (typed)
Picked, 2:31 PM America/Chicago: "publishing the corpus is fine"
Meaning: operationalization by the 0.10.0 implementer, of a message typed on 2026-12-10 and relayed by
the Chief of Staff in the 0.10.0 kickoff addendum: the curated corpus derived from linden's may be
published in the zetesis repository like any other change. Writing to linden stays forbidden. The
owner decided the publication; the index location and the import rules below are drafting for his
confirmation.

## Context

[0002](0002-corpus-consolidation.md) Ruling 2 names `validation/corpus/manifest.json`, schema 3, as the
one stable manifest, and its Stage A adds that file as an index over the current locations. The path is
taken: `validation/corpus/manifest.json` is the schema 1 target manifest of the 94 correctness contracts.
Its bytes are sealed by SHA-256 in `crates/zetesis-validation` (its comparison reader and an integration
test), and the byte-identity harness reads it. Replacing it in Stage A would break those readers, which 0002 keeps
until 0.10.0.

0002 Ruling 3 says there is no shared corpus with linden and that linden keeps its own. The 0.10.0
plan adds a curated copy of linden's corpus (361 cases over 47 problems at linden `1eaf0498`) as
zetesis entries, with clingo 5.8.3 oracle records. That is not a shared corpus: zetesis copies at a
pinned revision and nothing flows back. 0002 does not say so, and the owner's message above is the
decision to publish such a copy.

## Ruling

1. **Index location until Stage B.** The schema 3 index of 0002 lives at
   `validation/corpus/index.json`. The schema 1 `validation/corpus/manifest.json` stays as it is.
   Stage B, in 0.10.0, renames the index to `manifest.json` and retires the schema 1 file and its seals
   in one change. Everything else 0002 says about schema 3 applies to `index.json` unchanged.
2. **The index is generated and checked.** `zetesis-corpus index` writes `index.json` from the
   current manifests, and `zetesis-corpus check` verifies that the file is what `index` writes and
   that every entry's file hashes, include graph, ids and aliases hold. `scripts/check.sh portable`
   runs the check. The subcommands belong to `zetesis-corpus`, which already has subcommands, rather
   than to `zetesis-validate`, which has none.
3. **A one-way, pinned linden import.** zetesis may copy programs from linden's corpus:
   - at one recorded linden commit and `corpus/` tree hash, read with `git show` or `git archive`;
     nothing is written to linden, and linden's tools are not run;
   - into a directory of its own under `validation/corpus/`, as entries with `origin.kind =
     "vendored"`, the linden path as `derived_from`, and linden's license recorded;
   - with every changed byte recorded with its reason, and clingo 5.8.3 oracle records per entry;
   - refreshed only by a new import at a new recorded commit, which retires the ids whose bytes or
     contracts change, as 0002 Ruling 2 requires.
4. **Amended.** This ruling amends 0002 Ruling 2 (the file name, until Stage B), its Stage A and
   Implementation note 1 (the subcommands' binary), and Ruling 3 (by adding the one-way import of
   Ruling 3 here). No shared package, submodule or dependency in either direction
   is admitted; the rest of 0002 Ruling 3 stands.

## Consequences

- The schema 1 readers and seals keep working through 0.9.x; the index is added beside them.
- A saved report can name a linden-derived program by a zetesis id, rerunnable from a checkout.
- linden's corpus can move on without breaking zetesis; zetesis follows by a new import.

## 0.9.0 compatibility

Not breaking. `index.json` and the imported entries are additions. The rename to `manifest.json` is
part of 0002's Stage B and waits for 0.10.0 with it.

## Implementation notes

1. `validation/corpus/README.md` defines schema 3; `zetesis-corpus index` writes `index.json` from the
   current manifests; `zetesis-corpus check` runs in `scripts/check.sh portable`.
2. The linden import lands as its own change, with the linden commit and tree hash, the changed-bytes
   record and the oracle records.

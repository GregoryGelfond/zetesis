# 0002 One corpus under `validation/corpus`

**Status:** Accepted-deferred-to-0.10.0. The additive index and the missing inputs land in 0.9.x (Stage A).
Moving the files waits for 0.10.0 (Stage B).

**Date:** 2026-12-04

## Decision

Card: "Shared test corpus for zetesis and linden?", 2026-12-04 8:48 AM America/Chicago
Asked: Shared test corpus for zetesis and linden? Options: "Extract a versioned, solver-neutral corpus
(recommended)" / "Consolidate in-repo, linden copies" / "Defer until linden needs it"
Picked: "Extract a versioned, solver-neutral corpus (recommended)" (withdrawn)

Card: none (typed)
Asked: none (typed)
Picked, 8:48 AM America/Chicago: "wait - no"
Picked, 8:48 AM America/Chicago: "linden has it's own corpus"

Card: "Zetesis corpus, now that linden has its own?", 2026-12-04 8:49 AM America/Chicago
Asked: Zetesis corpus, now that linden has its own? Options: "Consolidate in zetesis" / "Leave it as is"
Picked: "Consolidate in zetesis"
Meaning: recommendation he selected, prepared by Chief of Staff and Zetesis Architect: the prose that
preceded the final card, consolidating under `validation/corpus` with a stable manifest and dropping
the shared-with-linden goal. The withdrawn first pick is not standing.

Card: "Approve the two-stage plan (additive in 0.9.x, breaking in 0.10.0)?", 2026-12-04 9:14 AM America/Chicago
Asked: Approve the two-stage plan (additive in 0.9.x, breaking in 0.10.0)? Options: "Yes, two stages as proposed" /
"Keep it all additive for now; no 0.10.0 yet"
Picked: "Yes, two stages as proposed"
Meaning: recommendation he selected, prepared by Chief of Staff and Zetesis Architect: additive changes
in 0.9.x, breaking changes in 0.10.0, with `release/0.9` kept for hotfixes. This confirms the staging
already written in this ruling.

## Context

The programs zetesis is tested and measured against live in several places, each with its own manifest
dialect (counts at `7da81a06`):

| Place | Content | Manifest |
| --- | --- | --- |
| `validation/corpus/` (111 files) | 108 byte-exact kr-domains sources at `38f0660d`, plus the target manifest with source hashes, include graph and 94 runnable contracts | `validation/corpus/manifest.json`, schema 1 |
| `examples/correctness/` (111 files) | The same 94 cases adapted to be self-contained (annotations removed; `original_sha256` and `source_sha256` recorded) | `examples/correctness/manifest.json`, schema 2 |
| `examples/vaelii-exact/` (14), `examples/vaelii-reconstructed/` (17), `examples/vaelii-slow/` (1) | Exact and reconstructed Vaelii-shaped programs, and the three that exceed the child timeout | One bundle per directory, schema 1 (`root`, `cases[{entry, contract, files}]`) |
| `examples/family-crossing/` (5), `examples/scalability/` (42) | Integrated Family Crossing; the scalability workloads | Per-directory manifests |
| `validation/upstream/clingo-5.8.2/curated/` (28) | Curated clingo-upstream programs | `manifest.json` beside it |
| *Not in the repository* | The Guerin programs, the `horizon` planning variants, the reported-default and ar51 inputs | Only the SHA-256 of each panel's manifest, in `docs/book/reference/observations/cpu-0.9.0-release-cases.json` (`panels[].manifest_sha256`) |

The last row matters. Of the 13 losses of 10× or more at one worker in the 0.9.0 comparison, 11 are in panels
(Guerin, `horizon`, `reported-default-120s`, `reported-workloads`) that cannot be rerun from a checkout. Only
`chain-2000` (`series22`) and `cover60` (`vaelii-exact-11`) are in-tree. The recorded case names carry
machine-local paths (`Documents/...`, `Worktrees/...`). The only Guerin text in the tree is a note in
`examples/scalability/README.md:51` that its two classical problems were *independently authored*. The handoff
states the same gap (`HANDOFF-CODEX.md:119–121`; [0000](0000-standing-rulings.md) O4).
AGENTS.md asks that "reproducible fixtures" stay in the repository.

## Ruling

1. **One corpus, one root: `validation/corpus/`.** Every program zetesis is validated or measured against is
   an entry of one corpus. This includes the correctness catalog, the Vaelii-shaped programs, Family
   Crossing, the scalability workloads and the Guerin and planning inputs the 0.9.0 panels used.
2. **One stable manifest.** `validation/corpus/manifest.json`, schema 3, indexes every entry. Entry
   identities are stable and independent of paths. The corpus has a version; any change to an entry's bytes or
   contract retires its id and adds a new one, so a saved report always names exactly one program.
3. **No shared corpus with linden.** The corpus is zetesis's. linden keeps its own. Nothing here is a package,
   crate or submodule that linden depends on, and nothing is shaped to make that easy at the cost of
   zetesis's needs. This supersedes the earlier answer.
4. **Bytes are preserved.** Third-party sources stay byte-exact with their hashes, as CONTRIBUTING requires
   ("Preserve byte-exact corpus attributes and source hashes"). A program that cannot be vendored (license, size)
   is an entry with `origin.kind = "external"`, a hash and fetch instructions, never a silently absent file.
5. **Panels are manifests.** The performance panels of [0009](0009-performance-mandate.md) are lists of entry
   ids in the same manifest, so a panel can be rerun by id from a checkout.

### Manifest schema 3 (sketch)

```json
{
  "schema_version": 3,
  "corpus_version": "1",
  "entries": [
    {
      "id": "kr-domains/shortest-path/variant-01/01-basic",
      "program": "authored/correctness/scenarios/shortest-path/variant-01/01-basic.lp",
      "files": [{ "path": "…", "sha256": "…", "includes": [{ "spelling": "…", "target": "…" }] }],
      "expected": {
        "satisfiability": "sat",
        "family": "all",
        "model_count": 1,
        "cost": null,
        "witnesses": [],
        "required_symbols": []
      },
      "oracle": { "tool": "clingo", "version": "5.8.2", "verdict": "sat", "recorded": "2026-11-29", "timeout_s": 120 },
      "origin": { "kind": "vendored", "upstream": "https://github.com/GregoryGelfond/kr-domains", "revision": "38f0660d…", "license": "MIT", "derived_from": "kr-domains/…" },
      "flags": ["optimization", "slow"],
      "aliases": ["examples/correctness/scenarios/shortest-path/variant-01/01-basic.lp"]
    }
  ],
  "panels": [{ "id": "horizon", "entries": ["…"], "process_timeout_s": 120 }],
  "retired": [{ "id": "…", "replaced_by": "…", "reason": "…" }]
}
```

`expected` is the existing contract (`satisfiability`, `family`, `model_count`, `cost`, `witnesses`,
`required_symbols`) unchanged. `oracle` records the clingo verdict that qualifies an entry whose answer set
count is not authored, and is `null` for entries that have only an authored contract. `origin.kind` is one of
`vendored`, `authored`, `generated` (with its generator, seed and size, as `gen.py` records today),
`reconstructed` and `external`. `flags` is a closed list (`slow`, `optimization`, `external`, `gpu`,
`no-oracle`) defined in the corpus README. `aliases` lists every earlier path and identity so saved reports
stay readable.

### Target layout (Stage B)

```
validation/corpus/
  README.md           manifest.json
  sources/kr-domains/ byte-exact originals (today's validation/corpus/kr-domains)
  authored/correctness/        adapted cases (today's examples/correctness)
  authored/vaelii-exact/  authored/vaelii-reconstructed/  authored/vaelii-slow/
  authored/family-crossing/    authored/scalability/
  upstream/clingo-5.8.2/curated/
  planning/ guerin/            the inputs of the 0.9.0 panels that were not in the tree
```

`examples/` keeps only teaching examples that are not corpus entries (`alternatives.lp`, `choices.lp`,
`reachability.lp` and the like).

## Consequences

- A reported case is rerunnable by id from a checkout, which [0009](0009-performance-mandate.md) needs.
- The release record's case names stay as recorded. The alias table is the bridge; dated records are not
  rewritten.
- `zetesis-validation` and `zetesis-bench` read one manifest dialect instead of three. The schema 1 and 2
  readers stay until 0.10.0.
- Vendoring the Guerin programs depends on their license. If it does not permit it, those entries are
  `external` and the offline gates exclude them while the performance gate (which runs on a prepared host) does not.

## 0.9.0 compatibility

The tag does not move. Path moves happen on `main` only, so `v0.9.0` reproduces from its own tree with every
file where the release recorded it ([0008](0008-preserve-0.9.0.md)).
Gregory confirmed this staging on the 9:14 AM America/Chicago card "Approve the two-stage plan (additive in 0.9.x, breaking in 0.10.0)?", picking "Yes, two stages as proposed":
additive changes in 0.9.x, breaking changes in 0.10.0, with `release/0.9` kept for hotfixes.

- **Stage A, additive, 0.9.x.** Add `validation/corpus/manifest.json` (schema 3) as an *index* over the current
  locations, with ids and aliases but no moves. Add the missing Guerin, planning and reported-default inputs
  as new entries. Let the readers accept schemas 1, 2 and 3. Add the generator and checker as new
  subcommands of `zetesis-validate`. Nothing existing changes. Not breaking.
- **Stage B, 0.10.0.** Move the files per the target layout. This breaks the following for callers of the
  0.9.0 layout, and is why it waits:
  `zetesis-bench run`'s default corpus argument `examples/correctness` (`crates/zetesis-bench/src/run.rs:152`),
  `zetesis-validate`'s default (`crates/zetesis-validation/src/corpus_comparison/config.rs:21`, `corpus.rs:355`),
  the documented commands that name `examples/correctness/...` (README, book), the saved-report paths, and test
  fixtures that read the old paths (for example `crates/zetesis-cli/tests/fixtures/correctness/`). Deprecation
  path in 0.9.x: both tools print, when given an old path, the new id and location from the alias table.
  In 0.10.0 the old path is refused with that message.

## Implementation notes

For Forge, in order, each a scoped PR:

1. Corpus README and schema 3 definition in `validation/corpus/README.md`; `zetesis-validate corpus index`
   writes the manifest from the existing ones, and `corpus check` verifies every hash, include graph and
   alias. Acceptance: `scripts/check.sh portable` includes `corpus check`; the index lists every program the
   in-tree 0.9.0 panels ran (the 94 correctness cases, Family Crossing, the Vaelii and scalability workloads, the
   curated programs) with no duplicate id.
2. Bring in the missing 0.9.0 panel inputs with provenance and hashes that match `panels[].manifest_sha256`
   where the bytes are recoverable, and an explicit `external` entry where not. Do not fabricate a contract
   (the 0.9.0 record states `guerin/knapsack` and `guerin/wolf-goat-cabbage` have none).
3. Readers accept schema 1–3; both tools resolve ids and aliases. Acceptance: the existing oracle and
   `zetesis-bench` campaigns produce the same qualified populations as before (94, 117, 21 workloads).
4. Stage B moves in one commit with `git mv` so history follows, on `main` only after the 0.9.x release.
   Acceptance: `scripts/check.sh portable` and `scripts/check.sh oracle` pass; the `zetesis-maintenance`
   link check passes; the alias table maps every old path.

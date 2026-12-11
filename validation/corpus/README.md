# Regression corpus

`kr-domains/` contains the **108 byte-exact required source files** at revision
`38f0660ded448ed268c5a68759ceb0e2840dd497` of
[GregoryGelfond/kr-domains](https://github.com/GregoryGelfond/kr-domains).
Relative paths are preserved so every original include resolves unchanged.
The 94 runnable entry points and every expected SHA-256 digest are in the
[target manifest](../../validation/corpus/manifest.json).
The other 47 source files are excluded because they are clingcon encodings or
include those encodings. Their exclusion evidence remains in the manifest.

The snapshot retains its original [MIT license](kr-domains/LICENSE), copyright
Gregory Gelfond. Do not edit these sources to make the solver accept them. An
upstream refresh must update the revision, hashes, include graph and contracts
together; a minimized solver regression belongs in a separate authored fixture.

Native loading tests and full solving comparisons are distinct. A successful
parse or an expected unsupported-feature diagnostic does not satisfy a full
case. Full compatibility requires a completed native solve and parity with the
external oracle, including the relevant optimization and output contracts.
The initial snapshot is vendored to make these regressions available offline;
clingo is installed separately and is never a runtime solver dependency.

## The corpus index

[`index.json`](index.json) gives every program zetesis is validated or
measured against one stable id, over the files' current locations
(rulings [0002](../../docs/rulings/0002-corpus-consolidation.md) and
[0017](../../docs/rulings/0017-corpus-index-and-linden-import.md), the latter
proposed). It is generated, never edited by hand:

```sh
cargo run -p zetesis-validation --bin zetesis-corpus -- index    # write it
cargo run -p zetesis-validation --bin zetesis-corpus -- check    # verify it
```

`index` reads the manifests listed in its `sources`, recomputes every file's
SHA-256 and parses its `#include` directives, and refuses any difference from
what a manifest records. `check` also requires the committed file to equal
what `index` writes; `scripts/check.sh portable` runs it. Neither runs a
solver.

### Schema 3

Every path is relative to the repository root and uses `/`.

| Field | Meaning |
| --- | --- |
| `schema_version` | `3` |
| `corpus_version` | The corpus version. A change to an entry's bytes or contract retires its id. |
| `sources[]` | Each manifest read: `path` and `sha256` of its bytes. |
| `entries[].id` | Stable identity, independent of file locations. |
| `entries[].program` | The entry file a solver is given. |
| `entries[].files[]` | The program and every file it includes, transitively, in breadth-first order: `path`, `sha256`, and `includes[]` of `spelling` (as written) and `target` (resolved from the including file's directory). |
| `entries[].contract` | Where the expected result is recorded: `{manifest, case}`, the case's key in that manifest, or `{code}`, the Rust item that states it. Until Stage B the contract stays there. |
| `entries[].origin` | `kind` (below), and when known `upstream`, `revision`, `license`, `derived_from` (`path` and `sha256` of the original an adapted program came from), and `record`, the file that states the provenance. |
| `entries[].flags` | A closed list: `slow` (run separately for its length) and `optimization` (the contract is the optimal family). Omitted when empty. |
| `entries[].aliases` | Every earlier path of the program, so saved reports stay readable. |
| `panels[]` | `id`, `description` (what runs it) and `entries[]` of `id` and, when given, `constants`: values by name, as terms, as `zetesis solve -c NAME=VALUE` takes them. |
| `retired[]` | `id`, `replaced_by` and `reason` of each id no longer in use. |

Origin kinds: `vendored` (third-party bytes with their upstream identity),
`authored` (written for this repository), `generated` (produced by a
generator in the repository), `reconstructed` (generated to match the shape
of a third-party workload without being it).

Ids follow today's paths: `kr-domains/<path>` for the correctness catalog,
`clingo-curated/<id>` for the curated clingo programs, and for everything
under `examples/` its path there; each without `.lp`. The panels are the
three populations the 0.9.0 campaigns ran, taken from the code that runs
them: `correctness-94`, `corpus-117` and `scalability-21`.

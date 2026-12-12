# Debt removed in 0.10.0

What 0.10.0 removes or replaces, and what a reader of older reports and
scripts must know. Each item names the ruling that requires it.

## The corpus tree (ruling 0018)

The corpus is one tree under `corpus/`, with `corpus/index.json`, named
batches under `corpus/batches/` and each contract in its program's header.

### Removed

- `examples/correctness/`, its schema 1 manifest and its seal. The cleaned
  copies and their recorded edits are gone; each program now exists once.
- `validation/corpus/` (the kr-domains originals, `manifest.json` and the
  schema 3 `index.json`). The programs moved into `corpus/`; their old paths
  are aliases in the index.
- The "original view" of the corpus comparison (`zetesis-validate --corpus`
  and `--manifest`), which compared cleaned copies with originals. With one
  copy of each program there is nothing to compare.
- `zetesis-corpus verify-examples`. `zetesis-corpus verify-batch [BATCH]`
  replaces it and reports the batch and index digests.
- The opt-in test `example_parity::`, which compared the originals with the
  cleaned copies under clingo. `batch_contracts::` replaces its contract half:
  every program of the correctness batch against its header contract, under
  the batch's profile.
- Three supplied programs (draw poker, family crossing, wide Mastermind), with
  their bundle manifests and tests. The README's measured rows for them stay,
  without links. Their ids are retired without a link. Rewrites in the house
  style are to be added with `zetesis-corpus add --replaces`.

### Changed

- The `corpus` benchmark suite is the 94-program correctness batch and the two
  Vaelii bundles: 116 cases. It was 117 with Family Crossing.
- Performance and matrix reports record `batch_sha256` where they recorded
  `manifest_sha256`. Their input seals name the batch file and
  `corpus/index.json` in place of the manifest and its licence.
- The corpus comparison report is schema 2. It records `batch`,
  `batch_sha256` and `index_sha256`, and one `contract` for each case, in
  place of `revision`, `manifest_sha256`, `reference_toolchain`,
  `corpus_view`, `example_contract` and `original_sha256`.
- Workload identities change. An identity hashes the entry path and, for a
  batch program, the batch seal, so every moved program has a new identity.
  Older reports keep their own identities; their paths resolve through the
  index's aliases.
- Case paths are repository-relative (`corpus/standalone/n-queens/variant-01.lp`).
  The roots of `zetesis test corpus`, `zetesis test scalability`,
  `zetesis-bench run` and `--examples` default to the repository root `.`.
- `curated::open` takes the repository root. The curated manifest's case paths
  name corpus files, and its licence path is repository-relative; the 24
  programs are byte for byte the ones the assertions decode to.
- `scripts/byte-identity.sh` reads a batch (`--batch NAME`, default
  `correctness`) and takes each digest from the index. `--manifest` remains
  for its own self-test fixtures.
- The n-queens variant 01 program sets its size with `#const n = 8.`, the edit
  its cleaned copy recorded, so that a workload can amend the size.

### Kept as they were

Dated records are not rewritten. The measurement pages keep the case names
they recorded; their links to moved files are pinned to the last commit that
holds those files. The release observation tool keeps the historical case
paths it checks against.

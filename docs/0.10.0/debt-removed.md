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
- `zetesis-corpus verify-examples`, `verify-batch`, `verify`, `compare` and
  `index`. `zetesis-corpus` keeps `check`, `add` and `retire`.
- The index's derived fields: each entry's file list, digests and include
  closures. The index is schema 5, the registry only; an edited program keeps
  its id, and a run seals the bytes it reads.
- The curated campaign: `zetesis_validation::curated`, the `selected` comparison
  (`selected::run`, its `Request`, `Report` and `Limits`) and
  `validation/upstream/clingo-5.8.2/` with its manifest, assertion excerpts
  and C++ decoder. The 24 programs are the `curated` batch, each with the
  contract its clingo test asserted written once into its header; their
  origin records cite the tests. The shared execution types stay in
  `selected`.
- The contracts of the campaign programs that lived only in manifests under
  `examples/`: each is now in its program's header. The manifests still
  repeat them until batches replace the manifests.
- The reconstructed Vaelii n-queens program (`queens12`), retired: a board of
  another size is a `#const` override of a kr-domains encoding.
- The opt-in test `example_parity::`, which compared the originals with the
  cleaned copies under clingo. `registry_contracts::` replaces its contract
  half: elenctic 1.1.0 judges the header contract of every live program in the
  registry, with named exclusions.
- Three supplied programs (draw poker, family crossing, wide Mastermind), with
  their bundle manifests and tests. The README's measured rows for them stay,
  without links. Their ids are retired, each with a link to its rewrite in
  the house style: `instances/draw-poker/variant-01/01-straight-flushes`,
  `instances/bridge-crossing/variant-01/01-family-of-five` and
  `instances/mastermind/variant-01/01-six-positions-eight-colours`.

- The clingo comparison of the corpus (corpus runner, section 8):
  `zetesis test corpus`, the `zetesis-validate` binary, `scripts/validate.sh`
  and `zetesis_validation::corpus_comparison`, with its clingo run, its
  answer-parity decision and its device-telemetry qualification.
  `zetesis-corpus test BATCH` judges each program's elenctic contract with
  zetesis; the `correctness_answers` test, bound to the batch and to every
  file's digest, compares the release build with clingo 5.8.3's recorded
  complete answers; the oracle gate runs elenctic itself. The
  answer decoders in `zetesis_validation::answers` stay.

### Changed

- The `corpus` benchmark suite is the 94-program correctness batch and the two
  Vaelii bundles: 115 cases. It was 117 with Family Crossing and `queens12`.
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
- Batch files are schema 2. The profile bounds a case of a library run,
  `deadline_seconds` and `answer_bytes`, in place of schema 1's
  `process_timeout_seconds` and `max_output_bytes`, which bounded a solver
  process; a schema 1 batch is refused. The batch digests change, and with
  them the identity of every batch workload.
- `scripts/byte-identity.sh` reads a batch (`--batch NAME`, default
  `correctness`) and seals each file a case reads as it reads it. `--manifest` remains
  for its own self-test fixtures.
- The n-queens variant 01 program sets its size with `#const n = 8.`, the edit
  its cleaned copy recorded, so that a workload can amend the size.

### Kept as they were

Dated records are not rewritten. The measurement pages keep the case names
they recorded; their links to moved files are pinned to the last commit that
holds those files. The release observation tool keeps the historical case
paths it checks against.

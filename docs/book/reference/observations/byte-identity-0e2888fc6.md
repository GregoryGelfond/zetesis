# Byte-identity baseline at `0e2888fc6`

<!-- A dated record: its commands keep the spellings of the binaries it records. -->

This record runs the byte-identity harness, `scripts/byte-identity.sh`, on the CPU corpus at the base commit
`0e2888fc6`. It runs the base against itself, which is the harness's acceptance run, and the base against
the 0.10.0 integration head `678f57353`. It is the baseline that later 0.10.0 changes are compared with
(rulings [0008](https://github.com/GregoryGelfond/zetesis/blob/main/docs/rulings/0008-preserve-0.9.0.md) Ruling 6 and
[0000](https://github.com/GregoryGelfond/zetesis/blob/main/docs/rulings/0000-standing-rulings.md) O2).

## What the harness compares

For each of the 94 runnable programs in `validation/corpus/manifest.json`, the harness runs `solve --all` at
one worker and at many workers, on a base and on a head executable. It gives three verdicts.

- **Text.** Standard output and the exit status, byte for byte, after one normalization: lines that start
  with `Backend: ` (backend and worker count) or `Time: ` (wall times) are removed. No other line is changed.
- **Semantic.** From `--json`: the answer family as a sorted list, with duplicates kept so multiplicities
  count; each answer's full model, shown atoms and terms, and costs; the outcome's status, completion,
  coverage, published count, projection, interruption, stop and error; and, when optimizing, optimality,
  the number of tied optima and the optimal costs (`scripts/byte-identity/semantic.jq`). A bounded run,
  `--answers 2`, must return distinct members of the full family, as many as two allows.
- **Receipts.** From `--stats --json`: every populated statistics field, by family
  (`scripts/byte-identity/receipt-families.tsv`).

Every statistics field has a class in that table. A populated field without one fails the run.

| Class | Content | Requirement |
| --- | --- | --- |
| G | grounding and Join charged work and byte receipts | equal to the base at each worker count; equal at one and many workers |
| S | search, membership and model-construction work and counts | equal to the base at the same worker count |
| M | storage receipts and peak bytes | equal to the base at the same worker count |
| schedule | region workers and query division | reported; not compared |
| timing | clock readings, the executable path, timer scaffolding | excluded |

The 94 programs populate 699 distinct field paths at both worker counts: 466 G, 122 S, 14 M, 9 schedule and
88 timing. `source_evaluation` counts as G, as in the 0.9.0 record. `execution`, `hybrid_execution` and
`terminal_execution` are null on every CPU-corpus run. They have no row, so they fail as unclassified when a
route first fills them. `grounding_attribution.operators` holds operator durations in nanoseconds, although
its key has no unit, so it is timing.

The harness also repeats the base at many workers, for text and receipts. A many-worker comparison that
differs on a case where the base's own repeats also differ is reported as `unstable`, not as a failure. It
is counted in the summary.

## Commands

The executables are CPU release builds, each in its own checkout and target directory:

```sh
cargo build --locked --release --no-default-features -p zetesis-cli --target-dir target/cpu-release
```

```sh
scripts/byte-identity.sh --base "$BASE" --head "$BASE" --out "$OUT/base-vs-base" --threads 14 --repeats 5
scripts/byte-identity.sh --base "$BASE" --head "$HEAD" --out "$OUT/base-vs-head" --threads 14 --repeats 5
```

The [base-against-base verdicts](byte-identity-0e2888fc6-base.tsv) and the
[base-against-head verdicts](byte-identity-0e2888fc6-head-678f57353.tsv) are retained, one row per program.

## Identities

| Item | Value |
| --- | --- |
| Host | Apple M4 Pro, 48 GiB, macOS 27.2.1 (Darwin 27.2.0, arm64) |
| Toolchain | rustc 1.97.1 (`8bab26f4f`, 2026-07-14) |
| Base | `0e2888fc6`, executable SHA-256 `6ca88f65504aac9326a604e2a9e7e5c33b154eafb5acb7dbe691022f9c740de0` |
| Head | `678f57353`, executable SHA-256 `6d14e440a68e4b96434e2c4f4a0df9ba738913120671b4a9e980a3c6d3c98140` |
| Version line | `zetesis 0.9.0` for both |
| Manifest SHA-256 | `372f44c59f3b6c530d50e6683e087dbceda028d54195b9f1de1ef610803c71fb` |
| Harness SHA-256 | `9f276ffd9f873e5ba7ecc3c01d288e41a5a53ec1fb5252d0964809e3a3534008` (the script, both jq programs and the table, concatenated) |
| Runs | 2026-12-10 22:48 and 22:49 UTC; workers 1 and 14; 5 repeats; 300 s limit per solve |

## Results

Both runs pass every required verdict. Counts are programs out of 94.

| Verdict | Base against base | Base against head |
| --- | --- | --- |
| Text at one worker | 94 same | 94 same |
| Text at 14 workers | 85 same, 9 unstable | 85 same, 9 unstable |
| Semantic at one and at 14 workers | 94 same | 94 same |
| Semantic, one against 14 workers | 94 same | 94 same |
| Bounded run | 94 valid | 94 valid |
| G at one and at 14 workers | 94 same | 94 same |
| G, one against 14 workers | 94 same | 94 same |
| S at one worker | 94 same | 94 same |
| S at 14 workers | 78 same, 16 unstable | 79 same, 15 unstable |
| M at one worker | 94 same | 94 same |
| M at 14 workers | 93 same, 1 unstable | 94 same |
| Unclassified fields | none | none |

Recorded, not required:

| Observation | Base against base | Base against head |
| --- | --- | --- |
| Base text varies between repeats at 14 workers | 9 | 9 |
| Text differs between one and 14 workers | 9 | 9 |
| Base S varies between repeats at 14 workers | 17 | 19 |
| S differs between one and 14 workers | 81 | 81 |
| Base M varies between repeats at 14 workers | 2 | 2 |

### Answer order at many workers

The same nine programs vary in both runs: the six `standalone/n-queens` variants and
`scenarios/task-allocation/variant-04` programs `01-basic`, `03-agent-serialization` and `05-larger-mix`.
On each, the semantic family is identical; only the order of the printed answers changes. At one worker,
every program's text is identical across runs and against the head.

The base therefore does not reproduce its own `--all` text at 14 workers on these nine programs. Ruling
0008 Ruling 6 asks for byte-identical `--all` output "at one and many workers". `solve --help-all` promises
no answer order under more than one worker. This observation is the input to the plan's decision D12 and to
proposed ruling 0015. The harness does not sort answers to hide the difference.

### Receipts at many workers

G receipts are equal at one and 14 workers on all 94 programs, so O2 holds at the base. S receipts vary
between identical 14-worker runs on 17 to 19 programs. Examples are `founded_work`, `reading_work` and
`candidate_restrictions`. S also differs between one and 14 workers on 81 programs. M varies on two
programs. These are inputs to the plan's decision D13.

## Self-test

To check the harness itself, a wrapper ran the base executable and planted one defect, on the first 12
programs with two repeats. Each defect failed its verdict:

| Planted defect | Failed verdicts |
| --- | --- |
| none (control) | none: identical |
| an atom added to the first printed answer | text at one and 14 workers |
| the last answer removed from the JSON family | semantic at one and 14 workers; bounded (head) |
| a grounding work receipt raised by one | G at one and 14 workers |
| search work raised by one at one worker | S at one worker |
| a new statistics object | 12 programs with unclassified fields |

The planted text defect also showed S at 14 workers as `differs`. Its cause was not the text defect. The
base's S receipts vary at 14 workers on that program, but none of the two repeats caught the variation.

## Limits

- `unstable` masks a head difference at many workers on that program. The one-worker comparison still
  covers it.
- The harness detects base variation only through the repeats it takes. A program that varies more rarely
  shows as `differs`, so more repeats lower that chance.
- The corpus fills no `execution`, `hybrid_execution` or `terminal_execution` statistics, so this run does
  not classify or compare those receipts.
- Only the CPU backend and automatic grounding, eager on every program here, are run. GPU and lazy routes are
  not compared.
- The Linux run has not been made.

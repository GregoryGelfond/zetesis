# Byte-identity baseline at `0e2888fc6`

<!-- A dated record: its commands keep the spellings of the binaries it records. -->

This record runs the byte-identity harness, `scripts/byte-identity.sh`, on the CPU corpus at the base commit
`0e2888fc6`. It runs the base against itself, which is the harness's acceptance run, and the base against
the 0.10.0 integration head `678f57353`. It is the baseline that later 0.10.0 changes are compared with
(rulings [0008](https://github.com/GregoryGelfond/zetesis/blob/main/docs/rulings/0008-preserve-0.9.0.md) Ruling 6 and
[0000](https://github.com/GregoryGelfond/zetesis/blob/main/docs/rulings/0000-standing-rulings.md) O2).

The record qualifies the harness revision named under Identities. An earlier run of 2026-12-10, with an
earlier harness revision, is superseded by this one: that revision required a bounded run of an
optimization program to deliver every tied optimum, and it did not check repeats, verdict cells or
included sources.

## What the harness compares

For each of the 94 runnable programs in `validation/corpus/manifest.json`, the harness runs `solve --all` at
one worker and at many workers, on a base and on a head executable. Before any run, it follows each
program's `#include` directives and checks every file read against the manifest's SHA-256 digests. It
gives three verdicts.

- **Text.** Standard output and the exit status, byte for byte, after one normalization: lines that start
  with `Backend: ` (backend and worker count) or `Time: ` (wall times) are removed. No other line is changed.
  At many workers a difference only in the order of answer blocks is `order`, which passes. Answer numbers
  must still run 1, 2, 3 without a gap.
- **Semantic.** From `--json`: the answer family as a sorted list, with duplicates kept so multiplicities
  count; each answer's full model, shown atoms and terms, and costs; the outcome's status, completion,
  coverage, published count, projection, interruption, stop and error; and, when optimizing, optimality,
  the number of tied optima and the optimal costs (`scripts/byte-identity/semantic.jq`). Under `#project`,
  an answer is compared by its representative restricted to the projection domain, read from the program's
  `#project NAME/ARITY.` directives. Another `#project` form is `unsupported`, which fails. The corpus has
  no projected program.
- **Bounded.** A run with `--answers 2`, at each worker count, must return min(2, family size) distinct
  members of the full family, with the full run's status. A proved optimum does not deliver every tie, so
  under optimization the bounded run must instead report the full run's optimality, optimal costs and tie
  count.
- **Receipts.** From `--stats --json`: every populated statistics field, by family
  (`scripts/byte-identity/receipt-families.tsv`). A run asked for statistics must report them.

Every statistics field has a class in that table. A populated field without one fails the run.

| Class | Content | Requirement |
| --- | --- | --- |
| G | grounding and Join charged work and byte receipts | equal to the base at each worker count; equal at one and many workers |
| S | search, membership and model-construction work and counts | equal to the base at the same worker count |
| M | storage receipts and peak bytes | equal to the base at one worker; recorded at many |
| schedule | region workers and query division | reported; not compared |
| timing | clock readings, the executable path, timer scaffolding | excluded |

The M requirement follows draft ruling 0015 Ruling 5. The S requirement at many workers is the harness's
current setting; draft 0015 leaves it open for the owner.

The base receipts of both runs populate 701 distinct field paths: 466 G, 124 S, 14 M, 9 schedule and 88
timing. `source_evaluation` counts as G, as in the 0.9.0 record. `execution`, `hybrid_execution` and
`terminal_execution` are null on every CPU-corpus run. They have no row, so they fail as unclassified when a
route first fills them. `grounding_attribution.operators` holds operator durations in nanoseconds, although
its key has no unit, so it is timing.

The harness also repeats the base at many workers, for text and receipts. Every repeat must complete. A
many-worker receipt comparison that differs only in fields that also varied between the base's repeats is
reported as `unstable`, not as a failure. It is counted in the summary.

Each required column names the verdicts that pass. Any other value, an empty cell, a missing row or a tool
failure makes the run `incomplete` (status 2).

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
| Harness SHA-256 | `fb7ceb2f3e4b923ed7a1c86ecc8ee84a3b9b6b377960ec746b48b044d1215992` (the script, both jq programs and the table, concatenated) |
| Runs | 2026-12-11 14:46 and 14:48 UTC; workers 1 and 14; 5 repeats; 300 s limit per solve |

Between the two commits, no solver source changed: the differences are in tests, `zetesis-clingo-support`
and `zetesis-validation`.

## Results

Base against base passes every required verdict (`identical`). Base against head fails one: S at 14
workers on one program (`differs`). Counts are programs out of 94.

| Verdict | Base against base | Base against head |
| --- | --- | --- |
| Runs complete (base, head, repeats) | 94 | 94 |
| Text at one worker | 94 same | 94 same |
| Text at 14 workers | 84 same, 10 order | 85 same, 9 order |
| Semantic at one and at 14 workers | 94 same | 94 same |
| Semantic, one against 14 workers | 94 same | 94 same |
| Bounded run, each side and worker count | 94 valid | 94 valid |
| G at one and at 14 workers | 94 same | 94 same |
| G, one against 14 workers; base repeats | 94 same | 94 same |
| S at one worker | 94 same | 94 same |
| S at 14 workers | 79 same, 15 unstable | 78 same, 15 unstable, **1 differs** |
| M at one worker | 94 same | 94 same |
| Unclassified fields | none | none |

Recorded, not required:

| Observation | Base against base | Base against head |
| --- | --- | --- |
| Base text varies between repeats at 14 workers | 10 | 10 |
| Text differs between one and 14 workers (base) | 9 | 9 |
| Base S varies between repeats at 14 workers | 18 | 16 |
| S differs between one and 14 workers | 81 | 81 |
| M at 14 workers | 94 same | 94 same |
| Base M varies between repeats at 14 workers | 1 | 1 |

### Answer order at many workers

Ten programs varied in answer order at 14 workers in one run or the other: the six `standalone/n-queens`
variants, `scenarios/task-allocation/variant-04` programs `01-basic`, `03-agent-serialization` and
`05-larger-mix`, and `scenarios/shortest-path/variant-03/07-layered-dag-tight-cap`. On each, the semantic
family is identical; only the order of the printed answers changes. At one worker, every program's text is
identical across runs and against the head.

The base therefore does not reproduce its own `--all` text at 14 workers. Ruling 0008 Ruling 6 asks for
byte-identical `--all` output "at one and many workers". `solve --help-all` promises no answer order under
more than one worker. This observation is the input to the plan's decision D12 and to proposed ruling 0015.
The harness does not sort answers to hide the difference.

### Receipts at many workers

G receipts are equal at one and 14 workers on all 94 programs, so O2 holds at the base. S receipts vary
between identical 14-worker runs on 16 to 18 programs. Examples are `founded_work`, `reading_work` and
`candidate_restrictions`. S also differs between one and 14 workers on 81 programs.

The one S failure, on `scenarios/shortest-path/variant-03/07-layered-dag-tight-cap.lp`, is a
`reading_work` and `search.work` difference of 2 units in about 340,000. No solver source changed between the
two commits, and the five base repeats did not happen to show that field varying. The failure therefore shows
that an S comparison at many workers cannot separate a change from scheduling variation with this many
repeats. An earlier run with the same executables differed in this way on two programs: this one and
`scenarios/traveling-salesman/variant-01/05-ring.lp`. M varied on
one program between base repeats; on `scenarios/traveling-salesman/variant-01/03-asymmetric.lp`, an earlier
run recorded 2 and then 3 learned theory rows at 14 workers from one executable. These are inputs to the
plan's decision D13 and to draft 0015 Ruling 5.

## Self-test

`scripts/byte-identity/self-test.sh ZETESIS OUT` runs the harness on its fixtures
(`scripts/byte-identity/fixtures/`, six programs: projected, projected with nothing shown, unprojected,
unsatisfiable, optimization with four tied optima, and one with an `#include`). Each row plants one
defect through `scripts/byte-identity/mutant.sh` and states the exit status and the required verdicts that
must fail, and no others. All 27 rows held on the head executable.

| Row | Planted defect | Expected result |
| --- | --- | --- |
| none | nothing | identical |
| text | an atom added to the first printed answer | text at one and 14 workers |
| semantic | the last answer removed from the JSON family | semantic at one and 14 workers; bounded (head) |
| grounding | a grounding work receipt raised by one | G at one and 14 workers |
| search | search work raised by one at one worker | S at one worker |
| stableN | a stable search count raised at 14 workers | S at 14 workers |
| falseleaf | a `false` statistics field removed | S at one worker |
| boundedlie | a bounded run claims an exhausted search | bounded (head) |
| bounded1 | a bounded run at one worker loses an answer | bounded (head, one worker) |
| order | two answers swapped at 14 workers | passes as `order` |
| orderplus | as order, and an atom added | text at 14 workers |
| numbering | answer 2 renumbered 1 without moving | text at 14 workers |
| failed | every run fails | completeness, repeats, bounded, S at 14 workers |
| grepeat | grounding raised on repeats after the first | G across base repeats |
| repeatfail | repeats after the first stop during search | repeats; S at 14 workers (`incomplete`) |
| memoryN | a storage receipt raised at 14 workers | passes: M at many workers is recorded |
| projmerge | projected representatives lose their full models | semantic; bounded (head) |
| nostats | a `--stats` run without statistics | setup failure, status 2 |
| unsupported | a conditional `#project` | semantic and bounded, `unsupported` |
| missinginclude | the manifest omits an included file | setup failure, status 2 |
| duplicate | one case listed twice | setup failure, status 2 |
| field | a new statistics object | every case unclassified |
| digest | a source differs from its digest | setup failure, status 2 |
| empty | no cases | setup failure, status 2 |
| norepeats | `--repeats 0` | setup failure, status 2 |
| blank | a verdict table with an empty required cell | `incomplete`, status 2 |
| tooling | a receipt program that cannot load | setup failure, status 2 |

## Limits

- `unstable` masks a head difference at many workers on that program. The one-worker comparison still
  covers it.
- The harness detects base variation only through the repeats it takes. A field that varies more rarely
  shows as `differs`; this record has one such case.
- The corpus fills no `execution`, `hybrid_execution` or `terminal_execution` statistics, so this run does
  not classify or compare those receipts.
- Projection is exercised only by the fixtures; the corpus has no projected program.
- Only the CPU backend and automatic grounding, eager on every program here, are run. GPU and lazy routes are
  not compared.
- The Linux run has not been made.

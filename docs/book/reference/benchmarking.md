# Benchmarking with zetesis-bench

`zetesis-bench` runs the zetesis benchmark suite and shows the results as
tables or as JSON. It compares zetesis with the installed clingo when there is
one, supports zetesis-only runs for catalog workloads, and compares saved runs.
The full corpus includes a source bundle that requires fresh clingo qualification.
It runs the solvers as separate programs, as a user would, and counts a time only after
zetesis's answers are qualified: against clingo's when clingo takes part, and
against each workload's recorded answers when it does not.
[INSTALL.md](https://github.com/GregoryGelfond/zetesis/blob/main/INSTALL.md)
installs it beside `zetesis`.

```sh
zetesis-bench run
zetesis-bench compare before=cpu-before.json after=cpu-after.json
zetesis-bench --help
```

| Command | Purpose |
| --- | --- |
| `run` | Measure the benchmark suite: answer families, timings and memory, beside clingo when there is one and alone when there is not. |
| `compare` | Compare saved reports as tables, JSON or Markdown. |

## Run the suite

From a repository checkout, `zetesis-bench run` measures the installed
`zetesis` on the whole corpus, keeps the evidence in a new file whose name it
prints, and prints the tables. Benchmarks prescribe their instrumentation,
including statistics; there is no `--stats` toggle. Human tables use the shared
terminal styling and remain plain when redirected; `--json` prints the compact
summary instead, and `--color` sets the styling. `run` requires Linux or macOS
for bounded process capture and fresh-child RSS receipts. It refuses an
unsupported platform explicitly; `compare` launches no child and has no such
requirement.

```sh
zetesis-bench run
zetesis-bench run --suite baseline --backend metal --grounder eager \
  --report metal-run.json
zetesis-bench run --threads 2 --json --report two-thread-run.json > two-thread-summary.json
```

### What is measured

Omitting `--zetesis` measures the installed `zetesis`: the one beside
`zetesis-bench`, else the first on `PATH`. Every measured executable runs
through its explicit `solve` command; `--native-interface legacy` measures an
older binary through its historical flat arguments instead. The report retains
the actual argument sequences.

### What runs

The positional directory, the corpus, defaults to `examples/correctness`
relative to the current directory. Supply the directory from a repository
checkout when running elsewhere; the tool does not fetch or bundle these
inputs.

| `--suite` | Workloads |
| --- | --- |
| `corpus` (the default) | All 117 maintained cases: the 94-case correctness catalog, integrated Family Crossing, 13 of the 14 [reconstructed Vaelii-shaped workloads](https://github.com/GregoryGelfond/zetesis/blob/main/examples/vaelii-reconstructed/README.md) and 9 [exact Vaelii test programs](https://github.com/GregoryGelfond/zetesis/blob/main/examples/vaelii-exact/README.md) |
| `baseline` | SEND, queens variant 02 and task allocation |
| `queens` | The six unchanged eight-queens encodings |
| `series` | The maintained 22 generated, constant-amended and original workloads |
| `scalability` | Twenty authored and corpus workloads, with indexed formula joins and region search |

`--case PATH` measures one case of the suite, named relative to the corpus
directory; repeat it to measure several, in the order given. Family Crossing
uses `--case family-crossing/integrated.lp`, relative to the enclosing
`examples` directory. For `series`, use
the workload entry path (including `generated/...`); a repeated amended entry
such as `standalone/n-queens/variant-01.lp` selects both its ten- and eleven-queen
cells in their series order. A case outside the suite is refused before anything
launches. The scalability suite measures its
own workloads and accepts no `--case`; it alone accepts `--examples`, its
authored root, which defaults to `examples`, and `--include-einstein`, which
adds the unchanged Einstein riddle as a twenty-first workload. Prime sieve at
n=30/100/300 and subset sum at n=12/20/30 follow the established fourteen
workloads; the 94-case correctness catalog is unchanged. The maintained
Sudoku case has eight givens per row: it tests grounding and language handling,
not difficult Sudoku search. The series suite raises the per-invocation,
capture, evidence and native-decoder ceilings to the sizes of its records.
Both scalability commands apply the population's measurement presets: at least
16 MiB per invocation and decoded report, 4,194,304 native atom occurrences and
8,388,608 native value-node occurrences. Atom-table reuse in compact JSON still
counts every full-model occurrence. Larger caller capacities remain in force;
per-value limits, timeouts, total capture and evidence ceilings stay as requested.
The report records the resulting capacities in `limits` and
`native_normalization_limits`. These measurement presets do not change solver
resource limits or relax complete-family comparison. Library callers explicitly
apply `scalability::limits` and `scalability::native_answers` before constructing
their matrix request; execution itself never raises supplied limits.

### The maintained corpus

The ordinary `corpus` suite composes the pinned 94-case correctness catalog
with `family-crossing/integrated.lp` from the enclosing examples directory.
Family Crossing is one regular case in campaign totals and scorecards. Its
three original source files and include spellings are preserved byte for byte;
[its manifest](https://github.com/GregoryGelfond/zetesis/blob/main/examples/family-crossing/manifest.json) seals the graph
and records complete optimal enumeration: all eight final ties at cost 29.
Fresh clingo qualification must corroborate this expectation in each campaign,
followed by the ordinary full native-model and selected-output comparisons.
A best incumbent, cost alone or an interrupted enumeration cannot qualify it.

The original catalog and its correctness-gate population remain 94 cases.
Historical 94-case performance reports keep that population; do not combine
them with a separately timed Family Crossing run to claim a new 95-case total.
Reports of the 95-case corpus likewise keep that population. A current
whole-corpus comparison runs all 117 cases under one recorded plan.
Vaelii programs that exceed the corpus child timeout or capture limit (the
exact 90-vertex cover and 13-pigeon pigeonhole, and reconstructed `sg1k`)
stay in the separately selected `examples/vaelii-slow/manifest.json`
supplement, run with `--workloads` and the supplement's larger limits.
Existing caller time, solver, capture and decoding limits still apply, so a
refused Family Crossing slot remains a visible non-pass in that population.

Library callers use `performance::command::run` for the composed suite, or
`performance::corpus::workloads` to prepare it without launching processes.
The low-level `matrix::run` still uses the historical catalog directly.
`performance::Limits` defaults to 117 case slots and 8 MiB of retained corpus
source (the source catalog's own default stays 4 MiB); an explicit caller case
ceiling remains binding. The source catalog's independent default stays 94.

### Declared external bundles

`run --workloads PATH` measures the external programs in a source-bundle JSON
manifest through the same matrix. It requires a runnable clingo for fresh
complete-family qualification, including every final optimum tie. It conflicts
with `--suite`, `--case`, `--examples`, `--include-einstein` and
`--without-clingo`; profile, schedule, capture and output controls still apply.
The positional corpus remains the correctness-catalog context. Source files are
copied byte for byte into each workload's private directory, preserving their
relative paths and include spellings.

The version 1 manifest contains `schema_version: 1`, a `root` and a `cases`
array. A relative root resolves against the manifest's parent directory.
Each case supplies its root-relative `entry`, existing display `contract`, and
`files`. Each file records its root-relative `path`, expected `sha256`, and an
`includes` array of `{ "spelling": "...", "target": "..." }` entries in source
occurrence order. Targets name declared root-relative members; include
spellings may use `..` only when the declared graph remains confined. Admission
checks the actual directives, complete reachable closure, byte hashes and
resource ceilings. Cycles, undeclared files and conflicting cwd-first include
lookups are refused. Reports retain the manifest, original-file and copied
source identities; host paths do not determine portable workload identity.
When `--memory-runs` is nonzero, the copied source root reserves `child-rss.json`
for the existing RSS helper. A source file or directory at that path, including
an alias on the destination filesystem, is refused before any process launches.

Library callers use `performance::bundles::load` and pass its sealed workloads
to `matrix::run_workloads_with_cancellation`. The declared contracts remain
expectations; the reference run supplies fresh qualification.

The version 2 manifest selects typed constructions without exporting rewritten
source files. Its `sources` list names authored inputs by `id`, `root`, `entry`,
`sha256` and their original `contract`. Each ordered case has one `kind`:
`authored` names a `source` and `amendments`; `corpus` names an `entry` and
`amendments`; `generated` names an existing lowercase family and its `size`.
An amendment contains `source_path`, `name`, `expected` and `replacement`.
The optional `catalog` supplies the pinned correctness catalog for corpus
amendments. It and authored roots resolve relative to the manifest. Before
materialization, a corpus workload must also match the campaign's catalog
identity, original contract and complete source closure.

These selections use the same `Workload::authored`, `Workload::amended` and
`Workload::generated` constructors as maintained suites. A changed constant
retains the original contract as provenance but has no active answer contract;
fresh clingo enumeration supplies its comparison. Generated inputs retain their
family's existing contract. The new selection manifest seal is recorded and
checked with other independent inputs, without changing workload identity.
Source, amendment and unknown-field failures are admission errors, not solver
outcomes. No private runner or report decoder is needed.

Typed cases retain the default per-case ceilings (1 MiB for one source, 4 MiB
for its admitted/derived closure, 64 KiB for metadata and 128 amendments),
intersected with tighter caller limits. The selection separately shares the
existing manifest/metadata and combined-source ceilings. The CLI supplies
1 MiB and 4 MiB for those two selection totals. Schema 1 bundle behavior and
all solver, timing, cancellation, output and comparison controls stay unchanged.

Large complete families may require larger measurement capacities. The advanced
`--native-atoms` and `--native-value-nodes` controls bound native report
normalization across all model occurrences, including atoms reused through the
compact report table. Their defaults follow the decoder: 262,144 atoms and
1,048,576 value nodes. Existing suite minimum capacities still apply and keep
larger caller values. The effective bounds are recorded in
`native_normalization_limits`; they do not change solver resource budgets.
`--answer-bytes` bounds reference-answer decoding and native displayed-symbol
spelling, with the existing answer decoder's default of 8 MiB. Its occurrence
ceilings derive from that byte bound, and existing suite minimum capacities
still apply. The effective values appear in `limits.answers` and
`native_normalization_limits.spelling_bytes`. Set `--sample-bytes` and
`--native-report-bytes` separately for capture and native full-report decoding.
A refusal retains the failed comparison; it does not establish an incomplete family as complete.

### Pool GPU residual observations

Use `--residual-evidence COHORT` to qualify an explicitly selected fixture
family and pool measurements from the general GPU route. Give each family its
own name and select its inputs with `--workloads` or `--case`. For example,
from the repository root on a Metal host with clingo available:

```sh
zetesis-bench run --residual-evidence two-qbf \
  --workloads examples/scalability/two-qbf/manifest.json \
  --backend metal --grounder eager --oracle countermodel \
  --report two-qbf-residuals.json
```

This is a separate qualification campaign. It checks the answers and requests
an additional bounded artifact from each native child. It collects no timing
or memory comparison rounds. Each profile gets its own pool. Every requested
member must qualify and provide valid evidence for that pool to be published.
A solver that lacks the artifact protocol can still return matching answers.
Its evidence remains unavailable.

The report records the relative path, exact byte length and SHA-256 of each
retained artifact. Keep the adjacent evidence directory with the report. Each
artifact contains the two retained populations and is at most 5,177,472 bytes.
Ordinary stdout and stderr have first claim on the capture allowance. Missing,
truncated or inconsistent observations cannot qualify the measurement.

Pooling weights each run by its original population size. The batch count
includes zero-residual commits. Query depth and work use eligible residual
worlds. The reported coverage and retained counts tell you which ranks are
exact, estimated or unavailable. Averaging individual run medians does not
give the pooled median.

### Profiles

A run measures one native profile, set by `--backend`, `--grounder` and
`--threads`, or compares several. Each compared axis replaces its single
setting, and the axes combine into their product, backends slowest and thread
counts fastest, at most eight profiles:

| Axis | Profiles | Replaces |
| --- | --- | --- |
| `--compare-backends cpu,gpu` | One per listed backend | `--backend` |
| `--compare-grounders` | Eager and lazy grounding | `--grounder` |
| `--compare-threads 1,2,4` | One per listed thread count, each at most 256 | `--threads` |

Every other setting is the same in each profile. Clingo times beside a single
profile in every phase; when profiles are compared it supplies one
qualification census per case, and only the native profiles have warmup,
timing and memory rounds.

| Setting | Default |
| --- | --- |
| `--backend cpu\|gpu\|metal\|vulkan` | `cpu`. A GPU backend is required: its absence is retained as a non-pass. |
| `--grounder auto\|eager\|lazy` | `auto` |
| `--threads auto\|N`, also `--workers` | The host's available parallelism; one if unknown |

Each benchmark profile admits at most 256 threads. On a host reporting more,
choose an explicit count within that bound.

The thread count applies to eager support grounding as well as search:
grounding runs on at most `--threads` threads, the coordinating thread plus a
pool of one fewer. Before this was fixed, eager
grounding always used a private pool of fourteen workers whatever the setting,
so earlier one-thread grounding times were measured with fourteen grounding
workers. Reproduce the published fourteen-worker comparisons with an explicit
`--threads 14` rather than `auto`, which follows the host. Grounding work
receipts do not depend on the thread count; only wall time does.

`--threads N` is a hard cap on the whole process: at most N solver threads
run at once, the main thread included. Search runs N-1 region walkers beside
the coordinating main thread (the scalar walk below three threads), so a
fourteen-thread run now walks with thirteen; earlier fourteen-worker search
runs used fourteen walkers plus the main thread. The deadline starts no
thread, and nothing uses Rayon's global pool: a zetesis-maintenance test
audits the library source for threads started outside
`zetesis_algebra::threads`. With `ZETESIS_THREAD_AUDIT=1` the command reports
the peak on standard error. A GPU backend may add its
device-discovery thread and the driver's threads.

The advanced controls, listed by `zetesis-bench run --help` and omitted from
`-h`, apply to every profile:

| Advanced control | Default |
| --- | --- |
| `--oracle auto\|closure\|countermodel` | `auto` |
| `--formula-joins indexed\|table` | The suite's: indexed joins for `scalability`, the solver's own otherwise |
| `--learning-conflict-core off\|full\|used\|minimized` | Omitted; preserves the native executable's default |
| `--learning-conflict-event-bytes BYTES` | Omitted; required explicitly with `used`, rejected with other modes |
| `--memory SIZE` | The solver's ordinary host-dependent memory allowance |
| `--time-limit SECONDS` | None; a cooperative native deadline |
| `--clingo-threads`, also `--clingo-workers` | One; clingo retains its stock search heuristics |

The core controls select the native executable's typed policy for every
profile. For a Used comparison, append
`--learning-conflict-core used --learning-conflict-event-bytes BYTES`, replacing
`BYTES` with the explicitly selected integer allowance. The native
`zetesis solve` interface accepts the same flags as hidden measurement controls. No
active Used cap is inferred from memory or from the absence of a flag. A zero
cap deliberately disables capture. The selected execution record retains
`conflict_core: {"mode":"used","event_bytes":BYTES}`; an omitted policy emits
neither native flag and preserves compatibility with historical binaries.

Compare fixed source and binary identities with identical workload, worker,
capture and solver limits. Use complete answer families and all optimum ties;
first-answer timings do not qualify this policy. Used's event cap is an
accounted temporary-storage boundary, not process RSS. Capture and pruning both
change total work, so the net work/time difference is not an isolated explanation
cost. Existing `certified` counts and exact-core tests establish active capture;
`shrunk` is still a minimization counter and is not a Used compactness metric.
See the [scope and failure contract](../architecture/execution.md#conflict-cores-from-original-closure).

New reports identify the ordinary resource policy. Historical reports retain
their explicit work and batch settings; profiles with different policies must
not be pooled as repeated measurements of one configuration.

The maintained telemetry decoder reads every backend and grounder; its Vulkan
decoding awaits qualification on a Vulkan host. It reports unsupported
combinations and actual execution failures rather than silently replacing the
requested route.

```sh
zetesis-bench run --suite queens --threads 1 --compare-grounders \
  --repetitions 4 --memory-runs 2 --report grounding-comparison.json
zetesis-bench run --suite scalability --grounder eager --compare-threads 1,2,4,8,14 \
  --repetitions 4 --memory-runs 2 --timeout-seconds 30 --campaign-seconds 1800 \
  --report thread-comparison.json
zetesis-bench run --suite baseline --compare-backends cpu,metal --report backends.json
```

All native populations must agree on complete full-model identities as well as
the qualified selected outputs and costs. Lazy formula execution records the
eager retained core and streamed constraint checks separately. Deferring
constraints can increase core enumeration work, so a refusal or a slower lazy
result is a meaningful result of the comparison. Four timed rounds balance the
rotating eager/lazy order; memory rounds remain separate.

For hybrid formula execution, the grounding interval covers initial support and
core admission. Streamed constraint checks occur during solving and are included
in `original_validation`. The initial grounding time alone therefore does not
measure all source evaluation work. Compare complete solve time, storage and
the separate constraint-work counters as well.

For direct CPU source evaluation, telemetry requires the typed
`source_evaluation` admission receipt, matching operation metadata and eager
admission measurements. Current `execution`, `hybrid_execution`,
`terminal_execution` and `search` fields must be explicitly null. Earlier
optional top-level `lazy_execution`, `shared_execution`, `closure_execution`,
`query_execution` and `candidate_restrictions` fields may be absent or null;
a non-null receipt still conflicts with direct source evaluation. Absence does
not create an execution or work measurement for any of those routes.

### clingo

`--clingo PATH` names the clingo to compare with, and it must be a runnable
file: anything else is an error, never a silent fallback. Without it, the first
`clingo` on `PATH` takes part. When there is none, the run measures zetesis
alone and says so on standard error; `--without-clingo` measures zetesis alone
on purpose, and cannot be combined with `--clingo`.

Without clingo, each native answer family is qualified against the workload's
recorded answers, and every later native sample against the first qualified
family. A workload with no recorded answers, such as an amended series cell,
whose family only clingo establishes, is recorded as needing clingo: it is not
launched, and it is a non-pass shown with that reason. The 94 catalog cases have recorded contracts. Family Crossing retains the
external-bundle requirement for fresh clingo qualification, so the complete
default corpus refuses a clingo-free request before launching any process.
Choose a catalog-only suite or select catalog entries to measure without clingo;
Family Crossing is never silently omitted from the regular corpus. The evidence records the policy the run used: `all_phases`,
`qualification_only` or `clingo_free`. The table and the JSON summary say what
qualified each cell: clingo, the recorded contract, or nothing, because the
cell needs clingo.

The clingo report reader rejects lower-bound progress entries
(`Lower` without model `Value`) that can appear during parallel optimization.
Such a capture is retained as an invalid report, even when clingo completed
normally. It cannot qualify answers or supply an accepted timing comparison;
it does not establish a clingo solving failure. The examples use the default
`--clingo-threads 1`; a complete parallel comparison remains unqualified when
any required report is rejected.

### Evidence

`--report NEW.json` names the evidence file; by default it is
`zetesis-bench-<suite>-<UTC time>.json` in the current directory, for example
`zetesis-bench-corpus-20260928T193012Z.json`. The name is printed on standard
error before anything launches, and an existing file is never replaced. The
evidence holds the whole bounded campaign: the tool that produced it and its
version, executable and source identities, the plan and its reference policy,
raw captures, and failed and unlaunched positions.

A qualification round precedes warmups and timings. Native children use
`solve --all --json --stats`; clingo retains its exhaustive optimum-tie output.
Wall time includes process launch, grounding, solving and captured machine
output. RSS is a separate child-resource observation, not device memory or an
allocator counter. Primitive work counts are not elapsed time or machine
instructions.

Native GPU reports also retain optional compute-pass timestamps in
`gpu_compute_timing`. Each successfully decoded device batch is counted once,
measured from its own compute pass, unavailable, or unresolved when its run
stopped, or its settlement met a busy or unhealthy context, before the interval
could be read; host preparation, command-buffer
copies and waiting are excluded, and process and host oracle timings remain
separate. An unavailable timestamp is not a measured zero.
The normal `--stats` request enables timing when supported without changing the
benchmark options. See [GPU timing](../rust/measurements.md#gpu-compute-pass-timing)
for availability, resource accounting and interpretation.

A first non-pass disables later launches for that cell; a campaign stop retains
the remaining planned positions. Neither is replaced by another sample. The
human and JSON summaries compute wall-time distributions only when the cell's
entire timed population passed; failures are not assigned a synthetic timeout
duration. Validated memory rounds have their own median and may be unavailable.
Non-pass summaries include the recorded reason and schedule phase. If a failed
qualification prevented later samples, those slots identify the original
blocker. A refusal, timeout or process failure never counts as an UNSAT result
or a successful timing sample. A baseline that refuses a workload therefore
supplies no timing ratio for that workload; its refusal remains in the report.
A child stopped by the campaign's own deadline
or retained-capture budget, before its per-child timeout or sample limit, is
recorded as `campaign_deadline` or `campaign_capture_budget`, never as its own
`timeout` or `capture_limit`: it says nothing of the workload.

On Linux and macOS, SIGINT and SIGTERM stop a run cooperatively: it launches
nothing further, settles its children under the cleanup bounds and publishes
the incomplete evidence.

### Schedule and bounds

| Setting | Default |
| --- | --- |
| `--warmups` / `--repetitions` | One warmup / three timed rounds per solver and case |
| `--memory-runs` | One separate fresh-child RSS round per solver and case |
| `--timeout-seconds` / `--campaign-seconds` | 10 per child / 180 for campaign scheduling |
| `--sample-bytes` | 16 MiB of standard output and error per invocation |
| `--native-report-bytes` | 16 MiB of native JSON read by the decoder, separate from capture |
| `--capture-bytes` | 512 MiB of captures retained across the run |
| `--report-bytes` | 1 GiB of serialized evidence |

### A smaller fixed population

The maintained
[grounding comparison example](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-validation/examples/grounding_comparison.rs)
uses the same typed matrix API. Its default `--study storage` preserves nine
workloads: queens variants 01 and 03 at n=4/5,
variant 02 at n=4 as a control for lost early constraint pruning, and variant 06
at n=4 whose scoped constraints remain eager. Generated monotone choices at
n=6 and redundant transitivity at n=8/12 provide additional pruning and storage
controls. Workload constructors retain source identities and leave the corpus
unchanged. Neither those labels nor successful qualification predicts a speedup.

```sh
cargo run --release -p zetesis-validation --example grounding_comparison -- \
  --zetesis /absolute/path/to/zetesis --clingo /absolute/path/to/clingo \
  --helper /absolute/path/to/zetesis-bench --workers 1 \
  --report grounding-small.json > grounding-small-summary.json
```

The native path must name the current zetesis executable, and the helper path
the `zetesis-bench` executable, which answers the memory rounds' helper
protocol. The
example uses one warmup, four timed rounds and two separate RSS rounds per
native profile, a ten-second child timeout and a 180-second campaign deadline.
All 153 planned positions are retained, including nine qualification-only
clingo invocations. A non-pass exits unsuccessfully after publishing the evidence.

The fixed `refutation` study compares earlier constraint pruning with repeated
scan costs. Its twenty workloads are queens 01/03 at n=4/5/6, queens 02/04/05/06
at n=4/5, monotone choices at n=6/8/10 and redundant transitivity at n=8/12/16.
It retains the same profiles and rounds, with a 300-second campaign deadline
and 340 planned positions, including twenty qualification-only clingo invocations.

```sh
cargo run --release -p zetesis-validation --example grounding_comparison -- \
  --study refutation --zetesis /absolute/path/to/zetesis \
  --clingo /absolute/path/to/clingo --helper /absolute/path/to/zetesis-bench \
  --workers 4 --report grounding-refutation.json > grounding-refutation-summary.json
```

The larger cases can reach the fixed resource ceilings or timeout, particularly
when hybrid execution checks every core answer before rejecting it. Those
refusals remain non-passes; an incomplete family does not supply a speed ratio.
Both studies compare complete native families within each workload. Clingo
supplies the selected-output census only, with no reference timings or RSS runs.

## Compare saved runs

```sh
zetesis-bench compare before=cpu-before.json after=cpu-after.json
zetesis-bench compare before=cpu-before.json after=cpu-after.json \
  --json --output comparison.json
zetesis-bench compare main=series-main.json change=series-change.json --markdown
```

`compare` launches no solver. Its reports are operands, `LABEL=PATH`, one or
more, in the order compared. It checks matching ordered workloads, sealed
corpus identities and requested profiles before deriving the comparison.
Search method is the explicitly supported profile difference; other profile
settings, such as thread counts, must match. `--input-bytes` bounds the bytes
read from each report; it defaults to 4 GiB of source bytes and is not a
decoded-memory guarantee. `--output NEW.json` keeps the derived comparison
without replacing a file.

The tables show each report's median time and memory per workload and profile,
the recorded failure reasons, and each report's identity. For each report run
with clingo, a table per profile stands it against clingo: the cells where both
passed, fastest ratio first, each split into grounding, candidate proposal and
membership beside clingo's own grounding and solving times, headed by the
number of cells zetesis decided faster; a second table gives their peak memory
when it was measured. clingo's columns read "not run" for a report run without
it, apart from a missing or failed value's dash. `--json` prints the structured
comparison, which records what qualified each cell in each report. `--markdown`
prints the same comparison as Markdown tables: medians, ratios between the
reports, counters and the standing against clingo per cell.

## Machine output and exit status

| Command and view | Standard output |
| --- | --- |
| `run --json` | One compact summary: `zetesis_benchmark_summary`, schema 1; the full evidence is in the report file |
| `compare --json` | One structured derived comparison |
| `compare --markdown` | The comparison's Markdown tables |

Argument errors leave standard output empty and write a diagnostic to standard
error, including when `--json` was requested. Once a command has started, a
failure before any output write attempt emits one `zetesis-benchmark-failure`
document, schema 1. Once publication has been attempted, no second document is
appended: a writer can modify its sink before reporting failure, so JSON output
may be truncated. Check the process status; diagnostics remain on standard
error, and JSON never contains terminal styling.

Exit `0` means every requested measurement passed, `1` means the published
report contains non-passes, and `2` means setup, operation or publication
failed. `compare` exits `0` when the comparison view was produced, even if its
input reports contain failed measurements. Published performance claims remain
bound to the protocols and identities in the [performance records](performance.md).

## Measuring formula admission

The library's Criterion benchmark isolates validation of an already constructed
formula graph:

```sh
cargo bench --locked -p zetesis-ferraris --bench admission
```

It checks small and large graphs, repeated roots and malformed references before
measuring them. Input construction and copying are outside the timer. The timed
operation includes successful shared-owner allocation and cleanup of rejected
inputs; destruction of a returned theory is outside it. Per-iteration batching
bounds retained storage, and the input copies make this a warm-input measurement.
These results describe admission cost, not grounding or answer-set search.
The portable gate checks every fixture without collecting timings.

# Benchmarks and comparisons

Use a **solver benchmark** to compare the time and memory needed to answer a
program. The [README overview](https://github.com/GregoryGelfond/zetesis/blob/main/README.md#performance-at-a-glance)
links source-specific CPU corpus comparisons. The studies below retain
their own source revisions, workloads and measurement conditions.

## Current 0.9.0 accounting candidate

The [release accounting CPU comparison](cpu-0.9.0-release.md) retains all
419 positions / 414 identities at one and fourteen Zetesis workers. Its
414-identity scores are **263 wins / 11 within 5% / 114 losses / 26 unavailable**
at one worker and **265 / 12 / 111 / 26** at fourteen. It gives every panel,
case data, concrete seconds and separate RSS, plus three-round accounting
regressions and explicit-Minimized controls. The full corpus has one timing
and one RSS sample per case, not repeated-run medians. Full is default, root
experiments are excluded, and Linux qualification is deferred. CPU timing
does not establish GPU performance.

## CPU release build profile

Two builds of Zetesis at `949bc942d67d860ce965d44edd0a519aeee60c0d` used
Rust 1.97.1 on an Apple M4 Pro running macOS 26.6.2. Both used
`cargo build --release --locked --offline --all-features -p zetesis-cli --bin zetesis`.
The first used the Cargo settings at that revision. The second set
`CARGO_PROFILE_RELEASE_LTO=fat` and `CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1`
in a separate target directory. The arm64 executable shrank from
23,398,832 to 17,539,264 bytes (25.0%).

| Program | Answers | Change in instructions, 1 worker | Original, 14 workers | Fat LTO, 14 workers |
| --- | ---: | ---: | ---: | ---: |
| Family Crossing, integrated | 8 optimal, cost 29 | −7.19% | 6.40 s | 5.83 s |
| Queens, size 12 | 14,200 | −0.43% | 0.13 s | 0.12 s |
| Scalability Mastermind, 6 pegs and 8 colors | 45,832 | −2.08% | 0.24 s | 0.23 s |
| Quantified parity, size 16 | 1 | −7.31% | 0.21 s | 0.19 s |

Times and instruction changes use medians of three fresh processes per build on AC power.
The two executables alternated order across repetitions. macOS `/usr/bin/time -l` recorded
retired instructions and elapsed process time (0.01 s resolution). The timed
command was `zetesis solve --backend cpu --threads W --grounder G --oracle O --color never --count FILE --time-limit 120s`.
A separate single-worker run with `--all --json --stats` in place of `--count`
checked every model and its cost against the reference family.

On the regular 95-program corpus, both builds exhausted every input under
automatic checking and forced reduct checking. Each of the 190 one-worker pairs
matched the reference answer family, including costs and multiplicities.
Each build produced one JSON observation per input and route. The fat-LTO
build retired fewer instructions in every pair, with median reductions of
6.53% for automatic checking and 6.48% for forced reduct checking.

To reproduce the inputs, run `corpus/instances/family-crossing/variant-01/01-integrated.lp` in place.
Under `examples/scalability/`, make temporary copies of `n-queens.lp` with
`n = 12` and `mastermind.lp` with `colors = 8`. This timing uses the scalability
encoding. The wide Mastermind benchmark uses `corpus/instances/mastermind/variant-03/01-pegs-6-colours-8.lp`.
The first three cases used automatic grounding and checking. For quantified parity,
copy the ASP generator `corpus/standalone/two-qbf/variant-02.lp`,
set `n = 16`, retain `exists = 2`, `stable = 1`, and `seed = 1`, then select
`--grounder eager --oracle countermodel`.

SHA-256 digests of the measured executables

```text
original   01a6902f369a3992342ead7d315e5a2ba1df8b14edb09bb47742fc527fd3837d
fat LTO    d54b261b40dc78bf30130379ac589e811bd59d5e048503d77ae722eb0ea5cf25
```

## Recorded comparisons

The [0.9.0 development CPU comparison](cpu-0.9.0.md) distinguishes the
full-corpus source from later focused confirmations. It retains every selected
position, incomplete reference and resource refusal, and separates the Full
default from optional Used measurements. The recorded source revisions and
populations must be compared before inferring a release-to-release change.

The [0.8.0 CPU comparison](cpu-0.8.0.md) accounts for all 315 distinct inputs
at 14 zetesis workers and one clingo worker. The 299 complete paired timings
give 214 zetesis wins, nine close and 76 clingo wins under the existing 3% band.
The other 16 inputs retain unavailable clingo references. These are one-round
process observations, with complete enumeration and optimal ties required;
the band describes the observations rather than statistical equivalence.
The full table includes planning, Poker, USA, wide Mastermind, quantified and
arithmetic inputs. Its inventory and reference deadlines differ from 0.7.0,
so changes in the headline counts are not a matched release comparison.

The [0.7.0 CPU comparison](cpu-0.7.0.md) records outcomes for all 299 distinct inputs at 14 zetesis workers and one clingo worker. Among 286 comparable cases the 3% band gave 200 zetesis wins, 11 close and 75 clingo wins. The per-case record includes the quantified inputs, Family Crossing, USA, both large Mastermind encodings, Poker and arithmetic.

The [final 0.6.0 CPU check](cpu-corpus-final-20261014.md) records all 94 cases at
one and fourteen threads. At fourteen, summed process time is 520.523 ms against
clingo’s 803.673 ms, with 16 wins, 65 close cases and 13 losses under a 3% band.
The final total is about 33% below the earlier recorded 0.5.0 total; the baseline
was not rerun in this final check. The page includes complete tables, individual
observations, memory, identities and reproduction commands.

The [14 October CPU corpus comparison](cpu-corpus-20261014.md) compares released
0.5.0 with a frozen pre-release candidate at one and fourteen workers. Summed
process-time estimates fall 35.48% and 35.78%, respectively, including the
change from the release's combined executable to the candidate's CPU front.
The page retains all 94 cases, direct clingo comparisons with a descriptive 3%
band, internal stages, memory, binary identities and reproduction commands.
This is a cumulative candidate measurement, not a released-version claim.

The [10 October CPU corpus comparison](cpu-corpus-20261010.md) measures all
94 cases before and after the final combined propagation, objective-preparation
and arithmetic-checking changes. Automatic grounding's summed wall medians rise
1.83%, to 755.324 ms against the paired clingo's 830.639 ms. Explicit lazy/hybrid
grounding falls 51.90%, to 2,299.372 ms against 813.247 ms for its paired clingo.
Win counts remain four and three respectively; most individual cases favor
clingo. Full tables preserve both reference campaigns, stages, memory and
reproduction commands. This compares a candidate with its preceding checkpoint,
not the cumulative changes since released 0.4.0.

The [7 October 2026 CPU corpus comparison](cpu-corpus-20261007.md) records all
94 cases for a 0.4.0 release-preparation candidate: 729.179 ms against
804.916 ms for clingo in summed three-run medians, with 4 native wins.
Most cases favor clingo; the page preserves every case and the candidate identity.

The [grounding and formula preparation comparison](foundation-reuse.md) measures
all 94 corpus programs before and after shared preparation, domain and primitive
changes. Summed grounding time falls about 11%; process time falls about 3%,
with the same four wins against clingo. The final reuse changes alone are nearly
neutral overall and include a measured hybrid Sudoku regression. Separate
tables cover 1, 2, 4, 8 and 14 workers, eager/lazy execution, memory and every
incomplete case. These are CPU results; they do not update Metal timings.

The [grounding and prepared-closure comparison](instantiation-lazy.md) measures
all three maintained CPU selections at four and fourteen workers. The arithmetic
chain takes about 15% less process time and independent negation about 7% less;
the ordinary 2,000-step chain regresses about 4%. Corpus sums are nearly unchanged,
and some faster queens cells use more memory. Complete tables retain every
workload and the combined source and output changes being compared.

The [0.1.5 CPU comparison](canonical-storage.md) includes every case in the
94-program corpus, the 22-case execution series and the ten-case scalability
selection, with separate measurements at 1, 2, 4, 8 and 14 workers. These
selections overlap. The measured executable admits Einstein's Riddle within its
default limits and takes about 20.4 ms against clingo's 35.4–36.1 ms. It also
regresses on many other cases: the corpus retains four timing wins over clingo,
while the series falls from nine to four. Full timing, memory, refusal and
reproduction details accompany the results; this is not an overall speedup.

The earlier 94-case CPU and Metal comparison runs both solvers on the same
programs on an Apple M4 Pro. Four CPU threads gave zetesis its lowest total time. Most small
cases favored clingo; queens variant 2 and several task-allocation cases favored
zetesis. Metal did not give an overall advantage on these workloads.

These selected CPU results give a sense of scale:

| Program | zetesis, four threads | clingo, one thread |
| --- | ---: | ---: |
| Eight queens, variant 2 | 58.0–62.7 ms | 122.6–123.2 ms |
| SEND + MORE = MONEY | 11.4–11.6 ms | 10.8–11.4 ms |
| Task allocation, larger instance | 31.2–31.3 ms | 174.8–185.3 ms |

Each range spans the medians from two repeated measurement groups, rounded to
0.1 ms. These are complete command-line runs, including input, grounding,
search, statistics and output. They are not kernel timings. The task-allocation
request enumerates every tied optimum; comparing it with a request for one
answer would measure a different task.

The [full CPU and Metal comparison](worker-scaling.md) supplies every case,
memory results, settings, source revisions and raw measurements. Its measured
sources precede the 0.1.4 command-line update; these numbers do not qualify a
newer executable merely because it belongs to the same project.

A subsequent [four-program CPU comparison](grounding-row-lending.md) measures
lending completed grounding rows. Dense40 rule instantiation took 6.4–10.0%
less time; whole-process improvements were smaller, and the controls were mixed.
It does not update the full-corpus or Metal results above.

The [prepared-join comparison](hybrid-grounding.md#reusing-completed-source-join-plans)
measures a 4–5% improvement on one queens workload, mixed short-run results
elsewhere and a small RSS increase.

The [original-region comparison](hybrid-grounding.md#original-region-checks)
measures eager and hybrid CPU profiles before and after early source-constraint
checks. It reduces core candidates on several queens and monotone-choice cases,
but hybrid still trails eager on representative queens workloads; redundant
constraints and four-thread execution expose costs. The
[historical full-candidate results](hybrid-grounding.md#historical-full-candidate-comparison)
retain the earlier storage/search tradeoff. These small-workload CPU experiments
do not replace the full-corpus or Metal measurements.

The [nine-workload CPU scheduler comparison](scheduler-scaling.md) measures
1, 2, 4, 8 and 14 workers in two opposite-order blocks. Larger queens and
task-allocation cases improve at high worker counts; several smaller cases
regress at four workers. The page retains both outcomes, individual timing/RSS
observations and the shared-host conditions of the measurement.

## Run a benchmark

From a repository checkout, with zetesis installed, and clingo to compare with:

```sh
zetesis-bench run --suite baseline --report baseline.json
```

This small suite runs SEND, queens variant 2 and task allocation. The terminal
shows a table; the report retains settings, results and measurements. The runner
checks answers before comparing timings and records incomplete or failed runs.
It refuses to overwrite an existing report. Without clingo, it times zetesis
alone and checks its answers against the ones each workload records.

Omit `--suite baseline` to run the full corpus. Select CPU threads or a backend
explicitly when comparing configurations. `--threads` caps every solver thread, the
main thread included: grounding uses the main thread plus N-1 pool threads and
search N-1 region walkers beside it. Use `--threads 14` to reproduce the
fourteen-worker tables:

```sh
zetesis-bench run --threads 2 --report two-threads.json
zetesis-bench run --backend metal --grounder eager --report metal.json
zetesis-bench run --json --report run.json > summary.json
```

Benchmarks always collect their required statistics. `solve --stats` is useful
for investigating one run, but a single duration is not a repeatable comparison.
See the [benchmark command options](benchmarking.md#run-the-suite) for limits,
repetition counts and other suites. Use `zetesis-corpus test BATCH` (see the
[validation guide](validation.md)) when you want to check answers without
conducting a benchmark.

The maintained scalability selection is shared by testing and benchmarking:

```sh
zetesis test scalability --threads 1,2,4,8,14 --report scalability-check.json
zetesis-bench run --suite scalability --grounder eager \
  --compare-threads 1,2,4,8,14 --repetitions 4 --memory-runs 2 \
  --timeout-seconds 30 --campaign-seconds 1800 --report scalability-timing.json
```

Both use twenty workloads: authored queens at n=8/9/10, pigeonhole at h=5/6/7,
Mastermind at colors=5/6/8, nested Mastermind at colors=8,
three unchanged corpus cases (queens variant 02,
SEND+MORE=MONEY and task allocation), and the authored Sudoku grid, followed by
prime sieve at n=30/100/300 and subset sum at n=12/20/30. The first fourteen keep
their established order; the separate 94-case corpus is unchanged.
`--include-einstein` adds the unchanged riddle as a twenty-first workload. The test runs complete-family
qualifications only. The benchmark qualifies clingo once per case, then measures
each native thread profile separately. Reports retain all refusals and limits;
the workload's inclusion is not a scaling claim. `--memory` sets a common native
memory allowance and remains part of the profile identity. Historical results
with explicit work ceilings retain those ceilings in their evidence. See the
[command guide](commands.md#check-conformance) for
source roots, process bounds and the required new evidence destination.

## Read the measurements

| Measurement | Meaning |
| --- | --- |
| Wall time | Elapsed time for a fresh solver process, including its input and output. |
| Grounding time | Time spent preparing the ground program. Lazy execution can interleave this work with solving. |
| Solving time | The recorded search and answer-set checking interval. |
| Median | The middle repeated duration; with two samples, their mean. |
| Peak RSS | Peak resident host memory reported for a separate process run. It is not GPU memory. |
| Work counters | Algorithm operations, such as joins or candidate checks. Their units differ and cannot be added indiscriminately. |

Memory runs are separate from timed runs. A GPU solve can still perform source
preparation, candidate generation and some exact checks on the CPU. Device
selection therefore does not mean that the whole request runs on the GPU.

Memory captures retain the helper process ID separately from the measured solver
ID. The runner checks that they differ before accepting a measurement. Older
matrix reports can omit the helper ID; their retained data cannot independently
repeat that identity check.

Before comparing two reports, check the program and constants, answer request,
grounder, thread count, device, limits, statistics and output settings. Keep
timeouts and failures visible. A failed run has no successful solve time to
include in an average.

For before/after comparisons, run both executables on the same quiet machine
and alternate their order. The retained reports identify the actual binaries;
version labels alone are insufficient. The
[comparison command](benchmarking.md#compare-saved-runs) reads saved reports
without rerunning the solver.

## Detailed measurements

Each report below describes a particular experiment. Earlier results retain
their original programs and executables; they are not a cumulative speedup chart.

| Question | Report |
| --- | --- |
| What changes with grounding reuse and prepared CPU closure? | [Grounding and prepared CPU closure](instantiation-lazy.md) |
| What changes when exclusive support-publication directories are reused? | [Support-publication CPU comparison](support-publication.md) |
| What changed with canonical storage and answer construction? | [0.1.5 CPU comparison and worker scaling](canonical-storage.md) |
| What changes when source constraints are checked during solving? | [Eager and hybrid grounding](hybrid-grounding.md) |
| What does lending completed eager join rows change? | [Grounding row lending](grounding-row-lending.md) |
| How do thread count, CPU and Metal compare with clingo? | [Worker scaling](worker-scaling.md) |
| What changed when CPU and GPU used the same semantic plans? | [Shared-plan execution](plan-execution.md) |
| How did candidate generation and reduct execution change? | [Execution series](execution-series.md), [reduct execution](reduct-execution.md) |
| What did grounding reuse change on CPU and Metal? | [Prepared grounding](prepared-metal.md) |
| What did atom catalogs, table joins and release optimization change? | [Grounding and representation measurements](grounding-measurements.md) |

For library callers, the [measurement guide](../rust/measurements.md) explains
how to observe work without using the command line.

The records below keep the command spellings of the binaries they identify.
Those made before benchmarking took its present form spell it as it was then:
`zetesis bench corpus`, `zetesis-bench corpus` and the instrumented matrix of
`zetesis-perf` and `zetesis-bench perf` are now `zetesis-bench run`, and their
ordinary uninstrumented campaign has no command; `zetesis bench compare`,
`zetesis-series` and `zetesis-bench series` are now `zetesis-bench compare`,
whose `--markdown` prints what `series` printed and whose reports, once given
as `--report LABEL=PATH`, are operands.

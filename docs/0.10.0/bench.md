# zetesis-bench: a design proposal

Status: proposed, for the owner's ruling; nothing here is built. Readers are
assumed to know ruling 0009 (the performance mandate), the corpus of ruling
0018 and the [corpus runner](corpus-runner.md).

## 1. What it is

`zetesis-bench` measures ASP systems on a corpus batch and reports what it
measured. It is the one tool that produces benchmark figures: every time,
memory figure and table in a checkpoint report, the manual or a paper comes
from one of its reports.

It answers a different question from the corpus runner. The runner asks
whether zetesis meets each contract, through the library, and times nothing.
The bench asks how long each system takes and how much memory it needs, and
counts a figure only when the system's answers are right.

The owner's directions it follows, all of 2026-12-11 and 2026-12-12:

- It is the source of truth for benchmarking, used by us and usable by
  others: "the flagship benchmarking system for asp systems".
- No solver and no run is hard-coded. clingo and zetesis are the two systems
  we maintain; another system is added by its user without a change to the
  tool's code.
- A declarative run configuration, with TOML as the leaning, holds the
  commands and points at the workload list.
- A Rust tool of the workspace under its standards: library first, one model
  and a view per audience (JSON, terminal, Markdown, LaTeX), no shell script
  in the run path.
- Every timed system is an external process. zetesis alone is the daily run;
  zetesis beside clingo is the run that supports a claim.
- hyperfine is evaluated for the timing layer (section 7).

## 2. What exists and what is wrong with it

`zetesis-bench` today is about 1,800 lines over the `performance` module of
`zetesis-validation`, about 11,400 lines without its tests.

- **Hard-coded populations.** Five suites (`corpus`, `baseline`, `queens`,
  `series`, `scalability`) are compiled in, each with its own presets and
  limits. A sixth input form, `--workloads`, reads a version 1 bundle manifest
  that the corpus index has replaced.
- **Hard-coded systems.** A producer is `Native` or `Reference`; the reference
  is clingo, with its arguments in the code. A third system cannot take part.
- **Five kinds of invocation** for one case: qualification, warmup, timed,
  diagnostics and memory. Each is its own schedule position with its own
  rules.
- **Its own contract reader.** The matrix reads the older `Contract` of
  `zetesis-validation`, which the runner's reader has replaced everywhere
  else (runner specification, section 8).
- **No LaTeX view**, and the ruling 0009 metrics are not computed: the figures
  of that ruling were derived by hand from the 0.9.0 records.
- **Not used.** The owner's words: "I don't think there's been a clear track
  record of it being used". The surface is too large to hold in mind: the
  manual page that explains it is 544 lines.

What is sound and is kept: the process layer (`zetesis_validation::process`).
It starts a program without a shell, bounds its time and its captured output,
ends its process group at the deadline and records the exit; a helper process
measures a child's peak resident set size. It is tested, and nothing in it
names a solver.

## 3. The model

Five nouns carry the design.

- A **system** is a named command: an executable, its arguments and how its
  output is read. `zetesis` at one worker and `zetesis` at fourteen are two
  systems; so are two builds of zetesis. Nothing else distinguishes "native"
  from "reference".
- A **batch** is a batch of the corpus (`corpus/batches/NAME.json`): the case
  ids and the profile, which gives each case's deadline and its answer bytes.
  The bench reads it through the same loader as the runner, and seals every
  file it reads.
- A **run** is one execution of a run configuration: systems × cases ×
  rounds. It produces one report.
- An **observation** is one process: its case, system and round; its wall
  seconds, peak resident set size, exit and stop reason; and its verdict
  (section 5).
- A **report** is the run's record: every observation, and the identity of
  everything measured (section 6). It is the model. Tables and comparisons are
  views of reports and hold no measurement of their own.

One rule removes most of today's machinery: **a timed process is also the
qualified process.** Each system's command asks for the complete answers, as
ruling 0009 defines the measured time (spawn, solve, output, reap), so the
output of every timed process is there to be checked. There is no separate
qualification run, and a time whose own output was not checked cannot occur.
The check happens after the child is reaped, outside the measured time.

## 4. The run configuration

A run is described by one TOML file. A sketch, not a final schema:

```toml
batch = "correctness"        # corpus/batches/correctness.json
rounds = 3                   # 1 is a screen; 3 or more supports a claim
warmups = 0
reference = "clingo"         # optional; names one system below

[[system]]
name = "zetesis-t1"
command = ["zetesis", "solve", "{files}", "--threads", "1", "--json"]
reads = "zetesis-json"

[[system]]
name = "zetesis-t14"
command = ["zetesis", "solve", "{files}", "--threads", "14", "--json"]
reads = "zetesis-json"

[[system]]
name = "clingo"
command = ["clingo", "{files}", "--models=0", "--outf=2"]
reads = "clingo-json"
version = ["clingo", "--version"]
```

- `{files}` is the case's files in closure order. The executable is found on
  `PATH` unless its path is given; the report records the file actually run.
- `reads` names how the system's output becomes a family of answer sets. Two
  readers are built in: zetesis's JSON and clingo's `--outf=2` JSON. Any
  system that writes clingo's JSON takes part with no code. A system with
  another output format needs a reader, which is code; `reads = "none"` times
  it without checking it, and such a time is marked unqualified in every view
  and can support no claim.
- The deadline and the answer-byte ceiling come from the batch's profile, the
  one place they are stated. The configuration may select cases
  (`cases = [...]`) but states no limit of its own.
- The file is the whole run. `zetesis-bench run FILE` takes no option that
  changes what is measured, so a report and the file that made it always
  agree; the report holds the file's bytes and its SHA-256.

The repository keeps its own runs as files (`bench/daily.toml`,
`bench/claim-5.8.3.toml`, `bench/claim-6.toml`), which replace the compiled
suites.

## 5. Verdicts: when a time counts

Each observation gets one verdict, in this order.

1. **Stopped.** The deadline, the output ceiling, a signal or a failed start.
   Recorded with its reason; no time.
2. **Unread.** The output does not read as a complete family: malformed, or
   the system reports an interrupted or partial enumeration.
3. **Contract.** The family is judged against the case's contract with the
   runner's reader and judge: `@expect`, `@count`, `@cost`, each witness and
   the cautious and brave consequences. A `@query` claim reads atoms that
   `#show` hides, which an external system does not print; the bench does not
   judge it and says so. The runner does.
4. **Agreement.** When the run names a reference, the family must equal the
   reference's family for the same case and round: the same shown sets, the
   same optimum and every optimal tie. This is ruling 0009's condition for a
   time to count toward a claim.

A time counts when the verdict is `qualified`. The others keep their place in
the report under their own names: a zetesis deadline where the reference
finishes is a loss, a refusal at the answer ceiling is `unavailable`, never a
win, and both are listed by name (ruling 0009, "Timeouts" and "Answers
verified").

This needs one addition to `zetesis-solve`: the shown-set claims judged over a
family that holds only what a system printed (its shown sets, its cost and
whether the enumeration was of optima). Today's `ShownFamily` also holds the
full interpretations, which only zetesis in process can supply.

## 6. The report

One JSON document, versioned, written once and whole (as the runner
publishes its report).

- **Identities.** The host (machine model, processor, core count, memory,
  operating system version); the tool's version and executable SHA-256; each
  system's resolved executable, its SHA-256 and the output of its `version`
  command; the configuration's bytes and SHA-256; the batch's and the index's
  SHA-256; each case's files with their SHA-256.
- **Observations.** Every process, in the order run, with its verdict. Raw
  output is not kept; its SHA-256 and byte count are.
- **Nothing derived.** Medians, speedups and class counts are computed by the
  views from the observations, by one library function each, so two views of
  one report cannot disagree.

The order of processes within a round alternates the systems on each case,
one process at a time, so that slow drift of the machine falls on every
system alike.

## 7. Timing, memory and hyperfine

This section rests on hyperfine's documentation, version 2.0.0.

- **What it does well.** Warmup runs, a statistical summary of the rounds
  (mean, deviation, median, extremes), a warning when the rounds contain
  outliers, and a JSON export. Version 2 also records peak resident memory
  and the exit code of each run.
- **Why it is not the timing layer.** It is a program, not a library: its
  documentation states that it exports no Rust interface, so using it means
  starting it per case and reading its files, with a shell script's failure
  modes in a Rust coat. It discards the measured program's output, which
  section 3's rule needs. Its documentation shows no per-run deadline that
  ends a slow process and its descendants; the corpus has cases that need
  one. The process layer we already have does all of this and is ours to
  test.
- **What is taken from it.** The summary statistics, the outlier warning, and
  the habit of reporting a comparison as a ratio with its uncertainty.
- **The experiment that would overturn this.** Time one small and one large
  case, ten rounds each, with our process layer and with hyperfine, on a quiet
  machine. If our wall times differ from hyperfine's by more than the spread
  of the rounds, our timing has a defect and the question reopens. It is
  cheap; it is run when the process layer is wired in and kept as a
  documented check.

**Memory.** Ruling 0009 defines peak RSS as "a separate fresh sample", and
today a helper process is started for it, which doubles the processes of a
run. The operating system reports the resource usage of each child when it is
reaped (`wait4`), the timed child included, at no cost in time. The proposal
is to read it there, which changes how the process layer reaps a child and
changes 0009's text; hence decision 3. The same experiment as above checks
it: the two methods must agree on the same cases before the helper goes.

## 8. Views and commands

```text
zetesis-bench run FILE [--report PATH]      measure; write a report
zetesis-bench show REPORT [--format F]      one report as tables
zetesis-bench compare BASE HEAD [--format F]  two reports, case by case
```

`F` is `terminal` (the default), `json`, `markdown` or `latex`. The LaTeX
view writes `booktabs` tables meant for inclusion in a paper.

- **`show`** gives, per system, the median wall time and memory of each case
  and the verdict counts. With a reference it gives ruling 0009's figures:
  `S` (reference seconds over system seconds) and `R` (memory ratio) per case;
  the size classes L, M and S by the reference's time; wins and losses by
  tier with the 5% band; the geometric means of `S` and `R` per class; the
  timeouts and the unavailable cases by name; and the milestones M1 to M7,
  each met or not. Every figure names its reference.
- **`compare`** sets two reports of the same batch side by side: what became
  faster, slower, newly failing or newly passing. It refuses to compare
  reports whose hosts or batches differ unless told to, and then says so in
  its output.
- **One report has at most one reference**, so no aggregate can mix clingo
  5.8.3 with clingo 6: the clingo 6 comparison is its own configuration over
  the identical-syntax batch, and its own report.
- A view of a single round is labelled a screen. A view states a win, a loss
  or a regression only from three or more rounds, by the median.

## 9. What goes

- The five compiled suites and their presets; `--workloads` and the version 1
  bundle manifests; `--native-interface legacy`; `--without-clingo` (a run
  without a reference is simply a file that names none).
- The `performance` matrix of `zetesis-validation`, and with it the older
  `Contract`, which closes section 8 of the runner specification.
- `zetesis test scalability`: it becomes a batch and a configuration whose
  systems are zetesis at each worker count. `zetesis test backend` checks a
  device against the CPU's answers and is not a measurement; it stays where
  it is until the backend work of Phase 2 (decision 5).
- The 544-line manual page, rewritten for the new tool.

Each removal is a break of the 0.10.0 line, listed in `api-changes.md` and the
changelog (ruling 0008, rule 7).

**The 0.9.0 record.** WP-01's acceptance asks that the 0.9.0 case record still
give its 114 and 111 losses. A small reader turns that one file into the
view's input, as a test of the metric functions; the 0.9.0 report format
itself is not otherwise read.

## 10. Order of work

1. The report model, the configuration and the run loop over the existing
   process layer, with the two readers; the terminal and JSON views.
2. The verdicts, with the `zetesis-solve` addition of section 5.
3. `show` with the ruling 0009 figures, tested against the 0.9.0 record;
   `compare`; the Markdown and LaTeX views.
4. The hyperfine experiment of section 7.
5. Removal of the old matrix and its commands; the manual page.
6. The baselines of WP-01, taken on the finished corpus.

Each step is a topic branch with its review. The old tool stays until step 5,
so no gate loses its measurement in between.

## 11. Limits

- The tool measures; it does not explain. Phase and stage attribution stays
  with `zetesis solve --stats` and WP-02.
- A family larger than the profile's answer bytes is `unavailable`. Counting
  without printing would time a different thing from what ruling 0009
  defines, and is not offered.
- Process isolation is what the operating system gives a child process. The
  tool does not pin processors or control frequency scaling; the report
  records the host so that a reader can judge. BenchExec does more, with
  Linux control groups, and is Linux only.
- Linux and macOS, as the process layer requires.

## 12. Decisions for the owner

1. **The configuration format.** TOML, one file per run, as sketched in
   section 4. *Recommended.*
2. **No measurement options on the command line**: the file is the whole run.
   *Recommended*; the alternative is overrides such as `--rounds`, recorded in
   the report.
3. **Memory from the timed process**, amending ruling 0009's "separate fresh
   sample". *Recommended.*
4. **hyperfine is not the timing layer**; its statistics are taken as method
   and the experiment of section 7 is run. *Recommended.*
5. **`zetesis test backend` stays** until Phase 2; `zetesis test scalability`
   becomes a batch and a configuration. *Recommended.*
6. **A system that cannot be read** may be timed as unqualified
   (`reads = "none"`). *Recommended*, since it lets an outside user start;
   the alternative is to refuse it.
7. **Where the run files live**: `bench/` at the repository root.
   *Recommended*; the alternative is `corpus/runs/`.
8. **The name of the single-report view**: `show`. `report` and `view` are
   the alternatives.

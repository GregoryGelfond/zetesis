# zetesis-bench: a design proposal

Status: accepted by the owner on 2026-12-13, with every recommendation of
section 12; nothing here is built yet. Readers are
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
- An **observation** is one process: its case, system, round and role (a
  warmup or a measured round); its wall seconds, peak resident set size, exit
  and stop reason; and its verdict (section 5). Only measured rounds enter a
  median. A case has a time for a system only when every measured round
  scheduled for it is checked; a claim needs at least three.
- A **report** is the run's record: every observation, and the identity of
  everything measured (section 6). It is the model. Tables and comparisons are
  views of reports and hold no measurement of their own.

One rule removes most of today's machinery: **a timed process is also the
checked process.** Each system's command asks for the complete answers
(every answer set, or every optimal tie of a program with an objective), as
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
claim = true                 # optional; see "Claim runs"

[[system]]
name = "zetesis-t1"
command = ["zetesis", "solve", "{program}", "--threads", "1",
           "--backend", "cpu", "--all", "--json"]
reads = "zetesis-json"
expect_version = "0.10.0"

[[system]]
name = "zetesis-t14"
command = ["zetesis", "solve", "{program}", "--threads", "14",
           "--backend", "cpu", "--all", "--json"]
reads = "zetesis-json"
expect_version = "0.10.0"

[[system]]
name = "clingo"
command = ["clingo", "{program}", "--models=0", "--opt-mode=optN",
           "--outf=2"]
reads = "clingo-json"
version = ["clingo", "--version"]
expect_version = "5.8.3"
```

- **`{program}` is the case's program alone.** Its includes are not passed:
  the program names them itself, and a file given twice is refused. For each
  process the bench writes the case's sealed closure into a private
  directory, relative paths kept, and runs the command there, so the child
  reads exactly the bytes whose SHA-256 the report records.
- **Complete enumeration is the command's duty**, as the examples show
  (`--all`; `--models=0 --opt-mode=optN`). A reader refuses output that does
  not say the enumeration was complete, so a command that forgets the flag
  yields no time, not a wrong one.
- **`reads`** names a reader: how a system's output and exit status together
  become a family of answer sets. Two are built in, zetesis's JSON and
  clingo's `--outf=2` JSON. A reader knows its system's exit codes (clingo
  ends a completed optimization with 30, zetesis with 0) and refuses a
  document that its exit status contradicts. It keeps each printed answer as
  an occurrence. clingo's completion fields do not tell a proved optimum from
  an enumeration of every tie (both end with `OPTIMUM FOUND` and exit 30), so
  the clingo reader is today's `answers::clingo_json`, kept: it reconciles the
  replay of the final incumbent with the document's `Optimal` count and
  retains every occurrence after it. The zetesis reader checks the route the
  document reports (backend, workers) against the one the command asked for:
  right answers by another route are refused. A deadline that the solver
  itself reports is read as a deadline, with the clock that stopped it, not
  as a partial enumeration. When the publication of checked answers stopped
  after the search did, the publication's stop is the one that ended the
  run. Any system that speaks clingo's JSON and exit codes takes part
  with no code. Another output format needs a reader, which is code.
  `reads = "none"` times a system without checking it; such a time is marked
  unchecked in every view and supports no claim.
- **Limits.** The deadline and the answer bytes come from the batch's
  profile. The answer bytes are charged to the decoded displays, per
  occurrence, as the runner charges them. The raw bytes a child may write are
  a different quantity (zetesis's JSON also carries the atoms `#show` hides);
  a capture allowance of the run file, with a stated default, bounds them.
  The report records the values in force (deadline, answer bytes, capture
  allowance) and says which limit stopped a process.
- **The file is the whole run.** `zetesis-bench run FILE` takes no option
  that changes what is measured, so a report and the file that made it always
  agree; the report holds the file's bytes and its SHA-256. The file must be
  a regular file of at most 1 MiB; one past that is refused before it is
  parsed.

**Claim runs.** With `claim = true` the run refuses to start unless it names
a reference that is read and is not a build of the system under test; unless
every system states `expect_version` and reports it; and unless each zetesis
build reports its source revision, toolchain, features and build profile. Today
`zetesis --version` prints only the version, so this needs a build record in
the executable (section 5, additions). A run without `claim` is exploratory:
it measures what it finds, and its views say so.

The repository keeps its own runs as files (`bench/daily.toml`,
`bench/claim-5.8.3.toml`, `bench/claim-6.toml`, `bench/scalability.toml`),
which replace the compiled suites.

## 5. Verdicts: when a time counts

There are three levels, and each is recorded on its own.

**A process** gets one verdict, in this order.

1. **Stopped.** The deadline (the bench's or the solver's own), the capture
   allowance, a signal or a failed start. Recorded with its reason; no time.
2. **Unread.** The reader refuses the output: malformed, an exit status that
   contradicts it, the wrong route, or an interrupted or partial enumeration.
3. **Over the answer bytes.** The decoded displays exceed the profile:
   `unavailable`, never a win.
4. **Contract.** The printed family is one family: Opt(P) for a program with
   an objective, AS(P) otherwise, under no assumption. The bench judges, with
   the runner's reader and judge, exactly the claims that family can
   establish: `@expect`, and each `@count`, `@cost`, witness and cautious or
   brave claim whose range is that family's and whose scenario is empty.
   Every other claim (another range, an `assuming` scenario, a `@query`, which
   reads atoms that `#show` hides) is recorded as unchecked, by name. The
   runner checks them all; the bench does not repeat its searches.

A process that passes all four is `checked`, and its time is a time.

**A pair** is a system's process and the reference's on the same case and
round. Agreement means the same displays, each with the same number of
occurrences, and the same optimum; equal distinct sets or equal totals are
not enough. Ruling 0009 fixes what each pair is:

| System | Reference | The pair is |
| --- | --- | --- |
| checked | checked, families agree | a ratio `S` |
| checked | checked, families differ | a mismatch: no ratio, a failed run |
| deadline | checked | a loss |
| checked | deadline | a win bounded below by deadline / system seconds |
| deadline | deadline | unresolved |
| any other | any other | unavailable, with its reason |

A bounded win establishes no agreement and is never reported as one.

**A case**, for a system, reduces its measured rounds. It has a ratio only
when every scheduled pair is a ratio; the ratio is of the medians. Rounds of
unlike kinds make the case `inconsistent`, listed with each round's kind; no
round is dropped to reach three. Only cases with a ratio enter a geometric
mean; losses, bounded wins, unresolved, unavailable and inconsistent cases
are each listed by name.

**Additions this needs elsewhere.**

- `zetesis-solve`: the shown-set claims judged over a family that holds only
  what a system printed (its displays with their occurrences, its cost and
  its range). Today's `ShownFamily` also holds the full interpretations, which
  only zetesis in process can supply.
- The `zetesis` executable: a build record (source revision, toolchain,
  features, profile) that it can print, for claim runs.

## 6. The report

One JSON document, versioned, written once and whole (as the runner
publishes its report).

- **Identities.** The host (machine model, processor, core count, memory,
  operating system version); the tool's version and executable SHA-256; for
  each system the executable the command resolved to and the executable that
  solved, each with its SHA-256 (the `zetesis` front may hand a solve to a
  sibling executable; the solver's document names the one that ran, and the
  version and build record are taken from that one); the configuration's
  bytes and SHA-256; the batch's and the index's SHA-256 and the limits in
  force; the selected case ids, each with its files and their SHA-256.
- **Seals.** Each executable is sealed before the run relies on it: a
  regular file of at most 256 MiB whose paths are UTF-8, so that the report
  can record them. A version command must run the sealed executable; one
  that resolves to another file, or to that file changed, refuses the run.
  Each is sealed again when the run ends; a system whose
  executable changed has every measurement unavailable, and the run does not
  pass. The executable that solved is recorded for each process as its output
  names it, and as unknown when the output names none (zetesis names it only
  with `--stats`; clingo does not). A system whose output names one that
  cannot be sealed has every measurement unavailable too, and the run does
  not pass.
- **Observations.** Every process, in the order run, with its role and its
  verdict. Raw output is not kept; its SHA-256 and byte count are. A process
  that could not be started is counted apart from the processes run, and the
  run does not pass.
- **Families.** Each checked process's canonical family (displays with
  occurrences, cost, range, and what showed completeness) is kept in a sealed
  file beside the report, bounded by the answer bytes and named in the report
  by its SHA-256, so that a recorded verdict can be verified without running
  a solver again.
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
  modes in a Rust coat. It can pipe or save a program's output, but it does
  not hand each iteration's output to a check under our bounds, which
  section 3's rule needs. Its documentation shows no per-run deadline that
  ends a slow process and its descendants; the corpus has cases that need
  one. The process layer we already have does all of this and is ours to
  test.
- **What is taken from it.** The summary statistics, the outlier warning, and
  the habit of reporting a comparison as a ratio with its uncertainty.
- **What is offered in return.** Trust in a figure should not rest on our
  tool alone. `zetesis-bench replay` (section 8) writes a case of a report
  out again and prints the hyperfine command for each of its systems, so
  that anyone can corroborate a time with an independent tool. The bench
  depends on hyperfine for nothing.
- **The experiment that would overturn this.** Time one small and one large
  case, ten rounds each, with our process layer and with hyperfine, on a quiet
  machine, with the same handling of output on both sides (hyperfine's
  `--output=pipe`, since its default discards output and ours reads a pipe).
  If the wall times then differ by more than the spread of the rounds, our
  timing has a defect and the question reopens. It is cheap; it is run when
  the process layer is wired in and kept as a documented check.

**Memory.** Ruling 0009 defines peak RSS as "a separate fresh sample", and
today a helper process is started for it, which doubles the processes of a
run. The operating system reports the resource usage of each child when it is
reaped (`wait4`), the timed child included, at no cost in time. The proposal
is to read it there, which changes how the process layer reaps a child and
changes 0009's text; hence decision 3. The same experiment checks it: the
two methods must agree on the same cases before the helper goes.

## 8. Views and commands

```text
zetesis-bench run FILE [--report PATH]        measure; write a report
zetesis-bench show REPORT [--format F]        one report as tables
zetesis-bench compare BASE HEAD [--format F]  two reports, case by case
zetesis-bench replay REPORT CASE --into DIR   a case, for an outside timer
```

`F` is `terminal` (the default), `json`, `markdown` or `latex`. The LaTeX
view writes `booktabs` tables meant for inclusion in a paper.

- **`show`** gives, per system, the median wall time and memory of each case
  and the verdict counts, with the unchecked claims by name. With a reference
  it gives each pair of section 5's table: `S` (reference seconds over system
  seconds) and `R` (memory ratio) per case, wins and losses by tier with the
  5% band, the geometric means, and the timeouts, bounded wins, unresolved
  and unavailable cases by name. Every figure names its reference.
- **Ruling 0009's size classes** (L, M, S) are defined by the primary
  reference's time, clingo 5.8.3. A report whose reference is another system
  takes the classes from a 5.8.3 report of the same cases, given to `show`,
  or shows no classes.
- **Milestones.** `show --milestones` scores M1 to M7 only for the mandate's
  own run: a claim run of the repository's mandate configuration, unchanged
  (its SHA-256 is fixed in the tool's tests), which names the mandate batch,
  clingo 5.8.3 single-threaded as reference, zetesis at one worker and at the
  host's core count, and the release CPU build that ruling 0009 defines; M7
  also needs the 0.9.0 memory record. For any other report every milestone is
  `not evaluated`, never `met` or `not met`.
- **`compare`** sets two reports side by side: what became faster, slower,
  newly failing or newly passing. It gives such a verdict for a case only
  where both reports hold the same case id with the same file digests and the
  same limits in force, and for a system only where its command is the same
  apart from the executable. Everything else is shown side by side without a
  verdict, with the reason. A difference of host is stated at the top of
  every view.
- **One report has at most one reference**, so no aggregate can mix clingo
  5.8.3 with clingo 6. The clingo 6 comparison is its own configuration and
  report. Ruling 0009 admits a program to it only if both pinned clingos
  accept the unchanged text with the same answers; that configuration
  therefore runs clingo 5.8.3 as a further checked system, and a case counts
  only where the two clingos' families agree in that run, on the sealed
  bytes. Membership is thus established by each run and cannot go stale
  (decision 11).
- **`replay`** writes the case's sealed closure into the new directory
  `DIR`, each file checked against the SHA-256 the report records, and
  prints one hyperfine command per system of the report: the recorded
  command with its resolved executable, the report's number of rounds, and
  output read through a pipe as the bench reads it. It runs nothing itself.
  It refuses when a file or an executable no longer has its recorded digest.
  What hyperfine then reports is a corroboration of the wall times only: no
  output is checked and no deadline holds, so it supports no claim, and a
  case that the report records as stopped at its deadline is refused.
- A view of fewer than three measured rounds is labelled a screen and states
  no win, loss or regression.

## 9. What goes

- The five compiled suites and their presets; `--workloads` and the version 1
  bundle manifests; `--native-interface legacy`; `--without-clingo` (a run
  without a reference is simply a file that names none).
- The `performance` matrix of `zetesis-validation`, and with it the older
  `Contract`, which closes section 8 of the runner specification. The matrix
  has consumers outside the bench, which move first: the CLI builds its
  `--stats` wire types from it (`output/handovers/samples.rs`); a solver test
  uses it as an independent receiver (`formula_queue/lookahead_tests`); and
  the manual's `book-workload` example imports it. All three build and pass
  before the matrix goes.
- `zetesis-bench run --residual-evidence`: it validates each child's
  artifact and pools GPU residual samples, and times nothing. It is evidence
  for the device path, not a measurement, and neither the new bench nor
  `solve --stats` replaces it. It is not removed by this proposal: it stays,
  with the part of the matrix it needs, until the backend work of Phase 2
  rules on it (decision 5). That part of the old code was not read line by
  line for this proposal.
- `zetesis test scalability`: it becomes a batch and a configuration whose
  systems are zetesis at each worker count on the CPU, with clingo as the
  reference, so that every worker count is still checked against clingo's
  complete family and, by the zetesis reader, for the route it asked for; a
  missing or failed comparison is no pass. `zetesis test backend`
  checks a device against the CPU's answers and is not a measurement; it
  stays where it is until the backend work of Phase 2 (decision 5).
- The 544-line manual page, rewritten for the new tool.

**Compatibility.** Each removal breaks a 0.9.0 interface. Ruling 0008, rule
4, asks for a deprecation in 0.9.x first; the owner's word of 2026-12-12 is
that 0.10.0 is a clean break and nothing goes back into 0.9.x. That word is
not yet in a confirmed ruling (0016 is proposed), so the removals above are
put to the owner by name in decision 9. Each is listed in `api-changes.md`
and the changelog (ruling 0008, rule 7).

**The 0.9.0 record.** WP-01's acceptance asks that the 0.9.0 case record still
give its 114 and 111 losses. A small reader turns that one file into the
view's input, as a test of the metric functions; the 0.9.0 report format
itself is not otherwise read.

## 10. Order of work

1. The report model, the configuration and the run loop over the existing
   process layer, with the two readers; the terminal and JSON views.
2. The verdicts, with the `zetesis-solve` addition of section 5; the build
   record of the `zetesis` executable.
3. `show` with the ruling 0009 figures, tested against the 0.9.0 record;
   `compare`; the Markdown and LaTeX views.
4. `replay`, and the hyperfine experiment of section 7, which uses it.
5. The CLI's statistics types moved off the matrix; then removal of the old
   matrix and its commands; the manual page.
6. The baselines of WP-01, taken on the finished corpus.

Each step is a topic branch with its review. The old tool stays until step 5,
so no gate loses its measurement in between.

## 11. Limits

- The tool measures; it does not explain. Phase and stage attribution stays
  with `zetesis solve --stats` and WP-02.
- The bench checks what one printed family can establish and names the claims
  it leaves unchecked. A case is fully checked only by the runner.
- A family larger than the profile's answer bytes is `unavailable`. Counting
  without printing would time a different thing from what ruling 0009
  defines, and is not offered.
- Process isolation is what the operating system gives a child process. The
  tool does not pin processors or control frequency scaling; the report
  records the host so that a reader can judge. BenchExec does more, with
  Linux control groups, and is Linux only.
- Linux and macOS, as the process layer requires.

## 12. Decisions for the owner

Ruled on 2026-12-13: the owner accepted the recommendation in each item.

1. **The configuration format.** TOML, one file per run, as sketched in
   section 4. *Recommended.*
2. **No measurement options on the command line**: the file is the whole run.
   *Recommended*; the alternative is overrides such as `--rounds`, recorded in
   the report.
3. **Memory from the timed process**, amending ruling 0009's "separate fresh
   sample", once the two methods are shown to agree. *Recommended.*
4. **hyperfine is not the timing layer**; its statistics are taken as method
   and the experiment of section 7 is run. *Recommended.*
5. **`zetesis test backend` and the residual-evidence campaign stay** until
   Phase 2; `zetesis test scalability` becomes a batch and a configuration
   with clingo as reference. *Recommended.*
6. **A system that cannot be read** may be timed as unchecked
   (`reads = "none"`). *Recommended*, since it lets an outside user start;
   the alternative is to refuse it.
7. **Where the run files live**: `bench/` at the repository root.
   *Recommended*; the alternative is `corpus/runs/`.
8. **The name of the single-report view**: `show`. `report` and `view` are
   the alternatives.
9. **Clean-break removals**, without a 0.9.x deprecation: the five suites,
   `--workloads` with the version 1 manifest, `--native-interface legacy`,
   `--without-clingo`, `zetesis test scalability` and the public
   `performance` module. *Recommended*, by the owner's word of 2026-12-12; the
   alternative is a deprecation release first.
10. **Claim runs** require an independent, read reference, stated versions
    and a zetesis build record (section 4). *Recommended.*
11. **clingo 6 membership by the run itself**: both clingos run and must
    agree, in place of a `references` field in the corpus index that a
    checker regenerates (ruling 0009, "Second reference"). *Recommended*: it
    cannot go stale and adds no index field; the cost is one more system in
    that run.

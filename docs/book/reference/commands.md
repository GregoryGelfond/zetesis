# Using the zetesis command

The `zetesis` command solves answer-set programs and checks selected contracts.
Install it using the [installation guide](https://github.com/GregoryGelfond/zetesis/blob/main/INSTALL.md).
Installed commands do not require Cargo at runtime. Programs use the admitted
[ASP language](language.md); these command examples are separate from the
themelios library's source-representation examples.

```sh
zetesis
zetesis solve examples/network-repair.lp --all
zetesis help solve
zetesis help solve --advanced
zetesis version
```

Bare `zetesis` displays concise help. Each task has its own options:

| Command | Purpose |
| --- | --- |
| `solve` | Find answer sets or optimize a program. |
| `test` | Check a corpus, scalability workloads or an execution backend. |
| `devices` | List the GPU devices found, their capabilities and the one `--backend gpu` would use. |
| `help` | Explain a command, including nested tasks. |
| `version` | Report the installed program version. |

Benchmarking is the separate `zetesis-bench` tool, described in
[Benchmarking with zetesis-bench](benchmarking.md); `zetesis bench` answers
with a pointer to it. Help and version requests do not read a program or
initialize a GPU.
`zetesis version` prints the version, copyright year and holder, and MIT license
on one line. `--version` and `-V` provide the same information.
`zetesis devices` performs discovery; it does not prove that a complete solve
will succeed on a listed adapter.

## Supply a program

Pass one or more source files, in the order in which their roots should be read.
Use `-` explicitly for standard input; it cannot be combined with file roots.

```sh
zetesis solve encoding.lp instance.lp --all
printf 'a :- not b. b :- not a.\n' | zetesis solve - --all
```

`solve` without a file or `-` is an argument error. Source loading, includes,
admission and source diagnostics retain their bounded contracts. A successful
parse does not establish that every construct is admitted; unsupported programs
receive an explicit diagnostic. Source diagnostics and arithmetic warnings go
to stderr. See the [language reference](language.md) for supported constructs
and the policy for evaluated zero divisors.

The self-contained [Sudoku example](https://github.com/GregoryGelfond/zetesis/blob/main/corpus/standalone/sudoku/variant-01.lp)
combines exact-one choices with arithmetic block constraints:

```sh
zetesis solve corpus/standalone/sudoku/variant-01.lp --all
```

It has one answer containing 81 `digit(Row,Column,Value)` atoms. Eight given
digits per row make the example a grounding and language check rather than a
difficult search benchmark. Its complete displayed grid is checked by the CLI tests
under default resource limits and independently compared with clingo. The same
authored source and exact display contract are included in the scalability suite.

### Set program constants

`-c NAME=VALUE`, or `--const NAME=VALUE`, gives the constant `NAME` a value, as
clingo's `-c` does. The value replaces every `#const NAME = ...` statement of
the program, in any loaded file, and defines `NAME` when no statement does.
Repeat the option for several constants.

```sh
zetesis solve corpus/standalone/n-queens/variant-07.lp -c n=4 --all
```

The example's own `#const n = 8.` gives 92 answers; with `-c n=4` it gives 2.

The name must be a constant name (a lowercase identifier) and the value exactly
one term without variables, such as `10`, `a`, `"text"`, `(1,b)` or `m+1`. A
value may name other constants, from the program or from another `-c`, and
constants defined from `NAME` see the given value. `-c n=n` leaves `n` an
ordinary symbol; any other value that reaches its own name, such as `n=f(n)`,
is refused as a cyclic definition (clingo 5.8.3 accepts it and expands the name
once). The definitions are held to the source limits on bytes, syntax nodes
and nesting depth. A malformed definition, or a name given twice, is an
argument error before any input is read.

Library callers bind the same values with `ConstantBindings` and
`ParsedSource::with_constants` or `SourceBundle::with_constants`. A runner given
a bundle with its own bindings adds those of `--const`; a name bound in both is
refused. Bindings, merged or not, are checked again against the limits of the
program they are applied to.

## Select answers

The default displays one answer set. Use a positive `--answers N` to request a
different display limit, or `--all` for exhaustive enumeration. The two options
cannot be combined.

```sh
zetesis solve program.lp --answers 3
zetesis solve program.lp --all
```

Without objectives, reaching the answer limit stops the request without claiming
that all answer sets were enumerated. With an objective, search still seeks a
proved optimum; the limit then selects how many tied optima to display. An
interrupted optimization may report verified incumbents whose optimality is
unproved. `--all` requests all tied optima, rather than every nonoptimal model.

For one answer, the default, each better answer bounds the search to strictly
cheaper candidates. The search then proves the optimum without visiting its
other ties, and `--stats` reports their number as unavailable. A larger limit,
or `--all`, admits candidates as cheap as the best answer so far, and counts
every optimal tie.

Shown atoms and terms are a presentation of an answer set. Two full answer sets
can have the same display. Parallel search can change answer order and which
answers appear before a finite display limit; it preserves the complete family
when enumeration finishes. Use one thread or sort complete results when order
matters. The reduct remains the criterion for accepting an answer.

To publish only the total, use `--count`. It prints one decimal integer and a
newline after complete search: the number of full answer sets, or all tied
optimal answer sets when an objective is present. `#show` and `#project` do not
merge these identities. An inconsistent program prints `0`; the empty program
has one empty answer set and prints `1`.

```sh
zetesis solve program.lp --count
```

Counting skips display-term evaluation and projection history. It streams
ordinary answers and retains at most one optimal representative while counting
all optimal ties, under bounds that admit them. Resource limits still apply. An
interrupted or failed search prints no count and reports the reason on stderr
with a nonzero exit status.
An output failure can occur after bytes have been written; consumers must check
the exit status before accepting the total. `--count` cannot be combined with `--answers`, `--all`,
`--models` or `--json`. `--stats` remains available on stderr.

## Choose execution and limits

| Option | Default and meaning |
| --- | --- |
| `--backend cpu` | CPU execution, or `gpu`, which uses the platform's native API (Metal on macOS, Vulkan elsewhere). The full help also lists `metal` and `vulkan`, which name the API. A GPU request is honored or refused. |
| `--threads auto` | The host's available parallelism; one if availability is unknown. |
| `--grounder auto` | Prefer lazy source joins where admitted; formula admission can defer eligible terminal definitions and ground the remaining rules eagerly. It never streams integrity constraints. |
| `--time-limit DURATION` | No deadline when omitted; accepts whole seconds or `s`, `m`, `h`. |
| `--memory SIZE` | Allowance for named storage, derived from the host by default; accepts bytes or `B`, `KiB`, `MiB`, `GiB`, `TiB`. Listed under `--help-all`. |

For formula inputs, automatic admission can reconstruct terminal positive
definitions from each verified base answer. It returns full original answers;
`#show` does not determine which definitions qualify. See the
[grounding contract](../architecture/grounding.md#terminal-definition-analysis).
Explicit `--grounder eager` still requests complete materialization.

For a formula input, explicit `--grounder lazy` selects hybrid grounding:
the producer core is materialized with every eligible integrity constraint whose
instances fit in the formula's share of the memory allowance, the share eager
grounding has. Only constraints that do not fit are streamed: checked from their
admitted source families during search. Streaming saves formula memory but
re-joins the streamed bodies in every search region, which can cost many times
eager grounding's time, so a smaller `--memory` allowance streams more
constraints and trades time for memory. Certified terminal definitions are
deferred too, and reconstructed from each accepted base answer, as automatic
admission does over an eager base. The core uses the selected CPU or GPU backend;
source joins and streamed constraint checks run on the host. Hybrid grounding
uses indexed joins and refuses table joins. With objectives, terminal definitions remain in
the core. Only answers that pass every original constraint enter scoring and
optimal-tie retention.

The three grounders: `eager` instantiates every rule before solving; `lazy`
grounds an eager producer core with the constraints that fit the formula's memory
share, streams the rest and defers terminal definitions; `auto` instantiates an
eager base and defers certified terminal definitions, and never streams
constraints.

Hybrid statistics distinguish retained-core models from original answers accepted
after complete constraint checks, and count the constraint templates and instances
streamed and those grounded in the core. Checks observe the solve's cancellation token
and memory policy. Work and substitution counts remain available in statistics.
A stopped check is incomplete, never an accepted answer or an UNSAT result.

```sh
zetesis solve program.lp --backend cpu --threads 4
zetesis solve program.lp --backend gpu --grounder eager --all
zetesis solve program.lp --time-limit 30s --memory 4GiB
```

An explicit positive thread count overrides this default. The thread setting
selects the applicable host search or closure pool. General GPU execution also
has host candidate production and exact CPU completion; a GPU request does not
move all solving work to the device. An unavailable or failed GPU does not
silently retry on CPU. Choosing a backend per problem is not implemented, so no
value promises that choice: the retired `auto` is refused and names `cpu`, the
default; `dx12` and `gl` are refused because zetesis targets Metal and Vulkan;
`nvidia` is refused and names `gpu` or `vulkan`, since choosing one GPU among
several is not implemented yet.
The [execution chapter](../architecture/execution.md) explains each route.

The deadline starts after input loading and is cooperative. `0` requests an
immediate stop; blocking input, frontend operations and a running device kernel
cannot be preempted. Bare numeric durations retain their historical meaning in
seconds. Fractional values and overflowing unit conversions are rejected.

The public resource controls are `--threads`, `--memory` and the optional
`--time-limit`. The memory allowance defaults to half of the memory available to
the process: its physical memory, or on Linux the memory limit of its control
group when that is lower, as inside a container. When the host does not report
its memory, the allowance is two GiB.
It determines named capacities for source loading, grounding, solving and
output. These capacities do not cover every allocation and can overlap;
the allowance is not a process RSS cap. Closure workers share a collective
capacity, so increasing `--threads` reduces each worker's share. Device batches
may each account a thirty-second of the allowance, except a GPU tight support
batch, which may account a sixteenth so that its update route can engage under
smaller allowances.

Ordinary execution has no selected operation-count or grounding-round ceiling.
Work counters remain available through `--stats`; counter overflow and storage
failures remain checked. Optional analyses and GPU dispatches retain internal
effort bounds. An optional analysis can decline its optimization; a device may
refuse a dispatch that cannot perform its mandatory setup within its capacity.
Explicit bounded library operations remain available for testing and embedding.

```sh
zetesis help solve --advanced
```

Reaching a resource limit or deadline leaves the affected operation incomplete.
That stop does not prove unsatisfiability or optimality. If search finished but
later publication stopped, its established search result remains distinct from
incomplete delivery.

## Read results and statistics

Human output uses automatic terminal color and italics. Each stream resolves
its styling independently; redirected streams stay plain in automatic mode.
A nonempty `NO_COLOR` or `TERM=dumb` disables automatic styling. `--color always` and
`--color never` explicitly override human styling. JSON is always unstyled.

The default human view shows the version and license, selected backend, host
thread allowance and effective grounding mode, followed by answers, the result
and model count. An answer limit is marked beside the count; it does not claim
exhaustive search. A stopped search remains `INCOMPLETE`.

Basic grounding and solving times follow the results. These are exclusive host
intervals, excluding source preparation and output. Lazy or mixed execution shows
one combined duration because grounding is interleaved with solving. Eager base
execution counts original-answer reconstruction as solving. Unavailable intervals
are reported as unavailable, never zero.

Detailed statistics are off by default. `--stats` appends phase and work tables
on stderr after the basic summary. Configuration and basic timings use italic
metadata styling; explicitly requested table data is upright. Required resource and correctness
accounting still operates when statistics are disabled. Optional statistics can
add measurement and output overhead.

The human view separates requested settings from retained execution receipts.
A selected adapter or route does not by itself prove work ran: device submissions
and decoded results are separate counters. Compact work rows include applicable
search/region work, closure checks, device work and eager rule/table activity.
Closure totals cover completed checks only; stopped checks are counted separately.
Eager rule/table rows cover rule instantiation, rather than every grounding phase.
Different work units and search subtotals must not be added together. Unavailable
receipts remain unavailable, even when hardware or instrumentation was requested.
The full counter catalog remains in JSON statistics, the compatibility record
view and the typed library values. The JSON statistics and the record view also
name the executable that did the work, resolved through links (`executable`),
and the record view's `GPU compiled` describes that executable; the human tables
and the typed library values name no executable. In a default install, CPU runs name the `zetesis` you
run, built without GPU support, and GPU runs name the GPU-capable build in
`zetesis-libexec` that it hands them to.

Detailed grounding attribution reports accepted formula work for support
construction. `support_construction_work` includes the complete fixed-point
build. Four disjoint subtotals identify its operations:

- `support_production_work`: selected-rule traversal, variants, domain guards,
  head production and subsequent producer selection.
- `support_order_work`: sorting pending support rows by typed identity.
- `support_wake_work`: preparing the next producer wake set.
- `support_publication_work`: initial, round and final publication, including
  canonical commit and relation postings.

Within production, `support_join_work` measures advancing support-generation
joins, including local joins, and `support_head_work` measures resolving,
admitting and selecting a derived head. These two disjoint subsets exclude join
setup and keyed-group validation. Do not add them to production or to the four
construction subtotals; the remaining production work includes those excluded
steps, rule traversal, variants, domain guards and subsequent producer selection.

Within join work, `support_key_insertion_work` exposes the existing prepaid
head-key insertion tariff: projected slot count plus two for each eligible
attempt, including duplicates. The charge precedes projection, so a later
projection refusal or decline retains an admitted tariff. Separate projection,
transport and freeze charges are excluded. This nested observation adds no work
debit and changes none of the older counters; do not add it to join, production
or construction totals. It measures the fixed logical tariff, not native
interner operations or distinct inserted keys.

The library field and human/JSON key use this same name. The grounding
attribution object retains schema 1 with this additional work field. Older
records omit it; absence means unreported, not measured zero. New records use
zero when no tariff was observed and `null` (`unavailable` in human output) if
its checked accumulation overflowed or a merged constituent was unavailable.

Subtracting these subtotals from construction work leaves plan preparation,
initial scheduling, snapshot/query preparation and round control. Preparation
before this build and later completed-support query setup are outside the total.
These are accepted formula-work charges, not durations or source-expansion
counts. Failed and unwinding operations retain their accepted
prefix; a refused charge itself is excluded. A partial count does not establish
completed support. The existing public phase sequence is unchanged.

```sh
zetesis solve program.lp --all --stats
zetesis solve program.lp --all --json > answers.json
```

`--json` emits one versioned document on stdout. It preserves full model identity,
shown channels, costs and the terminal outcome. Diagnostics and optional
statistics remain on stderr; machine requests retain line-oriented statistics.
A writer failure can leave a truncated document. Consumers must check the final
outcome and process status rather than treat a valid prefix as a complete family.
See the [CLI stream reference](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-cli/README.md#results-and-presentation)
for the schema and publication boundary.

For solving, exit `0` means that the requested run completed, `2` reports an
input, backend, protocol or output failure, and `3` reports interrupted search or
publication. A completed finite answer request is not necessarily exhaustive.
These statuses are distinct from clingo's exit codes.

## Check conformance

`test` checks a declared contract. Its elapsed times are diagnostic observations,
not a benchmark. Human tables are the default; `--json` emits one structured
report on stdout. Corpus and backend checks optionally retain that report with
`--report NEW.json`; scalability checks require this destination for their full
sealed evidence and present a compact view on stdout. Existing report files are
refused. Diagnostics go to stderr.

```sh
zetesis test corpus --repo . --clingo clingo
zetesis test corpus --repo . --json --report corpus-check.json
zetesis test backend --backend cpu --json
zetesis test backend --backend metal --stats --report metal-check.json
zetesis test scalability --threads 1,2,4,8,14 --report scalability-check.json
```

`test corpus` checks every program of the correctness batch,
`corpus/batches/correctness.json`, against external clingo; the report names
the batch and the corpus index by digest, and passes only when every listed
program ran. `--repo` defaults to the current directory, the repository root.
`--timeout-seconds` and `--capture-bytes` default to the batch profile's
limits, and the report records the limits used. Inputs are verified
locally and are never downloaded. The comparison preserves selected displays,
model multiplicities, optimum ties and costs. It does not recover hidden clingo
interpretations from a projected display. Clingo remains an external reference,
never the grounder or solver for ordinary zetesis solving.

`test backend` needs no repository corpus or clingo installation. It checks
three fixed complete answer families and their requested execution routes:
tight support, a general reduct query, and optimum ties. It compares the
selected route with CPU execution and known full-model contracts. Actual route
and work evidence is mandatory; a requested device name alone cannot pass a
check. This small installed check is distinct from the repository's maintained
58-test physical qualification suite.

Corpus and backend checks accept every backend: `--backend cpu` (the default),
`gpu`, `metal` or `vulkan`. GPU corpus checks request the eager general formula
route. Decoding a Vulkan route awaits qualification on a Vulkan host. An
unavailable GPU remains a nonpass; it does not trigger CPU fallback.

`test scalability` uses the same twenty workloads as `zetesis-bench run --suite
scalability`: authored queens at n=8/9/10, authored pigeonhole at h=5/6/7,
authored Mastermind at colors=5/6/8, nested Mastermind at colors=8,
unchanged queens variant 02, SEND+MORE=MONEY, task allocation and the authored
Sudoku grid, followed by prime sieve at n=30/100/300 and subset sum at n=12/20/30.
The arithmetic cases retain complete output: prime sieve has one answer set at
each size, and subset sum has 15/64/296. It checks one complete clingo family and
one native family per requested thread count, with
no warmup, timed or RSS rounds. Native profiles request CPU eager grounding,
indexed formula joins, region search and one exact completion worker. Thread
counts default to `1,2,4,8,14`; one through eight profiles, each at most 256
threads, are admitted. The positional root and `--examples` both
name the repository root and default to `.`: the batch is read from its
`corpus/` and the authored programs' metadata from its
`examples/scalability/`. Both must come from the maintained checkout. `--include-einstein` adds the unchanged Einstein
riddle as a twenty-first workload. `--memory` applies one native memory allowance
to each requested thread profile.
All workload contracts, original/derived source digests, executable identities,
observations and failed or unlaunched positions remain in `--report NEW.json`.
Amended inputs use the complete reference family rather than the original
default-size model count. A refusal or timeout remains a nonpass.

The scalability workflow requires Linux or macOS for bounded child capture.
Its overall scheduling deadline defaults to 1,800 seconds, adjustable with
`--campaign-seconds`; cumulative captures and serialized evidence are separately
bounded by `--total-capture-bytes` and `--report-bytes`. It never replaces an
incomplete case to finish the population.

`test backend` currently requires Linux or macOS for bounded child-process
capture. On other platforms it reports the unavailable capture capability as a
nonpass. `test corpus` has a separate portable direct-child capture path; that
path does not provide the Linux/macOS process-group cleanup contract.

The native executable defaults to the installed command's own `solve` entry
point. `--zetesis PATH` selects another executable supporting that modern
interface. Corpus checks resolve `--clingo clingo` through `PATH`. Each child
has a default 30-second timeout and an 8 MiB combined stdout/stderr capture
ceiling, adjustable with `--timeout-seconds` and `--capture-bytes`.

On Linux and macOS, the process entry handles SIGINT and SIGTERM cooperatively
for `test`: it stops further launches, settles owned children under the cleanup
bounds and retains incomplete evidence. Reusable library operations accept
caller-owned cancellation flags and install no global signal handlers. SIGKILL,
a crash or forced process termination cannot use this cooperative cleanup path.

`--stats` follows the test kind, for example `test backend --stats`.
It adds optional elapsed-time details and is off by default. Backend and
scalability checks always capture the internal statistics required to verify
actual execution; Metal corpus checks also require route telemetry. Turning off the optional
view never removes evidence needed to pass a check.

## Consume machine output

| Command with `--json` | Stdout format |
| --- | --- |
| `solve` | One versioned answer/outcome document |
| `test corpus`, `test backend` | One structured conformance report |
| `test scalability` | Compact `zetesis_scalability_conformance`, schema 1; full sealed evidence is at required `--report` |

The compact scalability view includes workload/profile identities, source and
executable seals, each check's decision and explanation, its blocker when any,
model count/cost, required route observations and process stop/exit/failure
diagnostics. Full bounded raw captures remain in the required report file.
`--stats` adds elapsed observations to the view; it does not change retained
evidence or schedule measurement rounds.

Argument parsing errors precede a typed command: they leave stdout empty and
write a diagnostic to stderr, including when `--json` was requested. Process
initialization failures, such as failure to register interruption handling, also
return exit 2 with a diagnostic and no machine document. Once the workflow has
started, a test failure before any stdout write attempt emits one
`zetesis-test-failure` document, including failure to publish the retained
report. It uses schema 1. Once publication has been attempted, no second
document is appended: a writer can modify its sink before reporting failure.
JSON output may therefore be truncated or retain only a prefix. Check the
process status and terminal report; successful earlier samples do not establish
completion.
Diagnostics remain on stderr, and JSON never contains terminal styling.

For `test`, exit `0` means all requested checks passed, `1` means the published
report contains nonpasses, and `2` means setup, operation or publication failed.
These statuses
do not replace the independent Rust, Lean, coverage, oracle and physical gates
in the [validation guide](validation.md). Published performance claims remain
bound to the protocols and identities in the [performance records](performance.md).

## Existing scripts

File-first invocations remain accepted, including `zetesis program.lp --models 0`.
Their missing-input default remains standard input, and their existing statistics
records are preserved. Prefer explicit `solve` in new scripts. The old flags
`--workers` and `--memory-budget` remain aliases for `--threads` and `--memory`;
`--models 0` maps to `--all`, and positive `--models N`
maps to `--answers N`. Conflicting answer-selection flags are rejected.

`--help-all` remains an alias for full solve help. Historical measurement recipes
keep the command spellings of the binaries they identify; do not rewrite those
records when migrating an ordinary invocation.

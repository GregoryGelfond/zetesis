# Contributing to zetesis

Start with the [guided tour](docs/book/architecture/tour.md), then the
[library map](docs/book/rust/libraries.md). The [documentation build guide](docs/book/building.md)
explains how to build the manual and exercise its Rust examples.

zetesis implements exact answer-set solving through the reduct, with composable
parallel and device execution. It uses themelios for source representation and
analysis. Every supported profile follows the same correctness and authored-code
standards; unsupported features require explicit boundaries. The MIT license
names Gregory Gelfond.

## Design from the logic programmer's questions

Public semantic operations speak about programs, atoms, interpretations, answer
sets, consequences, objectives and proved conclusions. Read themelios-program and
themelios-analysis as examples: operations describe logical objects and their
properties; their implementation strategy is a lower layer. An unchecked
interpretation is not an answer set. A verified incumbent is not a proved optimum.
A stopped search is not an inconsistency result.

Reuse themelios's program, symbol, provenance and analysis vocabulary at the
source boundary. Native dense IDs, packed relations and formula DAGs are justified
execution representations with explicit validated conversions. Do not flatten
logical values into strings for internal exchange or add another ASP parser.
Keep the reviewed Git dependency pin. A dependency update must establish its
source, API and semantic compatibility explicitly. Declare a dependency that
several workspace crates use once, in the workspace table; each member adds
only the features it needs. Requirements are caret ranges, and `Cargo.lock`
fixes the version every build uses, so an update is a reviewed change to the
lock; an exact requirement stays only where one release must match another,
with that reason beside it.

Library-first means a consumer can use the capability without clap options,
process invocation, global I/O or parsing rendered prose. Typed configurations,
models, faults, limits and outcomes belong to the capability. Human, JSON and
consumer-specific views derive from those values. A CLI maps arguments, loads
sources, selects views and handles process exit; reusable orchestration belongs
below it. The [session boundary](docs/book/rust/sessions.md) documents the current reusable
entry points and their remaining integration limits.

Use modules within an existing capability by default. Add a crate when it creates
a useful independent dependency boundary, not merely because a diagram has
another box. Reuse one implementation across source and already-admitted input
doors. State ownership, failure semantics and costs on public operations. Keep
pure transformations separate from injected execution effects and resource
accounting; small named operations should make dependencies and parallel work
visible without excessive abstraction.

## Make represented knowledge inspectable

Name the audience at each boundary: ASP authors need the program's semantics and
admission limits; Rust consumers need ownership, effects, costs and typed errors;
maintainers need the invariants connecting the representation to the reduct.
Document departures from their expected semantics where they encounter them.

A distinction in a type must have a producer and a consumer. A consumer forced
to infer missing state from a string, sentinel or incidental control flow is
evidence that the representation needs refinement. Distinguish an arithmetic
consistency check from provenance, a candidate from an answer set, and recorded
evidence from a guarantee that the implementation establishes that evidence.

A name locates a concept in the domain's taxonomy; its full contract belongs in
documentation. Naming carries truth, including whether an operation computes a
value or writes to an external sink. Difficulty naming a function is evidence to
revisit its concepts and decomposition. Give meaningful steps and constants names
when the name adds knowledge; avoid aliases for literals that already express
their meaning. Represent absence explicitly rather than borrowing a valid value
as an undocumented sentinel.

One concept, one name. A word that denotes several things under-represents each
of them: give each thing its own name and use it in its context, and let a
shared mechanism keep its one name beneath them. Two words for one thing are the
same defect the other way: choose the name the thing's own module defines and
use it in the fields, the text, the serialized keys and the manual alike. Two
words that name two different things are not a conflict, even when the things
are related; state the relation once, where the second is defined. A generic
word qualified by its module, such as one measurement's `Case`, names the same
concept in each context and stays.

Use the logic programmer's word at a semantic boundary and an execution word for
an execution primitive, and let neither stand in for the other. A fluent reader
is surprised most by an unmarked departure from the field's term, so a departure
is documented where it happens. A name of the formalism carries a plain gloss
where a reader first meets it, "never: no seed of the region satisfies it", and
the name alone afterwards; the manual's [Vocabulary](docs/book/vocabulary.md)
page is the registry of the chosen names. A consumer-facing name, a serialized
key or a table column, changes only with its older spelling recorded beside the
retained records that use it, so that a record written before the change stays
readable. The [cancellation API migration](docs/book/rust/outcomes.md#cancellation-and-deadlines)
distinguishes the shared token from broader interruption variants and retained
record vocabulary. Executables follow the same rule: live documentation runs and
lists only binaries the workspace builds, which a portable-gate regression
checks, while a page recording a dated measurement carries the marker
`<!-- A dated record: its commands keep the spellings of the binaries it records. -->`
on a line of its own below its title, so that its recipes keep the spellings of
the binaries they record.

Design an algorithm with its correctness argument: preconditions, postconditions,
maintained invariants and a decreasing measure or finite bound for termination.
Name the concepts carrying that argument. Use pure transformations where they
make the knowledge explicit; keep state and execution effects at named boundaries.
An explicit cursor over foreign input needs its own frame invariant and resource
bound. Iterator syntax or structural recursion alone does not establish safety.

A new representation or API must explain the algorithm it serves, its ownership
and cost model, the resulting complexity, and why a simpler representation would
lose necessary information or increase that cost. State worst-case work and
retained space separately. Measure the expensive operation before claiming that
an optimization matters to ordinary solving.

Keep caller contracts and maintainer invariants self-contained. The manual explains current contracts and durable design arguments. Keep
development diaries and transient qualification records outside the source tree.
Retain curated fixtures, provenance and reproducible checks for public claims.
Documentation must be intelligible without access to private working records.

Keep the manual's runnable examples in shared checked source files. Link semantic
definitions and algorithms to named implementation APIs or modules and the
corresponding Lean declarations. During each change, follow affected references
and check both their targets and the claims they support. A working link alone
does not establish correspondence. Prefer stable include anchors to line-number
excerpts, and maintain the book with the implementation it describes.

The [language coverage checklist](docs/book/reference/language-coverage.md) uses
stable identifiers for known language boundaries. Keep those boundaries and
their linked evidence consistent with the admitted-language reference. Partial
support does not establish a complete contract, and unclassified scopes remain
explicit. Checklist counts do not measure a percentage of language parity.

## Carry the semantic contract into Lean and Rust

Use the same mathematical distinctions in the specification, public APIs and
Lean: original theory, interpretation, satisfaction, frozen reduct, stability,
coverage and objective ordering. Explain any representation correspondence.
State an optimization's applicability and preservation law before its physical
schedule. A class certificate may justify a specialized check; candidate
restrictions never replace the original theory whose stable models are sought.

New solving algorithms, for candidate generation and membership alike, must
compose reduct operations from reusable joins, maps, masks, reductions and
fixed-point computations. Do not migrate candidate generation or reduct checking
to a SAT/CDNL architecture; the reduct alone decides membership. Candidate
generation may learn from conflicts, such as a region that narrows to empty or a
rejected candidate, when what it learns is a sound consequence of the program,
is represented and applied with those same primitives, and never enters a
membership certificate. Semantic planning precedes physical scheduling: a
checked class certificate has the same original-theory meaning on CPU and GPU.
State the actual host/device work and completion requirements separately from
the requested backend.

GPU kernels read only workgroup memory they have written. Every workgroup
location an invocation reads was written earlier in that workgroup, by the same
invocation or by another invocation ordered before the read by a barrier or a
uniform load. Every index into a workgroup array is within the array: the bounds
policy wgpu compiles with replaces an out-of-range index with some in-range one,
possibly a location nothing wrote. Pipelines keep WebGPU's zero-fill of
workgroup memory (`ZERO_FILL_WORKGROUP_MEMORY` in the wgpu runtime), which this
rule makes unobservable. For the formula and tight kernels that is a measured
decision, taken at commit c7c5feb7 on an Apple M4 Pro GPU under Metal: removing
the fill gained no material kernel time on the formula kernel, measured on
Family Crossing (`examples/family-crossing/integrated.lp`), or on the tight
kernel, measured on the original wide Mastermind program
(`examples/wide-mastermind/68/mm-68-examples.lp`, not
`examples/scalability/mastermind.lp`), each under eager and lazy grounding and
beside the corpus cases that dispatch it. At the measured allowance
(`--memory 24GiB`), the wide Mastermind runs took both of the tight kernel's
paths: the eager runs its declined route while their batches grew and then its
update route, and the lazy runs its declined route; a later measurement confirms
each path from its runs' statistics. The least-model oracle, aggregate and
relation kernels, which no measured workload dispatched, keep the fill
undecided. The decision covers each kernel as it stood at that commit: once a
kernel's code changes, beyond its comments, its decision is open again, which
obliges nothing while the kernel keeps the fill. The rule stays in force with
the fill on: a kernel whose result depended on the fill would rely on an
initialization its code does not state, and the rule is what lets the fill be
removed from a kernel without a new argument. The fill is removed from a kernel
only where a kernel-time gain, measured on that kernel at the commit that
removes the fill, repays it, and only once, at that commit, the kernel is
reviewed against this rule again and its physical comparison also passes with
every workgroup location first set to all zeros and to all ones, with identical
result records. The formula kernel's round and work counts are excluded from
that comparison, since they vary between runs of one input with the order of
its atomic narrowing; a read before write that changed only those counts would
go undetected, within the round and work limits whose residuals the host
completes exactly. Without the fill an unwritten location would hold whatever
the memory last held, which can be another program's data. Review every change
to a kernel with workgroup memory against this rule, not only new kernels,
workgroup variables and indices: moving, removing or conditioning a write, a
barrier or a uniform load can break it too. Beside each workgroup variable's
declaration, state who writes it and what orders that write before its reads,
and restate the rule in the kernel's header; the physical tests' CPU
comparisons are evidence for it, not proof.

Separate three obligations: semantic laws, executable representation/refinement,
and measured backend behavior. Existing Lean laws do not certify Rust, shaders,
parsing or hardware. Do not use proof counts or passing regression tests as a
substitute for an unproved correspondence. New proofs use the pinned Lean
package, its audited axioms and source-hash record; no proof holes or hidden
assumptions. Follow the [structured proof convention](proofs/STYLE.md) and
[proof boundary](proofs/README.md).

For a solver release, restrict proof development to the fundamentals enabling
formal verification of zetesis: semantic laws, representation correspondence,
grounding/search coverage, reduct checking and honest bounded outcomes. Choose reusable
ASP and stable-model definitions, explicit module boundaries and careful source
attribution so these results can naturally become part of a broader Lean theory
library. That larger collection is a design horizon, not a requirement to
formalize unrelated literature or extract a separate package during solver work.

Keep model identity distinct from its displayed projection, publication distinct
from verification, and resource exhaustion distinct from exhaustive coverage.
Refuse unsupported constructs and exceeded limits explicitly. Interchange may
lose declared source provenance; it may not silently change answer sets, costs,
output or admitted control semantics.

## Verification and review

Follow the workspace's rustfmt, pedantic Clippy, documentation and authored
unsafe-code gates. The one Clippy threshold the workspace sets is in
`clippy.toml`, with its reason beside it. Resolve diagnostics in the
implementation; a passing command does not justify hiding an unused operation
or weakening a check. Do not suppress
`dead_code`, its `unused` parent group or `warnings`, whether with `allow` or
`expect`. Do not manufacture uses or widen visibility to evade these checks.
Declare each item at the visibility it has: the workspace denies
`unreachable_pub`, so `pub` marks only what a crate root exports, and an export
that nothing outside its crate needs is narrowed or, unused, removed.
Shared test helpers should expose cohesive operations and be compiled only by
the consumers that need them. Helpers that several crates' tests share live in
internal support crates, each over one dependency closure, so a test build
compiles only what its tests use and no crate's unit tests link a second copy of
that crate. `zetesis-test-support`, over `zetesis-core`, holds the sinks that
fail on purpose and the writers that record each write call, builders of small
programs and nonzero counts, the reader of a JSON document's spelled atoms, the
answer sets a comparison holds, the data several crates' tests read and the
repository directories they read in place, the shell scripts a test runs as
child processes, the names the harness gives a crate's own tests, and the search
for the least resource limit an operation
needs. `zetesis-theory-support`, over `zetesis-ferraris`, holds the
small-theory builder and the CPU reference a device's aggregates are compared
with. `zetesis-clingo-support`, over `zetesis-validation` alone, finds clingo,
runs it within bounds and decodes its reports, so a comparison reaches clingo
without compiling a solver. `zetesis-reference-support`, over
`zetesis-themelios`, admits a source under default or given limits, enumerates
a small program's answer sets through the reduct check, prepares a source and
grounds it for hybrid execution, writes the temporary source bundles several
crates' tests load or run, and names, by the resource a refusal reports, the
limits an admission takes and those of loading a bundle, building an objective
plan and evaluating observations, as its `resource_limits` module states. A
helper that only one crate's tests use stays in that crate's
`tests/integration/support`, as the pairings of limits only one crate's tests
set do. The support crates are not published, and every
coverage report skips their sources.

The data a crate's tests read, unit or integration, lives in its
`tests/fixtures/`. Property tests keep proptest's default failure persistence:
the integration binary's regression seeds live in
`tests/proptest-regressions/<module>.txt`, and unit tests' in
`proptest-regressions/<path>.txt` at the crate root. Commit a seed with the
change that fixes the failure it records.

zetesis-maintenance's `authored_lints` regression checks literal Rust attributes
throughout the maintained source roots, including inactive `cfg_attr` branches
and literal macro templates. Quoted examples are not attributes. It refuses
every `#[allow]`, and every `#[expect]` its list of named exceptions does not
name, and every workspace member's manifest that does not
hand its lints to the workspace with `[lints] workspace = true` alone. This
complements the compiler and review: it does not expand procedural macros, and
of Cargo configuration it reads only the members' lint tables. Keep
`dead_code = "deny"`; `forbid` conflicts with attributes
generated by clap derives and Rust's example test harness.

Ignore a test only when it needs a resource a plain `cargo test` cannot
assume. Its reason begins with that resource, `requires clingo:`,
`requires Metal:` or `requires Vulkan:`, and goes on to state what the test
establishes, with any qualifier that bounds the claim after a semicolon.

The oracle gate runs the clingo tests its campaigns in `scripts/check.sh`
select by hand: test targets and, within a crate's `integration` target,
test-name filters naming modules. The hardware gate runs each backend's reviewed
selection by exact name. zetesis-maintenance's `ignored_tests` check, which the
portable gate runs, reads the reasons, the campaigns and the selections. It fails
when an ignore names no resource, when a clingo test is selected by no campaign
or a campaign's selection holds none, and when a Metal or Vulkan test is missing
from its backend's selection or a selection entry names no such test. After its
campaigns, the oracle gate checks each campaign's run against that same reading:
a campaign must run at least one test, and exactly the ignored tests its filters
select, so a filter matching nothing, or a selected test the campaign's features
compile out, fails the gate. Select a new clingo test's module in a campaign,
and a new hardware test in its backend's reviewed selection, when the test is
written.

A foreign API can require a signature or field name that conflicts with a style
lint. Such an exception must use a narrow `expect` on the required declaration,
explain the actual interface constraint, and join the audit's exception list,
which names the file, the item and the lint with that constraint. It remains an
exception, subject to
review; this is not permission to suppress implementation defects. Unsafe code
is admitted on the same terms, and only when the maintainers accept the foreign
call that needs it: a narrow `expect(unsafe_code)` on the one item that makes
the call, a `SAFETY` argument at the unsafe block that includes why the
declaration matches the foreign prototype, and an entry in the audit's exception
list, which is the register of every such call. A crate holding one denies
unsafe code rather than forbidding it. The one accepted call reads the host's
physical memory on macOS (`sysctlbyname` for `hw.memsize`, in zetesis-cli). Avoid
unbounded recursion on foreign input, unchecked arithmetic and hidden allocation
or fallback behavior. Make malformed input, cancellation, partial results and
writer/device failures intelligible typed outcomes.

A per-event kernel may be forced inline, alone or as one of a set measured
together, when a recorded measurement shows that forcing pays. The measurement
compares instructions retired, with an instrument the record names, and wall
time as zetesis-bench measures it, on the default path at equal work receipts,
on workloads in the repository, and states its aggregation; it is recorded in
the [observations reference](docs/book/reference/observations/README.md) with
the source and executable identities, toolchain, build profile and host.
Kernels forced together are admitted on the measurement of the set. Each uses a
narrow `expect(clippy::inline_always)` that states why and an entry in the
audit's exception list. Such an exception is admitted only when the
maintainers accept it, as an unsafe call is. It reopens, with the whole set it
was admitted with, when a kernel's code changes beyond its comments and its
expectation's reason, or when the toolchain or the release profile changes.
[The closure kernels the audit names](docs/book/reference/observations/README.md#forced-inlining-of-the-closure-kernels)
are one such set, measured under Rust 1.100.1 and the release profile (fat
LTO, one codegen unit).

Use `scripts/check.sh portable` for portable Rust tests, lint, strict docs
and benchmark correctness, including the two maintained standalone Rust packages.
Their checks remain separate from the workspace coverage population. Run
`scripts/check.sh oracle` for the relevant external
clingo comparisons, `scripts/check.sh coverage` for both independent 91% line
coverage floors, and `scripts/check.sh proofs` when proof sources or records change.
Local `scripts/check.sh coverage --metal`, or `coverage --vulkan` on a Vulkan
host, adds the backend's reviewed physical tests to workspace coverage:
native aggregate reduction, typed relation masks, tight and formula
oracles and their overlapping checks, shared-context composition, compute-pass
timestamp attribution and failure handling, ordinary formula CLI paths,
complete-world-view collection and caller-owned session
resources with exact executor context and compiled-profile identity, first-need
compilation of fitted workgroup sizes and adapter selection over a prefetched
enumeration, and combined
head, objective and output contracts over complete answer-set families. The
session group also checks complete terminal-definition reconstruction over
device-verified base answers, automatic tight membership on the device, general
device checking for non-tight theories, and tight work refusal before dispatch.
Hybrid session checks cover streamed constraints, optimal ties, queued
interruption, source faults and terminal reconstruction over device-checked cores.
These are the current required tests, not a claim that a newer source has been
physically qualified; recorded coverage remains bound to its stated source.
The formula CLI group also checks completed-support table joins with actual table
probes and GPU candidates against complete CPU/device answer families.
Every target group must report its
expected named passing tests. `scripts/check.sh hardware` qualifies the host's
own device backend without instrumentation, Metal on macOS and Vulkan
elsewhere, or the one named by `--metal` or `--vulkan`: the same eleven groups
of 59 exact tests, each backend's reviewed selection, checking complete CPU/device
answer families and explicit failure boundaries; a change to a device route is qualified on
every backend the hosts at hand expose, and the record says which. The
portable report is retained separately; the CPU-only profile independently
instruments `zetesis-solve`, `zetesis-engine`, the `zetesis` facade and
`zetesis-cli`. The historical `cli-cpu` directory name is retained.
`target/coverage/toolchain.json` records the finite selection, with
per-group logs and status files under `target/coverage/workspace`; the
hardware gate keeps its logs and status files under `target/hardware`. Neither
floor changes; every report and floor leaves out the test-support crates'
sources, which `toolchain.json` records under `project_added_filename_filters`.
Unlisted GPU paths still require their own physical qualification.
After both reports are written, the gate checks both floors even if the first
fails. `target/coverage/floors.tsv` retains each profile's exit status;
`target/coverage/status.txt` remains incomplete unless both floors pass.
Coverage requires cargo-llvm-cov 0.8.7, the floor in
`validation/cargo-llvm-cov-version`, or a later release that the
[floor rule](docs/book/reference/validation.md#release-floors) admits;
`toolchain.json` records the release found.
Run `scripts/check.sh book` for the checked manual. It requires mdBook 0.5.4;
Lean uses the toolchain pinned under `proofs`. External comparisons require
clingo 5.8.3 on `PATH` and its absolute executable path in `CLINGO`, as described
in the tool setup guide. That release is the text of `validation/clingo-version`.
They also require elenctic on `PATH`: release 1.1.0, the floor in
`validation/elenctic-version`, or a later release that the floor rule admits.
Tests should exercise semantics and failure boundaries,
including property and adversarial cases; do not mirror the implementation or
weaken gates to accommodate a feature.

A `cargo test` that reaches `zetesis-facade-consumer`, as
`scripts/check.sh portable` does, prints an `unused workspace dependency`
warning for each entry of the root `[workspace.dependencies]` table, 41 at
present. The project that the compile-fail test builds with trybuild produces
them: the harness copies the root table into that project, and the project
inherits none of the entries. They do not name unused entries of this
workspace. Remove an entry only when no member inherits it, and not to quiet
these warnings. Revisit them before the 0.10.0 release.

Write the proposition before changing its implementation, then demonstrate that
the assertions detect its violation. Tests claiming multiple execution routes
must check which route actually ran. A test claiming retained results must inspect
their identity and evidence. Coverage locates unexercised code; it does not prove
assertion strength. Selected negative controls, systematic mutation campaigns,
input fuzzing and mathematical proofs discharge different obligations. Report
the instrument and scope actually used.

Before adding a test for uncovered code, establish that the code still serves
an admitted behavior or necessary failure boundary. Remove obsolete states and
unreachable responsibilities when their absence is justified; retain necessary
defensive behavior even when exercising it requires a separate qualification.

A test name states one proposition. Split independent claims joined by a
conjunction into separate tests, with meaningful shared setup where useful.
Rationale belongs in a comment, not in the identifier. Names over fifty characters
trigger a reading for hidden conjunctions or appended rationale; fifty is not a
length ceiling. A longer name is appropriate when it states one coherent claim.
Multiple assertions may jointly establish one invariant, and multiple inputs may
exercise that same proposition; neither test count nor identifier length measures
assertion strength.

Clingo is an external qualification oracle, never a production solver dependency.
Its observable results corroborate the intended answer-set semantics; its
internal representations and algorithms are not an implementation specification.
Investigate a disagreement against the declared semantics rather than copying
internal behavior or assuming either implementation is correct.
Preserve original corpus inputs. Retain complete models, optimal ties, objective
priorities and completion evidence in comparisons. Match candidates and work
where a comparison claims to do so; record toolchains, binary/source identities,
resource limits and actual backend execution. CPU coverage does not qualify a
physical GPU. Performance claims need reproducible end-to-end evidence, including
grounding, solving, output, transfer and exact residual work where applicable.

The [manual](docs/book/index.md) has three parts: solver architecture, the library
programmer's manual and the Lean proof library. Keep all three current with the
implementation. Lean sources, theorem statements and proof checks are
programmatic deliverables, not deferred documentation. Update claims and
limitations together. Comprehensibility to an ASP/reduct practitioner is a review
criterion alongside correctness and performance.

Give every baseline, candidate and mutation checkout its own Cargo target
directory. A primary checkout may share its target among its own package checks;
an alternate source tree may not reuse it. Preserve source and executable
identities with experimental evidence. If a target has been shared across those
trees, treat its checks as provisional and qualify again from a fresh target.
Matching Cargo artifact filenames do not attest which source tree produced them.

## Build storage

Workspace development and test builds use `line-tables-only` debug information.
This retains source locations in backtraces while keeping embedded debug data
within the validation tools' unchanged 256 MiB executable ceiling on Linux.
Debug assertions and overflow checks remain enabled. For local variable/type
inspection, request full debug information explicitly with
`CARGO_PROFILE_DEV_DEBUG=full` or `CARGO_PROFILE_TEST_DEBUG=full`; the resulting
executable may exceed that ceiling and cannot qualify a bounded process check.
Release and benchmark builds retain fat LTO with one codegen unit.

Give each build directory an owner and a retirement point. Reuse an active
checkout's target for compatible checks; keep distinct source trees and
instrumentation populations separate. Do not create another full build tree
without a concrete isolation or comparison need. Check available space before
large builds, accounting for temporary compiler output and retained baselines.

At closeout, retain the source revision, tool and command identities, reports,
required profiles, and the specific binaries or other inputs needed for pending
qualification, reproducible evidence or the next comparison. Store those durable
artifacts outside disposable build directories and verify the retained copies.
Then remove completed build caches, including incremental state and superseded
targets. Record any build tree that must remain and the condition for retiring it;
a historical path in a log alone does not make an entire target tree permanent.
Keep one comparison baseline unless the next experiment needs more.

Preserve unique source files, unpublished work and active qualification inputs.
Coordinate cleanup when another process or contributor owns the directory.
Failed checks retain their reports and failure evidence; retaining a failure
does not require keeping every rebuildable dependency artifact indefinitely.

## Repository presentation

Keep the GitHub description, topics, README badges and release metadata aligned
with the maintained language and execution references. Describe implemented
capabilities separately from planned work. Lean semantic laws do not justify a
formally verified implementation badge; physical Metal tests do not qualify
other GPUs. A CI badge must identify an active workflow, and a coverage claim
must identify its measured source revision, profile and backend scope. Do not
substitute local results for hosted CI status.

Language statistics describe tracked code. Use Linguist attributes only for
documented provenance: preserved third-party source is vendored, and generated
snapshots are generated. Keep authored tooling and runtime shaders visible even
when their languages differ from Rust and Lean. Removing a language from the
project requires replacing or retiring its maintained code, not concealing it
from the statistics. Preserve byte-exact corpus attributes and source hashes.

Release tags and notes must correspond to the version actually released and its
qualified scope. Historical archive tags are not releases. Link badges and the
repository homepage only to resources that exist and are accessible to their
intended audience; update version, license and toolchain claims together with
their source declarations.

Every release includes [CHANGELOG.md](CHANGELOG.md). Record notable user and
library changes under Unreleased as they land. Before release, review API,
language, CLI and output compatibility, choose the appropriate Semantic
Versioning increment, and move those entries under the version and release
date. Keep implementation progress and private measurement notes out of the
changelog; link maintained documentation when more detail is needed.

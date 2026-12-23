# Public API changes in 0.10.0

Each change to the 0.9.0 public API is listed here with the owner's acceptance.
The recorded 0.9.0 surface is in
[api-baseline-v0.9.0.md](../book/reference/observations/api-baseline-v0.9.0.md).

## Accepted

### `zetesis_cli::Options` and `zetesis_cli::RunError` are non-exhaustive

Accepted by Gregory Gelfond on 2026-12-11.

In 0.9.0 every field of `Options` is public and `RunError` is an exhaustive
enum, so each new command-line option or failure is a breaking change: callers
that build `Options` field by field, or match every `RunError` variant, stop
compiling. Both types are now `#[non_exhaustive]`. This breaks those callers
once; later options and failures are additive.

- Build `Options` by parsing arguments (`Options::try_parse_from`) and set
  the public fields afterwards.
- Match `RunError` with a wildcard arm.

The first addition under this rule is `-c`/`--const NAME=VALUE`
(`Options::constants`, `Options::constant_bindings`, `RunError::Constants`).

### `zetesis test corpus` is removed

Accepted by Gregory Gelfond on 2026-12-12, with the corpus runner
([corpus-runner.md](corpus-runner.md), section 8): 0.10.0 is a clean break
from 0.9.0, and no deprecation ships in 0.9.x.

The command compared each correctness program's displays with clingo's. The
corpus is now judged against each program's elenctic contract by
`zetesis-corpus test BATCH`, a developer tool that is not installed, and the
release build is checked against clingo's recorded complete answers by the
`correctness_answers` test. Removed from `zetesis_cli::testing`:

- `TestCommand::Corpus` and `CorpusOptions`;
- `Error::Corpus` and `Error::DurationOverflow`, which only the corpus
  command produced; the failure-document kinds `corpus_preparation` and
  `duration_overflow` go with them.

`zetesis_validation::corpus_comparison`, the `zetesis-validate` binary and
`scripts/validate.sh` are removed too; they are outside the four crates of
the recorded API, and are listed in [debt-removed.md](debt-removed.md).

### `SmallPolicy::amortize` and `SmallStatistics::deferred` are removed

Accepted by Gregory Gelfond on 2026-12-15.

In 0.9.0 the small leaf of `zetesis_ferraris` held its learned search back
while the time since the first region offered was below `amortize`
nanoseconds per walk node, and counted each such region in `deferred`. The
regions a walk visited then depended on machine speed and load. The learned
search is now admitted at the first region offered, and no decision of the
leaf reads a clock. Removed:

- `SmallPolicy::amortize`, with the `amortize` key of
  `ZETESIS_SMALL_REGIONS`;
- `SmallStatistics::deferred`.

Remove reads of `deferred` and settings of `amortize`. To hold the learned
search back, set `SmallPolicy::learn_after` (key `after`): it counts regions
offered to the learned search, not nanoseconds.

### The parallel region walk engages by work

Accepted by Gregory Gelfond on 2026-12-16.

In 0.9.0 a parallel region walk started its workers once it had run, in wall
time since it began, for the delay its `Engagement` selected, the caller's
time between pulls included, so where a walk engaged depended on the host's
speed and load. It now starts them once its coordinator's charged search
work reaches a threshold, and no clock decides when. A worker's subset
query under `QueryDivision::WhenIdle` is likewise published, while another
worker is idle, once its worker has charged one worker's share of that
threshold since the query's first narrowing, with no change of signature.
The entries below are the public changes this makes.

#### `Engagement::After(Duration)` is replaced by `Engagement::AfterWork(u64)`

`After(Duration)` selected a delay of wall time. It is removed;
`AfterWork(u64)` selects a threshold of the coordinator's charged search
work, and `AfterWork(0)` is `Immediate`. `AfterStartCost`, the default,
keeps its name and now means the search work the workers' start costs:
3,000 work per configured worker.

Replace `After(delay)` by `AfterWork(work)`. To carry a delay over, multiply
it by the coordinator's work rate, 159 work per µs at the median of
programs' rates on the reference host (the observation record "The
coordinator's work rate near engagement"); the rate differs by program,
and `scripts/engagement-rate.sh` measures it for each.

#### `Engagement::Never` is added

The walk never engages and stays on the calling thread. In 0.9.0,
`After(Duration::MAX)` expressed this through a deadline that overflowed.
Replace `After(Duration::MAX)` by `Never`. The variant is additive, since
`Engagement` is `#[non_exhaustive]`.

#### `RegionWorkerStatistics::engagement_delay` is replaced by `engagement_work`

`engagement_delay: Option<Duration>` reported the delay in force.
`engagement_work: Option<u64>` reports the threshold in force, in search
work; `None` still means a walk that never engages. Read `engagement_work`
in place of `engagement_delay`.

#### `RegionWalkEngagement::Unengaged` and `Engaged` gain `work`

Both states gain `work: u64`, the search work charged for the coordinator
as the search limit counts it: its steps in its pulls before engagement,
and its delivery of what it learned at the walk's end or at the handover.
The variants are not `#[non_exhaustive]`, so a
pattern that names every field of either one stops compiling: add `work`,
or `..`.

#### The solve command's engagement statistics

In `statistics.search.candidate_regions.workers` of the JSON output, and in
the `workers:` line of the human statistics, the key `engagement_delay_ns`,
a duration in nanoseconds, is replaced by `engagement_work`, a count of
search work: `null` in JSON and `never` in the human line for a walk that
never engages. Both forms gain `coordinator_work`, the work charged for
the coordinator as the search limit counts it, present in the unengaged
and engaged states and `null` outside them. A reader of statistics written
by 0.9.0 reads the older key, `engagement_delay_ns`, there. The `Parallel
regions` diagnostic now says that the workers start "once the walk has done
the work their start costs" in place of "once the walk outlasts their
start".

### The JSON document is schema 4

Accepted by Gregory Gelfond on 2026-12-16.

In 0.9.0 the solve command's JSON document is schema 3. Its statistics now
report the parallel region walk's `engagement_work` and `coordinator_work`
in place of `engagement_delay_ns` (see "The parallel region walk engages by
work"), so the document is schema 4, and
`zetesis_themelios::observation::json::RECORD_SCHEMA_VERSION` is 4. The
model records are unchanged from schema 2.

A reader that checks the number accepts 4 and reads its records as it reads
schema 3's. It reads the walk's engagement from `engagement_work` and
`coordinator_work` in a schema 4 document, and from `engagement_delay_ns` in
a schema 3 one. zetesis-validation's native reader reads schemas 1 to 4.

### `LearningLimits::conflict_work` is per attempt for `ConflictCore::Used`

Accepted by Gregory Gelfond on 2026-12-16.

In 0.9.0 every conflict capture of a tier of `zetesis_ferraris` drew on one
`conflict_work` over the tier's life. A `ConflictCore::Used` attempt borrowed
the whole remainder, so one or two attempts spent it and the tier refused
every later capture. Each `Used` attempt now receives the whole
`conflict_work`. No name, type or default changes, and `Full` and `Minimized`
attempts still share one `conflict_work` over the tier's life.

A caller that selects `Used` and sized `conflict_work` as a tier's whole
budget now bounds a tier's captures by `conflict_attempts` times
`conflict_work` visits. To keep the former total, divide `conflict_work` by
`conflict_attempts`. The caller's own work limit bounds the walk as before.

### `walk::Counting` and the counted visit are removed

Accepted by Gregory Gelfond on 2026-12-17.

In 0.9.0 every walk of `zetesis_algebra::walk` took a `Counting` policy. Under
`Counting::Unchanged` an open region below the root whose narrowing changed
nothing was not split but handed to the caller as `Visit::Counted`, for a flat
counter to enumerate its candidates; under `Counting::Never` every region was
split until decided. The only solver route that counted was the closure route,
removed in 0.7.0. Every solver walk since passes `Counting::Never`, under which
neither `Step::Counted` nor `Visit::Counted` occurs and `counted` stays zero.
The walk now splits every open region, as `Counting::Never` did, so no answer,
order or statistic of the solver changes. Removed:

- `Counting`, and its parameter of `Walk::new`, `Walk::with_state`,
  `Walk::with_entry` and `Walk::with_narrowed_root`;
- the `counting` and `root` parameters of `inspect`, now
  `inspect(entry, narrowing)`;
- `Step::Counted` and `Visit::Counted`;
- `RegionStatistics::counted`, which `splits_since` no longer subtracts.

Drop the constructors' `Counting` argument, `inspect`'s `counting` and `root`
arguments, the `Counted` match arms and reads of `counted`. `Visit` has one
variant, so `let Visit::Leaf(region, state) = visit;` binds a visit. A caller
that selected `Counting::Unchanged` no longer receives a region to count: the
walk narrows and splits it like any other open region and hands over, as a
`Visit::Leaf`, each fully decided region below it that the narrowing does not
refute. The narrowing therefore runs on every region below one that would have
been counted. Under the default branch order, with no atom preference and a
narrowing that defers no region, the leaves come in increasing binary order,
atom 0 the low bit.

### The search takes the names of record

Decided by Gregory Gelfond in
[ruling 0020](../rulings/0020-names-levels-and-the-literature.md), confirmed on
2026-12-19; the [table of names](names.md) gives each name's source and state.

The algebra's names for the object of the search become words of the theory.
Only names change, except that `Visit`, an enum of one variant, becomes a
struct. No answer, statistic, printed label or JSON key changes. `Debug` output
gives the new names, with the same field names: those of
`PartialInterpretation`, `Pending`, `Search` and `Candidate`, and of the
variants of `Step`, `Narrowing` and `RefinementOutcome`, wherever a value holds
one, and the type path that `zetesis_ferraris::Knowledge` prints for its
marker, such as `zetesis_algebra::family::AnswerSets`. Replace each old name by
the new one.

#### `region::Region` is `partial_interpretation::PartialInterpretation`

- The module `zetesis_algebra::region` is `zetesis_algebra::partial_interpretation`;
  `Entry` (now `Pending`, below) and `Narrowing` move with it.
- `Region` is `PartialInterpretation`, and `zetesis_ferraris` re-exports it as
  `PartialInterpretation` in place of `Region`. Every signature and field of the
  0.9.0 surface that names the type names the new one: the 18 items of
  `zetesis-ferraris` that take, return or hold a `Region` (among them
  `ClosedQuery::region`, `Narrower::narrow_known` and
  `RootPreparation::take_seeded_root`), `StableModels::begin_regional_pass` of
  `zetesis-stable`, and `ConstraintChecker::check_region` and
  `consequence_region` of `zetesis-themelios`.
- The constructors `all_open(n)`, `try_all_open` and `try_all_open_with` are
  `new(n)`, `try_new` and `try_new_with`.
- The assertions `hold(a)` and `cut(a)` are `assign(a, true)` and
  `assign(a, false)`. The result is the same: `false`, with nothing changed,
  when the atom has the opposite value or is out of range.
- The queries `decision`, `is_held`, `is_cut` and `is_open` are `value`,
  `is_true`, `is_false` and `is_undefined`.
- `split(a)` is `choose(a)`: it gives the same two refinements, the atom
  false and then true, and panics as before unless the atom is undefined.

The other methods keep their 0.9.0 names (`len`, `is_empty`, `highest_open`,
`held`, `open`, `decided`, `mask_words`, `open_word`, `open_in`,
`decided_since`, `snapshot_decided`, `decision_words`, `retained_bytes`): their
new names are proposed, open, or decided for a later change.

#### `walk::Walk` is `search::Search`

- The module `zetesis_algebra::walk` is `zetesis_algebra::search`; `Step`,
  `inspect`, `RegionStatistics`, `Visit` and the module `frontier` move with it,
  so `walk::frontier::Frontier` is `search::frontier::Frontier`. The field
  `RegionSearchStatistics::frontier` of `zetesis-stable` holds the same
  `frontier::Statistics` at its new path, and `RegionFrontierStatistics` still
  names it.
- `Walk` is `Search`, with the same constructors and methods.

#### `walk::Visit` is `search::Candidate`, a struct

`Visit` had one variant, `Visit::Leaf(region, state)`. It is now the tuple
struct `Candidate(region, state)`, with the same two fields and the same
derived traits; its `Debug` output names `Candidate` in place of `Leaf`.
Replace each pattern `Visit::Leaf(region, state)` by
`Candidate(region, state)`. The section on `Counting` binds a visit with
`let Visit::Leaf(region, state) = visit;`; that binding is now
`let Candidate(region, state) = candidate;`.

#### `SubjectStep` is `RefinementOutcome`

- `region::SubjectStep` is `partial_interpretation::RefinementOutcome`: it
  moves with its module and takes its new name. Its variants `Unchanged`,
  `Changed` and `Refuted` are `Unchanged`, `Refined` and `Inconsistent`, in
  that order; `narrowing` keeps its name and its result for each.
- The field `ArithmeticAttempt::result` of `zetesis-ferraris` is a
  `Result<RefinementOutcome, E>`.

#### `Entry` is `Pending`

- `region::Entry<S>` is `partial_interpretation::Pending<S>`: a partial
  interpretation that the search produced and has not yet processed, with the
  same fields, methods and trait implementations, `frontier::Payload` among
  them. The methods of `Search` that take or return one (`next`,
  `next_with_copy`, `surrender`, `with_entry`, `with_narrowed_root`) and
  `search::inspect` name the new type.

#### The variants of `Step`

- `search::Step::Refuted`, `Step::Leaf` and `Step::Split(a)` are
  `Step::Inconsistent`, `Step::Total` and `Step::Choose(a)`. `inspect` returns
  them in the same cases; the type keeps its name.

#### `Narrowing::Refuted` is `Narrowing::Inconsistent`

- The variant `Refuted` of `partial_interpretation::Narrowing`, which
  `zetesis_ferraris` re-exports, is `Inconsistent`, and
  `RefinementOutcome::narrowing` gives it for `RefinementOutcome::Inconsistent`.
  `Narrowing` and its variant `Fixed` keep their names.

#### `Class` is `Family`, with its two markers

- The sealed trait `zetesis_algebra::Class` and its markers
  `AnswerSetsSought` and `Countermodels` are `Family`, `AnswerSets` and
  `Counterexamples`, and their module `zetesis_algebra::class` is
  `zetesis_algebra::family`. `zetesis_ferraris::Knowledge` has the bound
  `Family` and the default `AnswerSets`, and `Narrower::frozen_knowledge`
  gives `Knowledge<Counterexamples>`. `LearningClass` keeps its name.

### Additive

- `zetesis_themelios::ConstantBindings` (`parse` under a source's
  `AdmissionOptions`, `merge`, `is_empty`) and `ConstantBindingError`
  (non-exhaustive).
- `ParsedSource::with_constants`, `ParsedSource::constants`,
  `SourceBundle::with_constants` and `SourceBundle::constants`.
- For the corpus runner: `zetesis_solve::query` (`Literal`, `Pattern`,
  `PatternNode`, `Part`, `Bindings`, `BindingLimits`, `QueryError`,
  `answer`, `bindings`) and `zetesis_solve::shown_family` (`ShownFamily`,
  `ShownLimits`, `ShownError`).
- `zetesis_themelios::SealedSources`, `SourceBundle::load_sealed`,
  `SourceBundle::constant_names`, `closed_value` and `ClosedTermError`,
  `ModelView::shown_values` and `FormulaFailure::is_resource_limit`.
- `zetesis_core::Value::preorder`, `Atom::shown_value` and
  `zetesis_algebra::Cancellation::until`.

## Candidates, not yet accepted

### Measurement switches of the solve command

Gregory Gelfond, 2026-12-11: consider removing these once 0.10.0 is feature
complete and meets its goals, since they serve measurement and will not be
needed afterwards. Until then they stay as they are.

- `--disable-learning`, `--disable-conflict-learning`,
  `--disable-bound-learning`
- `--learning-conflict-core`, `--learning-conflict-event-bytes`
- `--no-learning-attempt-scaling`
- `--residual-evidence-request`

`--oracle` and `--formula-joins` select execution routes rather than measurement
and are not in this list. Each removal needs the measurement it supports to have
another home, such as `zetesis-bench`, and its own acceptance.

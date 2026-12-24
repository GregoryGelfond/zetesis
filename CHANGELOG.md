# Changelog

Notable changes by release. Versions follow Semantic Versioning.

## Unreleased

### Added

- `-c NAME=VALUE`, or `--const NAME=VALUE`, gives a program constant a value,
  as clingo's `-c`: it replaces every `#const NAME` of the program and defines
  `NAME` when none does. Library callers use `ConstantBindings` with
  `ParsedSource::with_constants` or `SourceBundle::with_constants`.
- An aggregate equality whose elements read its variable is a test, and
  another body element binds the variable, wherever it is written: a rule
  such as `perfect(N) :- N = 1..n, N = #sum{ D : divides(D,N) }.` is
  admitted. It was refused as unsafe unless a positive atom bound the
  variable.
- `zetesis-bench measure FILE`, a developer tool, runs one TOML run file
  (`bench/panel.toml`): a corpus batch, its rounds and its systems, each a
  command with `{program}` for the case's program and a reader
  (`zetesis-json`, `clingo-json` or `none`). Each process runs in a private
  directory holding the case's files; its output is read with the system's
  exit statuses after the child is reaped, and one versioned JSON report
  (`zetesis-bench-report`, version 1) records every process and the identity
  of the host, the tool, each executable and each file. Each executable is
  sealed before the run and again when it ends; a system whose executable
  changed has its measurements unavailable. It replaces `zetesis-bench run`
  in a later version; see `docs/0.10.0/bench.md`.

### Compatibility and limits

- The minimum Rust version is 1.100, raised from 1.97. The repository pins
  1.100.1.
- `zetesis_cli::Options` and `zetesis_cli::RunError` are `#[non_exhaustive]`,
  a break accepted for 0.10.0 so that later options and failures are additive.
  Build `Options` with `Options::try_parse_from` and set its public fields
  afterwards; match `RunError` with a wildcard arm. See
  `docs/0.10.0/api-changes.md`.
- `zetesis test corpus` is removed; `zetesis-corpus test BATCH`, a
  developer tool, judges each corpus program's contract. Its types leave
  `zetesis_cli::testing`, a break accepted for 0.10.0; see
  `docs/0.10.0/api-changes.md`.
- `zetesis_algebra::walk::Counting` is removed, with `Step::Counted`,
  `Visit::Counted` and `RegionStatistics::counted`, a break accepted for
  0.10.0: no solver walk has counted a region since the closure route was
  removed in 0.7.0, and every walk splits each open region, so no answer
  changes. Drop the `Counting` argument of the `Walk` constructors and the
  `counting` and `root` arguments of `walk::inspect`; see
  `docs/0.10.0/api-changes.md`.
- `zetesis-bench measure` does not yet measure peak memory, judge contracts,
  pair a system with its reference or accept `claim = true`, and it does not
  check the route a zetesis document reports, which zetesis's JSON does not
  yet print; each process's report says so. It knows the executable that
  solved only when zetesis's document names it (`--stats`), and runs a
  system's version command on the executable its command launches.
- `zetesis-corpus check`, a developer tool, refuses a corpus whose batch
  `comprehensive` is absent or does not list every live id (ruling 0018,
  rule 10). A test of the corpus tool held this rule before.
- `-c n=f(n)` is refused as a cyclic definition; clingo 5.8.3 accepts it and
  expands the name once. An error in a bound value names no source location
  yet.
- `zetesis_stable::Engagement::After(Duration)` gives way to
  `Engagement::AfterWork(u64)` and `Engagement::Never`;
  `RegionWorkerStatistics::engagement_delay` to `engagement_work`, a count of
  search work; `RegionWalkEngagement::Unengaged` and `Engaged` gain the
  coordinator's `work`; and the statistics key `engagement_delay_ns` to
  `engagement_work`, beside a new `coordinator_work`. These breaks are
  accepted for 0.10.0; see `docs/0.10.0/api-changes.md`.
- The JSON document is schema 4. Its model records are unchanged from
  schema 2; its statistics report the parallel region walk's
  `engagement_work` and `coordinator_work` in place of
  `engagement_delay_ns`. zetesis-validation reads schemas 1 to 4, so
  documents of earlier executables can still be compared. The change is
  accepted for 0.10.0; see `docs/0.10.0/api-changes.md`.
- The algebra's search takes the names of record of ruling 0020. A break
  decided for 0.10.0; no answer or output changes. See
  `docs/0.10.0/api-changes.md`.
  - `zetesis_algebra::region::Region` is
    `zetesis_algebra::partial_interpretation::PartialInterpretation`, which
    `zetesis_ferraris` re-exports, with `new`, `try_new` and `try_new_with`
    for `all_open`, `try_all_open` and `try_all_open_with`, `assign(a, true)`
    and `assign(a, false)` for `hold(a)` and `cut(a)`, and `value`,
    `is_true`, `is_false` and `is_undefined` for `decision`, `is_held`,
    `is_cut` and `is_open`, and `choose` for `split`.
  - `zetesis_algebra::walk::Walk` is `zetesis_algebra::search::Search`, the
    module with it.
  - `Visit`, an enum of one variant, is the struct `search::Candidate` of the
    same two fields.
  - `SubjectStep` is `RefinementOutcome`, with `Refined` and `Inconsistent`
    for `Changed` and `Refuted`.
  - `region::Entry` is `partial_interpretation::Pending`.
  - The variants `Refuted`, `Leaf` and `Split` of `search::Step` are
    `Inconsistent`, `Total` and `Choose`.
  - `region::Narrowing::Refuted` is
    `partial_interpretation::Narrowing::Inconsistent`.
  - The sealed trait `zetesis_algebra::Class` is `Family`, and its markers
    `AnswerSetsSought` and `Countermodels` are `AnswerSets` and
    `Counterexamples`; the module `class` is `family`.

### Fixed

- At one worker thread, the number of candidate regions a walk visits no
  longer depends on machine speed or load: elapsed time no longer holds
  back the size-specialized learned search, or the root probe that may
  follow a search that spends its allowance. The learned search reads the
  first region offered to it that its other conditions admit. Under
  steering, a probe follows a spent search unless the learned search's
  yield is at or above `SmallPolicy::steer_yield` (under a yield gate the
  yield starts at 100 percent), the walk is steering toward a completion
  found, or a remembered completion lies in the region. A search that
  stops for an idle parallel peer is not followed by a probe, and
  `SmallStatistics::yielded`, not `learned_exhausted`, counts it.
  `SmallPolicy::amortize`, its `amortize` key in `ZETESIS_SMALL_REGIONS`,
  and `SmallStatistics::deferred` are removed.
- At several workers, where a parallel region walk starts its workers no
  longer depends on machine speed or load: the walk starts them once its
  coordinator's charged search work reaches a threshold, 3,000 work per
  configured worker by default, in place of a delay of wall time. The
  caller's time between pulls no longer counts. The coordinator's subset
  query is published for the workers once that work reaches the threshold,
  checked before each narrowing, and a worker's once the worker has charged
  3,000 work since the query's first narrowing while another worker is idle,
  in place of 20 µs.
- An interrupted optimization run now prints its incumbent model.
- Used conflict capture no longer starves. Each attempt receives the whole
  `LearningLimits::conflict_work` for its own visits; before, it drew on the
  tier's lifetime remainder, which one or two replays of a theory spent, and
  the tier then refused every later capture. The tier's `conflict_attempts`
  bound Used over its life. Full and Minimized still share the remainder.
- A remainder by the least 32-bit integer finds its multiples:
  `p(X,Y) :- X=-1..1, Y=-2147483647-1..-2147483647-1, X\Y=0.` derived
  nothing, and derives `p(0,-2147483648)`.
- A rule that binds variables by ranges and relates them by arithmetic
  equalities no longer derives instances outside a variable's range, or
  loses instances. `p(X,Y,Z) :- X=1..2, Y=1..2, Z=0..2, X+Y=Z.` derived
  `p(1,2,3)` and `p(2,2,4)` beside `p(1,1,2)`. Sums, products and quotients
  erred alike, also under a range bounded by another variable, as
  `Z=3..X+3`, and so did absolute values under such a range. Equalities
  that determine each other's variables, as `X+Y=Z, Z+Y=X`, derived
  nothing. Renaming the variables or exchanging the sides of an equality
  could change the answer (ruling 0019, rule 4); it no longer does. In
  `zetesis_algebra`, `Schedule::Generating` keeps a value that a sum,
  product, quotient, remainder or absolute value produces for a slot only
  where it lies in every domain declared for the slot, so where the domains
  bind every slot, each through a range, a fact column or a dependent range
  bounded by a slot so bound, it retains the rows of `Schedule::FilterOnly`.
  A remainder test by `-1` accepts every row under both schedules,
  `i32::MIN` included.
  A fact column with a repeated value gives a row once for each occurrence,
  whichever domain binds the slot; before, a row was retained once where a
  range bound the slot, and where a test produced the slot the number of
  copies depended on an estimate of the work.
  Under both schedules a slot takes only values that lie in every domain
  declared for it; before, each used one of them.
  `EnumerationStats::integer_comparisons` also counts the membership tests
  of domains that bind no slot, and each such test is charged one unit of
  work, so a rule of this kind can meet a work limit sooner.
- A remainder by `-1` is 0 for every dividend, `-2147483648` included, as
  clingo gives it: only the quotient of `-2147483648` by `-1` overflows, and
  a remainder does not ask for it. `d(-2147483647-1). p(X\(-1)) :- d(X).`,
  `p((-2147483647-1)\(-1)).` and `#const c=(-2147483647-1)\(-1). p(c).`
  derive `p(0)`, where they were refused for overflow; `p(X/(-1))` there and
  `p((-2147483647-1)/(-1)).` are still refused.
- `<`, `<=`, `>` and `>=` between two variables compare values in term order
  in a rule whose body reads the rule's own predicate and otherwise holds
  only positive atoms with variable arguments. Support completion could
  compare them in the order the catalog stores values, which can differ from
  term order when neither value is a number, `#inf` or `#sup`: it held
  `a < "a"` and `(1,2) < f(1,2)` false, and `f(1,2) < g(1)` true.
  `edge(a,b). edge(b,"s"). reach(X,Y) :- edge(X,Y).
  reach(X,Z) :- reach(X,Y), edge(Y,Z), X < Z.` lost `reach(a,"s")`. With
  `edge("s",b). edge(b,a).` instead, the default grounder's answer set held
  `reach("s",a)`, which `"s" < a` excludes, and the eager and lazy grounders
  refused a program that reads that atom. Release 0.9.0 has this defect.
  Each such comparison is charged one unit of work for each step of the
  term-order comparison, as the row-at-a-time join charges it, so a rule of
  this kind can meet a work limit sooner.
- A fact block's finish is bounded by its own byte limit, records its
  peak, and states a refusal in the owner's bytes.
  `AtomAppender::finish_facts_with` gives back the room of rows found
  rather than published. It shrank the store's buffers under the bound
  that the last import had set, not under its own `limits`: near the byte
  limit it refused a finish that fits, it could accept one that does not,
  and it stated a refusal in the store's own numbers, as
  `Failure::Catalog(Error::Storage { .. })`. It now shrinks them as an
  import grows them, under its `limits` less the owner's bytes outside the
  store. It admits each buffer it shrinks, the discovery positions first,
  with its old and new capacity before the buffer shrinks, where it checked
  the store's buffers only after their shrink and the positions not at all,
  and it records the greatest sum in the owner's peak
  (`storage_peak_bytes`), which left it out. It refuses with
  `Failure::Bytes`. An owner already beyond its `limits` is refused before
  anything shrinks, with its own bytes as `required`, also when there is
  nothing to give back; such a finish could succeed before. Otherwise
  `required` is the owner's bytes with the new buffer beside the old: a
  refused shrink has not started, and the buffers shrunk before it have
  given back their room. Support completion ends each fact block this
  way. It reports such a refusal as the support byte limit
  (`FormulaLimits::max_support_bytes`, resource `SupportBytes`, which the
  command line sets to a quarter of `--memory`) in place of canonical atom
  storage, and the support peak it records after a block
  (`GroundingWork::support_peak_bytes`) now counts the owner's bytes
  during the finish. A finish that succeeds charges the same work as
  before the fix, and leaves the same bytes. Release 0.9.0 has this
  defect.

## 0.9.0 — 2026-11-30

Zetesis 0.9.0 improves finite grounding, joins and candidate search, repairs
resource accounting and publication boundaries, and adds optional Used conflict
explanations. Full conflict cores remain the default. Complete answer families,
optimal ties and reduct-defined membership retain their contracts. The separate
experimental root-search policy is excluded.

### Compatibility and limits

- Rust callers must account for the added `ConflictCore` and storage-refusal
  variants, changed metered narrowing interfaces, and the additive grounding
  statistics field described below. Exhaustive matches and struct literals may
  need changes.
- More complete work and capacity accounting can refuse at a tighter prefix
  under an unchanged limit. Named storage observations are not process RSS;
  cooperative deadlines are not hard wall-clock limits.
- Optional Used explanations require an explicit event allowance. They are
  available for original classical contradictions; their measured capture
  improvements do not select them as the default.
- The learned search retains time-based engagement, so even single-worker
  search work can vary between runs. See the source-specific
  [CPU comparison record](docs/book/reference/cpu-0.9.0-release.md) for measurements and
  their limits.

### Changed

- Minimized conflict and bound capture accounts for decision discovery, fresh
  probes and retention under the same caller meter and the source's existing
  lifetime work allowance. Source exhaustion declines the optional capture;
  typed global failures preserve their work prefix. Temporary byte receipts
  include reported constructor requirements and observed capacities, without
  adding a Minimized byte ceiling. Full remains the default.
- Source join caches, planning and emission buffers now use the existing source
  allowance for named headers, retained capacities and replacement overlap.
  Rank construction, direct writes and reservation admission use the same work
  account. Leases follow cached loans and transferred binding columns. This
  covers source-owned storage, not opaque algebra operator internals or RSS;
  exact receipts and tight-limit stopping points change under unchanged limits.
- The additive `Meter::within` operation bounds an optional operation on the
  same performed-work receipt and retains typed caller failures. Scope metadata
  enlarges the shared Meter owner even outside Minimized; other core modes keep
  their policies but also carry that layout cost. See the
  [work and cancellation contract](docs/book/rust/outcomes.md#cancellation-and-deadlines).
- Learned-search timing counts nested root solver calls once. The reported
  duration covers learned narrowing and root solving, excluding root guard
  staging, completion publication and feedback; search scheduling is unchanged.
- Grounding attribution exposes `support_key_insertion_work`, the already
  charged head-key insertion tariff, as a nested subset of join work. The
  library, human output and schema-1 grounding JSON share the field; older
  records omit it. No existing work total, admission limit or counter changes.
- Term-order interning uses a shared bounded `intern::Storage` owner for native
  capacities and live generation remaps. `ContentInterner::in_storage` exposes
  that owner, and `Refusal::Storage` reports its byte boundary; exhaustive
  callers must handle the new variant. Ordered head-key publication retains
  parallel row/key production, then interns in coordinator order within the
  source's existing publication allowance. Successful allocation capacities
  and replacement overlap remain observable after a later refusal. These
  receipts are not RSS. Controlled catalog ordering and head-key freezing now
  admit native work before execution and retain performed prefixes on typed
  refusal. The additive `intern::Control`, `ControlledFailure`, controlled
  interner methods and `AtomRegistry::commit_controlled_with` separate work
  admission from uncharged cancellation observations. Pooled sorting reserves
  a conservative comparison ceiling and settles actual joined work; controlled
  publication stages replacement tables before a fixed commit. Those choices
  can refuse earlier under unchanged limits. Head-key insertion retains its
  prepaid fixed per-key tariff; raw APIs retain their documented control scope.
- Specialized original-region narrowing uses the existing work account for
  encoding, enumeration and learned-search visits. `narrow_small` now takes
  `RegionLimits` and returns a `Metered` outcome; `narrow_small_reserved` borrows
  the caller's meter and preserves typed refusals. Refutation notices and
  `small_defers`/`small_guide` also take cancellation and the meter and return
  their charged prefix. Completion copies, root probes and enabled learning
  refinements use this account too. Exact work totals and tight-limit stopping
  points change; local conflict/probe allowances remain distinct from global
  work exhaustion. Owned leaf capacities are included in scratch retention.
- Workspace development and test builds use line-table debug information,
  retaining source backtraces without embedding full variable/type information
  in executables. Debug assertions, overflow checks and validation size limits
  are unchanged; full debug information remains an explicit local option.
- The parallel numeric-objective scan reads each weight in place instead of
  through an owned term key, so its workers no longer contend on one shared
  reference count. Grounding `#minimize{1@0,X,Y:d(X),e(Y)}` over 2,048 × 2,048
  bindings falls from about 0.58 s to about 0.12 s with fourteen workers. A
  grounding batch's first task runs on the coordinator, and a one-task batch
  never enters the worker pool.
- Parallel candidate workers no longer write a shared statistics counter that
  a region leaves unchanged: a zero delta adds nothing and a maximum already
  reached is not raised again. Each such write took the counter's cache line
  from every other worker. The change alters no count; counts that depend on
  the parallel schedule vary between runs as before.
- Objective scoring tries the newest contribution key before searching the
  sorted keys and reads the control flags through a retained poll view.
  Scoring 4,194,304 bindings of `#minimize{1@0,X,Y:d(X),e(Y)}` falls from
  about 2.9 s to about 0.6 s; cancellation is still observed at every tick.
- Candidate search keeps the knowledge of only the newest 64 pending regions
  per worker; older pending regions recompute it when visited. Peak memory
  no longer grows with search depth times workers: on a 1,000-node coloring
  with 14 threads it falls from about 1.3 GB to about 0.3 GB.
- Join ordering defers an independent generator while a remaining connected
  generator binds one of its variables, instead of first joining it with the
  whole prefix because it decides a comparison. Arithmetic joins such as
  `a(C,P) :- edge(C,P), val(C,X), val(P,Y), X > Y + K.` no longer enumerate the
  product of the two value relations. The set of complete bindings is unchanged.
- Source preparation can execute eligible join rows in a source-owned CPU pool,
  retaining ordered canonical construction, provenance and complete enumeration.
  It honors the caller's host-thread cap: the coordinator participates and the
  pool has at most one fewer worker than requested; one requested thread uses
  serial grounding without a worker pool. Logical task partitioning and charged
  receipts are independent of this worker cap. Task allowances and retained
  result storage are accounted before publication; partitioned limits can refuse
  earlier.
- Reuse source comparisons already established by selected rows, complete
  immutable producer rows during cyclic activity refinement, and successful
  absence checks for objective scopes. Replayed rows still read current activity;
  no prior truth or reduct-membership result is cached. Removing duplicate work
  also changes its associated resource and cancellation boundaries. See the
  [source execution contract](docs/book/architecture/source-pipeline.md#ordered-row-execution-and-current-activity-reuse).

### Added

- `zetesis_algebra::operators::Atoms::contains_with` admits each binary-search
  key comparison through a fallible caller callback before comparing. Ordinary
  `contains` delegates to it with an infallible callback and keeps its existing
  result and signature. The borrowed set is unchanged on every exit; empty sets
  and wrong-width keys require no comparisons.

- Optional `ConflictCore::Used` captures original input decisions supporting a
  fresh classical contradiction, using the existing learned-row ledger. It
  requires explicit `conflict_event_bytes`; zero disables capture. The library,
  native measurement controls and benchmark protocol carry that choice. Used
  uses no bound, frozen or producer-support premises and shares actual work
  with the caller's meter. Optional capture refusal preserves the original
  refutation; global failures retain their prefix. `Off` skips new conflict and
  objective-bound rows. Full remains the default, and Minimized retains its
  existing probes; complete enumeration and reduct membership are unchanged.
  Used makes no attempt for a region whose refuting narrowing had already
  reached its classical fixed point. A fact the logged replay cannot explain
  within the row width stays unexplained while the replay goes on; only the
  contradiction's own cone must be complete.

- The tight-program certificate admits head disjunctions of distinct atoms
  (head-cycle-free by tightness) through their shift: a head atom is supported
  only while its body holds and no other atom of the head is present. Tight
  disjunctive programs then decide membership by original satisfaction and
  support instead of a general reduct query, with complete enumeration and
  optimum ties unchanged. The device route still uses general propagation for
  such plans. Lean proves the shifted-support sufficiency
  (`ShiftedSupport.ranked_support_stable`).
- The maintained benchmark corpus adds 13 of 14 reconstructed Vaelii-shaped
  Datalog workloads (`examples/vaelii-reconstructed`), labeled as
  reconstructions, and 9 exact Vaelii test programs transcribed from
  Vaelii's own ASP tests (`examples/vaelii-exact`), for 117 cases in all.
  The exact programs too slow for the corpus timeout (a 90-vertex weighted
  cover and 13-pigeon pigeonhole) and the reconstructed `sg1k`, whose answer
  exceeds the corpus capture limit, stay in the separate
  `examples/vaelii-slow` supplement.
- Direct source evaluation admits stratified recursion: recursive
  Datalog-shaped closures, joins and arithmetic filters, including recursion
  that negates completed lower strata and negation over their completed
  relations from later strata, are evaluated from completed support without
  formula construction, as are assignment aggregates over completed lower
  relations, such as `N = #count{ Y : e(X,Y) }`. Recursion through default
  negation or aggregates keeps the ordinary grounding door. See
  [direct evaluation of stratified recursion](docs/book/architecture/source-pipeline.md#direct-evaluation-of-stratified-recursion).
- `GpuFormulaOracle::from_source_with_kernel` accepts explicit kernel options
  while preserving the supplied device source and context. Existing default
  primitive constructors retain Dense propagation. The current development solve
  experiment requests ChangedDependencies when no formula profile is supplied;
  supplied profiles remain exact. Ordinary statistics remain available, while
  private device-mode diagnostics are omitted. This is an explicit experimental
  policy, not a release-default selection or a general GPU performance claim.

### Fixed

- Source residual filters charge each candidate visit and executed test,
  including rows later rejected. Ordered term comparisons and negative-table
  membership forward their existing comparison tariffs and cancellation through
  the same source account. A typed refusal retains the performed prefix and
  discards partial private rows. Complete bindings, retained row order and
  limits are unchanged; work receipts and tight-limit stopping points change.
- Constant rule heads retain their successful join witnesses when no head rank
  lanes remain, including the automatic dependency-grounding route.
- Reused leaf scratch clears learned cores and guards when its theory changes.
  Work and control refusal cannot publish a partial packed refutation; interrupted
  mutable solver, enumeration and steering state is discarded before retry.
  Shared completion publication and adoption commit only after complete copies;
  a complete hint surviving a later refusal remains traversal guidance alone.

- Full conflict and objective-bound learning checks its condition limit through
  packed decisions before allocating literal storage. Discovery and copying
  consume the source's existing work allowance; interrupted and declined
  captures retain their observed allocation peak.
- Columnar equality joins charge matching rows before retaining them, allowing
  a work refusal to stop a large matching product without first staging every
  pair. Complete bindings and successful work totals are unchanged.
- Ordered grounding retries partition refusals even when successful tasks lie
  between them. Successful results are retained once, all performed work is
  settled, and the first logical failure still stops later retries.
- Source equality joins retain the sorting and uniqueness work performed by
  their atom-set conversions. Work exhaustion and cancellation propagate through
  positive joins and negative filters instead of becoming optional declines.
  Already ordered rows combine ordering and duplicate removal in one comparison
  pass. Unordered rows retain the discovery work before charged sorting, so
  exact work receipts and tight-limit refusal points reflect the selected path.

## 0.8.0 — 2026-11-15

Zetesis 0.8.0 reduces repeated grounding, support and candidate-checking work,
and improves arithmetic and conditional-literal handling. Programs with settled
predicates and recursive aggregate assignments can build smaller theories or
finish grounding where earlier versions did not. Search retains the shared
region algebra and reduct-defined answer-set membership.

The release also improves aggregate-family and join reuse, objective-bound
preparation, support scheduling, split ranking and large answer enumeration.
`zetesis-bench` accepts typed workload manifests through its existing comparison
engine. GPU accounting now charges shared aggregate reductions once per row;
this does not introduce a new device search mode.

### Compatibility and limits

- Some previously incorrect answer families change: conditional literals with
  undefined consequents and comparison chains now follow their corrected
  grounding semantics. Some formerly refused arithmetic families are admitted;
  some unsafe or overflowing cases are correctly refused. Details and examples
  below identify these changes.
- Substituted instances that divide by zero are omitted with a warning. Closed
  undefined terms and zero divisors in `#show` retain their documented refusal
  behavior. Overflow, invalid exponents and noninteger arithmetic still refuse.
  The stages validated for a negation-excluded instance remain as documented.
- Rust callers must review the changed split-ranking signatures, added
  preparation statistics and projected-objective interfaces, including
  `ObjectiveProjectionAttempt`, `ObjectiveProjectionReceipt` and
  `ExecutionObservation::ObjectiveProjectionUnavailable`. Exhaustive matches
  and struct literals may need changes. The typed workload manifest is an
  additional input schema; existing bundle manifests remain supported.
- Exact work receipts and tight-limit refusal points change with the operations
  and storage actually used. Optional preparation may decline; ordinary exact
  solving remains available where its own limits permit. Reserving half of the
  available storage for narrowing tables does not guarantee that later required
  allocations fit. Complete answer families and all optimal ties remain required.

### Added

- `zetesis-bench run --workloads` accepts typed selections of authored, corpus
  and generated workloads, including bounded amendments. These selections use
  the existing benchmark engine and complete answer-family checks. Reports
  retain the selection manifest's provenance; existing bundle manifests remain
  supported.

### Changed

- Writing an answer reads only the atoms it shows. A model view found an
  answer's shown atoms by testing every atom of the model against the `#show`
  selection, and a human record is written twice, once to measure it and once
  to fill it. A model keeps its atoms in order of signed predicate and a
  selection keeps its signatures in the same order, so the atoms of each shown
  signature are one run of the model, which two binary searches find. A view
  reads them that way when the searches compare fewer atoms than the model
  holds, and tests every atom otherwise. The atoms shown and their order do
  not change. An enumeration of 24,412 answer sets that each show 14 of 1,330
  atoms retires 54.7 G instructions where it retired 64.2 G; a program that
  shows most of what it holds, or has few answers, gains nothing.
- The frozen-positive certificate declines at once where it declined for the
  candidate before. It decides a candidate by the least consequences of its
  frozen reduct and needs every live rule to have one live head. A candidate
  with two true head atoms in one rule declined it only after every node of
  the theory had been classified, and the general check then decided; most
  candidates of a disjunctive program are of that kind. An attempt now
  remembers the rule at which it declined for two live heads, and the next
  one tests that rule first. No verdict changes: a decline is the absence of
  the certificate. The enumeration above retires 46.9 G instructions where
  the first entry left 54.7 G, and the same instance with its facts given
  directly 8.6 G where it retired 9.9 G.
- A support round visits the rules it can affect. Where a program has no
  whole-program producer plan, which is every program with a choice, a
  negation, an aggregate or an objective, each round of support completion
  visited every rule. An ordinary rule is now visited in the first round and
  afterwards only in a round that follows the publication of a new row of
  one of its positive body predicates: its delta variants join new rows
  alone, so any other visit had no variant and derived nothing. Rules with
  aggregates, conditional literals or projections are still visited in every
  round, where their registration decides whether they are traversed. An
  ordinary rule that waits for the atoms it negates is visited like any
  other, without a variant, until the schedule traverses it. A
  program that grows for many rounds pays in each round for the rules that
  round can affect: a transitive closure of 200 rounds beside 2,000 unrelated
  rules grounds in 192 ms where it took 347 ms, and twenty recursive strata
  chained by negation beside 5,000 rules, which the decided negations had
  slowed from 314 ms to 2,289 ms, ground in 252 ms. No support, theory or
  answer changes. `support_producer_visits` is lower, and reported
  production and wake work change with it; `support_deferred_visits` is
  lower for a rule that waits through rounds in which nothing it reads
  grows. Preparing the reverse postings and active set adds admitted work and
  storage, so exact tight-limit refusals can change even though the completed
  support and answer families do not.
- Ordering a model's atoms costs less when they are already in order. The
  order of an answer's atoms is prepared by a stable merge sort over the
  whole atom catalog, which compared half the atoms in every pass whatever
  their order. Two runs whose last and first atoms are already in order are
  now copied without comparing their cells, so a catalog in semantic order
  costs fewer comparisons than it has atoms. The source-evaluation route
  publishes its atoms nearly in that order: for a program of 160,000 atoms
  the solving stage, which is this preparation, fell from 81 ms to 15 ms.
  The order is unchanged, and so is every answer; `model_construction` work
  is lower. Atom lookup preparation uses the same sort.
- Grounding shares complete aggregate value families, term coordinates and tuple
  discovery between compatible consumers. Reusable join-plan keys retain only
  the inputs their planner inspects.
- Aggregate and factored-component joins reuse numeric range indexes. Eligible
  pairwise exclusions become guarded native cardinality constraints with their
  original source provenance.
- Original-root arithmetic preparation can combine certified mandatory groups
  and exclusions to narrow candidate domains. Statistics distinguish its
  preparation, copying, closure and published results.
- Optional objective bounds use certified choice groups to account for
  increasing minimum costs, preserving lexicographic priorities and all optimal
  ties.
- Frozen-reduct preparation reuses completed probe results within the same query
  and skips preparation for decided roots and ranking for unused splits.
- Grounding selects the row of a completely bound flat pattern among a short
  posting's candidates by comparing the equality identifiers its probe already
  resolved, instead of the ordered point lookup by term comparison. Longer
  postings keep that lookup; both select the same row
  (`ColumnRelations.accepts_exact`). Reported grounding work counts the
  comparisons performed, so it changes where this selection applies.
- Grounding reads the atoms a program derives from its facts alone as true.
  A predicate is certain when every rule deriving it has one ordinary head over
  positive atoms of certain predicates and comparisons; its supported atoms
  hold in every answer set, so a positive occurrence in a body, or in the
  condition of a choice element or conditional disjunct, is emitted as true,
  as an explicit fact's already was (`CertainAtoms.derived_stable`). An
  aggregate assignment over such atoms, in a constraint or in a rule whose
  predicates all precede its head in dependency order, takes one value and
  supports that value alone instead of every value from none to all: a rank
  `r(C,R) :- c(C), R = #count{D : c(D), D <= C}` over `n` facts supports `n`
  atoms where it supported about `n * n / 2`. An objective's assignment still
  substitutes every value. No admitted program's answer sets change. See
  [certain predicates](docs/book/architecture/grounding.md#certain-predicates).
  Observable effects other than time:
  - Arithmetic is evaluated only at the values such an assignment can still
    take: one when every tuple is required, fewer than before when some are.
    That holds for the assignment's own rule and for whatever reads its head,
    directly or through other rules: a rule, a constraint, a choice body, an
    aggregate element or a weak constraint. A family that overflowed only at
    values that could not occur is admitted. A family that divides by zero at
    each of the remaining values contributes no instance and keeps its
    warning, by the zero-divisor entry below:
    `c(1..3). n(N) :- N = #count{D : c(D)}. z(X) :- n(N), X = 6/(N-3).`
    answers without an atom of `z`, as does `X = 60/((N-3)*(N-4)*(N-5))` over
    a count that can be 3, 4 or 5.
  - A warning that only an unrealized value raised is no longer given.
  - The atoms and nodes a theory reports change, as do the objective
    priorities it retains: a priority only an unrealized value would open is
    no longer reported with cost zero.
  - Reported grounding work changes by the analysis, one predicate lookup for
    each atom a body names that is no explicit fact, one unit for each atom
    in the check below, and one unit for each tuple of an assignment family.
  - Before a theory is published, emission checks that every atom it read as
    true is derived by unconditional ordinary roots, and refuses with the
    source-activity failure otherwise.
- Grounding decides a default negation over what the program has settled. A
  default negation at the top level of a rule's body, over a flat atom of a
  certain predicate in an earlier dependency component, is read while
  grounding: it is false where the atom is supported and true otherwise. A
  rule with a head that negates an atom of a certain predicate waits until
  the components of the atoms it negates are complete, a row under which such
  a negation is false derives no head, and a
  rule whose other literals are definite keeps its head predicate certain. The
  certain predicates therefore include what a program's flat rules and plain
  assignments derive through stratified negation, no longer only the part
  without negation. When the theory is emitted, the body of a
  rule with a head also reads `not a` as true for an atom `a` outside the
  completed support, which no rule can derive
  (`DecidedNegation.absent_stable`), and drops the instance where `a` is a
  fact or a supported atom of a certain predicate; a constraint's body drops
  its instance in the second case only. A program whose rules negate only
  settled predicates is emitted as its facts and the roots that derive them.
  No admitted program's answer sets change. See
  [certain predicates](docs/book/architecture/grounding.md#certain-predicates).
  Observable effects other than time:
  - **Programs that were refused are admitted.** Arithmetic downstream of a
    rule that a decided negation leaves without instances is not reached:
    `blocked. d(2147483647). h(X) :- d(X), not blocked. k(X+1) :- h(X).` was
    refused for the overflow in the rule of `k` and now answers with its two
    facts, as clingo does. A recursion that a decided negation stops ends:
    `stop. p(0). p(X+1) :- p(X), not stop.` did not finish, and was refused
    where a ceiling on support rounds is set; it now answers `{stop, p(0)}`,
    and
    `stop. {p(N)} :- N = #count{V : p(V)}, not stop.` answers `{stop}`. An
    aggregate assignment over a predicate that a decided negation keeps
    certain takes its exact value, with the effects the entry on certain
    predicates describes:
    `c(1). d(5). r(X,Y) :- c(X), d(Y), not u(Y). k(X,M) :- c(X), N = #min{Y : r(X,Y)}, M = N+1, not z.`
    was refused for the arithmetic on an empty minimum and now answers with
    `k(1,6)`. Of the instance a decided negation excludes, the body and an
    ordinary or disjunctive head are still validated as written: an overflow
    there refuses. The elements of a choice, of a head aggregate and of a
    conditional disjunct are a later stage, which an excluded instance does
    not start: `blocked. d(2147483647). {h(X+1)} :- d(X), not blocked.` was
    refused for the overflow and is admitted. A zero divisor anywhere in the
    excluded instance keeps its warning.
  - A warning that only an instance downstream of such a rule raised is no
    longer given.
  - The atoms and nodes a theory reports change: an atom that only decided
    negations read is no atom of the theory, and the direct evaluation of an
    acyclic normal source publishes no atom for a row such a negation
    excludes.
  - Support completion's visits change. A rule waiting for the atoms it
    negates is counted in `support_deferred_visits` until the round of its
    first traversal, and that traversal in `support_rich_traversals`. A rule
    with an assignment aggregate that waits this way is traversed one round
    after the component it negates is complete, so such a program can take a
    round more for each stratum of them; an ordinary rule is traversed in the
    round the component is complete. An ordinary rule none of whose negated
    atoms has a certain predicate does not wait. A stratum that reads itself
    is complete only in a round in which it gains nothing, so recursive
    strata chained by negation follow one another and their rounds add up,
    where they overlapped while the negation was ignored: twenty such strata
    of forty rounds each take about 820 rounds where they took 43.
    Reported grounding work changes by the analysis and by one support lookup
    for each decided negation of each complete row.
- An instance that divides by zero is always omitted, with a warning. A
  rule, constraint, choice element, aggregate element or objective element
  whose every instance divides by zero was refused as an entirely undefined
  family. It now contributes no instance and its statement warns, as it
  already did when the family also held a defined instance; clingo omits the
  same instances with an informational message. Overflow, arithmetic on a
  value that is no number and an invalid exponent still refuse. So does an
  undefined closed term such as `p(1/0).`, which is checked as written before
  any substitution exists and which clingo drops, and a zero divisor in a
  `#show` term or its condition, which stays an observation refusal where
  clingo leaves the shown tuple out. See
  [numeric boundaries](docs/book/reference/language.md#numeric-boundaries-and-refusal-meaning).
  - Programs refused for an entirely undefined family are now admitted.
  - **The answer sets of some admitted programs change.** A conditional
    literal keeps one instance for each binding of its condition, so a
    consequent that divides by zero cannot be left out. It was: the
    implication of a body conditional, or the disjunct of a head conditional,
    disappeared for that binding. A body consequent with no defined
    alternative is now false under its condition, and such a head is true
    under it, as clingo grounds `#false : condition` and `#true : condition`.
    `d(0;1). q(1). p :- q(1/X) : d(X).` derived `p` and no longer does;
    `d(0;1). p(1/X) : d(X).` derived `p(1)` and no longer does. The earlier
    answers disagreed with clingo. The alternatives of a pooled head are read
    together under one binding: `{d(0)}. p(1/X;2) : d(X).` keeps `p(2)`, and
    the head is true only where no alternative is defined. A value that the
    condition binds by an interval is a binding of its own:
    `{d(1)}. p(2/Y) : d(X), Y = 0..X.` has the answer set `{d(1)}`.
  - A comparison consequent is read only under a binding whose condition
    holds. It was evaluated beside every binding no comparison excluded, so
    under a binding that failed another part of its condition, or whose
    condition divided by zero, a zero divisor in it warned and an overflow
    in it refused:
    `d(0;1). p :- 1/X=1 : d(X), (X,1)!=(0,1).` no longer warns.
  - **So do those of admitted programs with a comparison chain** that holds
    a link dividing by zero beside a link that is defined and false. The
    links are separate comparisons, as clingo grounds them, so the false link
    decides the chain; the chain was read as one literal and its instance
    omitted. `d(0;3). p(X) :- d(X), not 2<X<6/X.` now derives `p(0)` as well
    as `p(3)`, and `d(0;1). 1<=X<=5/X :- d(X).` has no answer set where it
    had one. A chain with no false link is undefined where a link divides by
    zero, as before, and a fatal failure in any link still refuses. A chain
    with an interval among its terms is read the same way under each value
    of the interval: `d(0;1). p(X) :- d(X), not 3<2<(1..2)/X.` derives `p(0)`
    and `p(1)`.
  - A comparison with an interval reads its terms as written, and no longer
    through a generated value for each. Two things follow. It bounds an
    unresolved variable through the interval where its terms are
    integer-affine in the interval's value, and no longer through a term
    that is not: `p(X) :- 0 < X < (1..3).` was refused as unsafe and has
    the answer set `{p(1), p(2)}`, as in clingo, while
    `p(X) :- 0 <= X <= (1..4)/2 <= 3.` and
    `p(X) :- 0 <= X+0 = (2..4)/2 <= 3.` were admitted and are refused as
    unsafe; clingo refuses the first and admits the second. And under a row
    where the interval is empty, a fatal failure in another term of the
    comparison, where the row and the values generated before the interval
    determine that term, refuses on whichever side of the interval the term
    stands: `d(0). p :- d(X), (3..1) > X+2147483647+1.` was admitted and is
    refused, as `d(0). p :- d(X), X+2147483647+1 < (3..1).` was and is. A
    positive equality with an interval in a body takes another route and is
    unchanged. Where an empty interval of another comparison is generated
    first, the comparison is not read:
    `d(0). p :- d(X), (3..1) < 4, (1..2) > X+2147483647+1.` was refused for
    the overflow and has the answer set `{d(0)}`, as in clingo. The order
    among the intervals of different comparisons is not specified.
  - A source family's evidence records only whether a substitution divided
    by zero (`ArithmeticFamilies`).
- A walk orders its splits by what its region has decided. A chain is a
  conjunction or disjunction read over its operands; the region has shortened
  it when an operand is settled without settling the chain and two or more of
  its members, the open operands and its own truth while unknown, remain.
  Under a prepared generator order a walk takes an open generating head of
  least choice depth, the longest path of choosing components below the head,
  and among those the head for which the shortened chains weigh the most; the
  component order breaks ties as before. Walks without a generator order, the
  countermodel walk of a frozen reduct among them, rank by shortened chains
  before unknown-parent counts. Under a candidate restriction or an objective
  bound the ranking is unchanged: its subject is the restriction's own
  knowledge, so once an optimization holds an incumbent its splits are chosen
  as before. Every answer set and every optimum is unchanged. The order in
  which answers are found changes, and with it the regions visited and the
  search work reported. Where a region has shortened a chain, a generator
  order reads its eligible atoms a second time, and either ranking reads the
  parents of the atoms it scores, one unit each. The generator order retains
  one more word for each atom and its preparation holds nine more bytes for
  each atom and node, so a theory at the edge of the preparation byte
  allowance can now decline it. `GeneratorOrder::preferred_atom_reserved` and
  `Knowledge::preferred_atom_reserved` now take the theory's `Narrower`, and
  the former the region's closed `Knowledge`; see the
  [library map](docs/book/rust/libraries.md). See
  [shortened chains](docs/book/architecture/execution.md#shortened-chains).
- The optional original-root arithmetic preparation's work allowance grows
  with its theory: 256 operations for each node and each operand occurrence,
  and never fewer than the 100,000,000 it was, which declined the preparation
  of the largest theories, where its cuts decide the most. The operations
  performed are charged to the search's work account as before. Under a work
  limit the allowance above 100,000,000 is at most half of what the limit
  leaves, so the optional preparation is exhausted before the limit is; it
  may take up to that half where it took 100,000,000, and a walk that needs
  more than the remainder is then stopped by the limit. A preparation that
  exceeds its allowance is declined and the walk runs without it, as before.
- The original-root arithmetic preparation keeps an equation over one atom as
  a root decision and no longer writes a row of the theory's width for it: a
  fact, an atom no rule defines and a constraint over one atom each give one.
  It is checked against its source and decides its atom in the prepared root
  as before, and it is added to the rows over its atom before elimination, so
  two that disagree, or a row they contradict, still refute the root. The work
  and storage of these equations now grow with their number, where they grew
  with that number times the theory's atoms. A transitive closure over a chain
  of 200 nodes, 20,099 derived facts, needed 103,734,645 operations and
  104 MB, more than the default allowance, so its preparation was declined
  after spending all of it; it now completes in 13,811,036 operations and
  4 MB. No answer set changes. In the reported parity statistics `rank`
  counts the atoms these equations decide with the echelon pivots of the
  rest, `units` counts each decided atom once, a refuted root reports no
  unit and counts none in its rank, and preparation work and peak bytes
  fall. `ParitySystem::units` yields the recognized decisions first, then the
  one-atom echelon rows. `ParitySystem::inspect_reserved` on an original
  theory's system no longer forces the atom of a one-atom equation: such an
  equation is no row, and the prepared root holds it, so a region that was
  not narrowed from that root is not given it. `consistent_in_reserved` reads
  these decisions against its region.
- A theory no longer carries a support guard for an atom with an
  unconditional producer: a fact, an atom the program derives from its facts,
  or the head of a choice or disjunction whose body is true. Such a guard
  requires truth itself, so every interpretation satisfies it and every
  reduct keeps it true (`SupportTransposition.unconditional_guards_omitted`).
  No answer set changes. Each such atom has three nodes and one root fewer:
  the transitive closure above goes from 100,497 nodes and 40,198 roots to
  40,200 and 20,099. The reported formula sizes fall, and with them the
  search work that reads the roots. The work allowance of the optional
  original-root arithmetic preparation is proportional to the theory's size,
  so it falls too, and a preparation that needed nearly all of it can now be
  declined. Grounding work rises by one read for each producer of an atom
  that keeps its guard.
- Candidate narrowing no longer counts a producer as support when its body
  requires its own head, or an atom that only that head can derive, as in the
  alias pair `a :- b.` `b :- a.` with one other rule for `a`
  (`ExternalSupport.answer_set_noncircular_support`). A loop whose every cycle
  passes through such a producer is decided by the support cut and no longer
  starts the closure of possible founded support, whose reported work falls to
  its cycle test on programs with no other loop. A loop with another cycle is
  still closed, reading every producer, and its cycle test then searches the
  dependencies twice, so that work rises there. Marking is charged with the
  producer inventory, so reported search work rises by its visits, up to four
  times the extraction's own and within the extraction's ceiling; beyond that
  nothing is marked. A large body shared by many rules exceeds that share, and
  so do rules with wide bodies: in a tested ring of rules, bodies of seven
  atoms are marked and bodies of eight are not. A work budget within that
  margin of exhaustion is spent sooner. No support explanation is learned for a
  loop the support cut now decides.
- Frozen-reduct preparation bounds pairwise constraints in both polarities. Pairs
  no countermodel cuts together grow into cliques with a lower count bound, as
  pairs none holds together already grow into cliques with an upper one
  (`AlgebraicRows.lower_of_cover`), so a quantified pigeonhole core whose
  clauses fit the eight-atom tables is decided at the root whichever way its
  atoms are read. A wider clause still gives a bound only when it forbids
  cutting all of its atoms.

### Fixed

- Circular-support preparation now charges inspections of non-atomic
  conjunction operands. Wide shared bodies could previously perform these
  reads without consuming their work allowance or advancing cancellation
  checks. Exhausting the optional marking allowance retains the complete
  unmarked producer inventory; answer-set semantics are unchanged.

- A rule with an arithmetic equality over a large relation is grounded within
  its memory. `d(0..199999). q(X) :- d(X), X \ 2 = 0.` was refused: the
  equality selected the rows of `d` through a table that keeps a row mask for
  each distinct value of each column, which for 200,000 distinct values needs
  about ten gigabytes, over the default ceiling on support bytes. Where
  ordinary joins are indexed, that selection is now made at once only while
  the table is small (its masks may take 65536 words of 32 bits); past that
  the join offers its rows and the equality is checked on each, as it always
  was. Joins that repeat the probe, as `q(X,Y) :- m(Y), d(X), X / 3 = Y.`
  does for each row of `m`, prepare the table once the rows they have read in
  its place have cost what the table would, a row weighed as eight words of
  masks. The count is the snapshot's, so several rules that probe one
  relation repay its table together; a probe that a numeric index serves
  counts nothing. Small or not, a table is attempted only if twice its
  estimated preparation, with what the tables already hold and the growth
  of their list, is within what the
  support's limits leave, weighed as the table's own accounting charges it,
  and otherwise the join keeps its scan. Immediately after preparation the
  retained tables take at most half of the room beside other live storage.
  Later required growth can still refuse where scanning throughout would
  fit; work-limit refusals also remain possible during preparation.
  The answer sets do not change. `table_preparations` and
  `table_index_bytes` are lower for a
  rule that probes once, and its reported work changes with them. Under
  `--formula-joins table` nothing changes.
- An overflow or an invalid exponent in an assignment aggregate refuses
  whatever the rule's other arithmetic does. It was read as a zero divisor,
  and its instance omitted with a warning, when the last operation evaluated
  before it had divided by zero: in an earlier generator of the same row, or
  in the head, a choice bound or a comparison head of the row before.
  `d(0;1;2). {q}. h(2/(X-1),V) :- d(X), V = #sum{X*1073741824,a : q}.` was
  admitted with a warning and is now refused for the overflow at `X = 2`.
- Grounding finishes for a recursive assignment whose values a required tuple
  bounds. `f(3). {p(N)} :- N = #count{V : p(V); V : f(V)}.` did not finish
  grounding, and now has its one answer set, `f(3)`. A rule that reads the
  predicate it derives proposed its assignment's values before the fact's
  tuple was known to be required: it proposed 0, `p(0)` added a tuple, and
  every round proposed one value more. Support completion now holds such a
  rule back until the components its assignment's other elements read have
  reached their fixed point, and reads their tuples as required when their
  conditions hold certain atoms. No admitted program's answer sets change.
  Observable effects:
  - Such a rule takes fewer values, with the effects the entry on certain
    predicates above describes for a rule traversed once; the same holds for
    whatever reads its head.
    `f(3). {p(N+1)} :- N = #max{V : p(V); V : f(V)}, N < 6.` was refused at
    `#inf + 1` and now has its answer set `f(3)`. In
    `f(3). {p(Y)} :- N = #count{V : p(V); V : f(V)}, N < 2, Y = 6/(N-1).` the
    one value is now 1, which divides by zero, so the rule has no instance
    and keeps its warning.
  - Reported support work changes for these rules: their first traversal
    comes later, and they propose fewer values.
  - A tuple is required only through certain predicates, so these forms still
    do not finish where clingo does: a seed that is a fact, or a consequence of
    facts, of the recursive predicate itself
    (`p(1). {p(N)} :- N = #count{V : p(V)}.`); an element over a predicate
    that a choice also derives, or that the facts decide only through a
    negation, a guard aggregate or a conditional literal; and an element whose
    condition holds a default negation. The
    [grounding chapter](docs/book/architecture/grounding.md#certain-predicates)
    states the rule and the rewrite that makes a seed required.
- Support completion stops testing which dependency components reached their
  fixed point once every rule it held back for them was traversed. The test
  ran in every later round of a completion that also had a rule it never
  holds. Support and the emitted theory are unchanged; reported support work
  falls by the test's charge in those rounds.
- Source-activity preparation reuses immutable aggregate families across a
  producer's bindings and evaluates shared numeric rows once per activity
  snapshot. This removes repeated grounding work in aggregate-dependent
  objectives while preserving the original program, complete answers and
  optimal ties. Retained scratch storage remains subject to the existing
  limits; work receipts reflect the operations actually performed.
- Fully bound flat joins refine wider value postings through the relation's
  existing exact tuple lookup. Empty and singleton postings retain their
  original query work. Selected rows keep their original identity and delta
  partition, and still pass ordinary matching and filtering checks. Partial
  queries retain indexed postings.
- Source-backed objective bounds select the complete predicate families read
  by the objectives before building their index. Unrelated atoms no longer
  consume the optional plan's atom allowance. Original atom identities, exact
  costs and optimal ties are preserved; declined preparation retains its work
  receipt and falls back to exact scoring under the remaining allowance.
- GPU setup and propagation accounting charges shared aggregate reductions once
  per row, with separate per-guard costs. Admission uses the existing work and
  memory limits; no device execution mode or shader is changed.

## 0.7.0 — 2026-11-08

Zetesis 0.7.0 brings candidate search and reduct checking onto the same
region algebra. On eligible quantified programs, the checker derives parity and
count bounds from the frozen reduct to rule out whole groups of subsets.
Candidate generation uses arithmetic deductions at the root and skips repeated
parity and cardinality inspections of candidate regions by default. Users
of the Rust libraries and consumers of JSON model output should review the
compatibility changes below before upgrading.

### Added

- The membership check's inner walk is narrowed by subjects of its own. Before
  a candidate's countermodel walk, its closed query root is probed for rows of
  the countermodel class: the saturation units it cuts, the affine hulls and
  the least and greatest allowed counts of each clause group's probed patterns,
  the cliques of pairwise exclusions, a lower bound of one over a clause too
  wide for a group, and the trivial bounds completing a partition. The inner
  walk applies those rows through the shared parity and cardinality systems, so the
  quantified saturation cores (parity, Tseitin, pigeonhole) are decided at the
  root for their stable candidates and walked polynomially for the others. The
  probing runs at most two rounds, the second under the rows the first
  established, and loads what they found with the remaining hulls inexact; a
  group of one clause cutting its whole support is left to that clause until
  the second.
  zetesis-ferraris adds `FrozenPreparation`, `FrozenPreparationAttempt`,
  `FrozenPreparationLimits`, `FrozenPreparationStatistics`, `ClosedQuery` and
  `ParitySystem::consistent_in_reserved`; zetesis-stable adds
  `ReductStatistics::inner_preparation` (`InnerPreparationStatistics`),
  printed as the `preparation` object of `reduct_query_regions` in the JSON
  statistics: attempts, prepared, declined, saturation units, clauses read and
  unsupported clauses, groups, probes, rounds, refuted patterns, rows, rank, units, inexact hulls, bounds, lower,
  upper, families, root refutations and work. The Lean library adds
  `Region.decideAll`, `contains_decideAll`, `entailed_by_refutations`,
  `saturation_unit`, `countermodelSubjects`, `count_of_none`,
  `upper_of_clique`, `bounds_of_allowed`, `guarded_row` and `row_under_unit`.
- Hybrid statistics report how lazy grounding divided the eligible constraints:
  the streamed templates and instances and those grounded in the core, as
  `HybridExecutionStatistics::streamed` (a `StreamedConstraints`, which adds
  `retained_templates` and `retained_instances`), in the `streamed` object of
  the JSON statistics' `hybrid_execution`, and as four rows of the human
  statistics. `HybridFormula` and `StreamedCore` add `retained_templates` and
  `retained_instances`. The recorded execution reads "no streamed constraints"
  when nothing was streamed.
- An ordering between tuples that still contain variables, such as
  `(M,L) < (K,J)`, is admitted wherever a comparison can stand, including
  aggregate element conditions and guards. It compares complete values in ASP
  term order, arity first and then components, and binds nothing. Such orderings
  were refused as an unsupported term; equality and disequality keep binding
  their components.
- GPU formula and tight sessions that enumerate answers can check a slate while
  the stream produces the next one, through a two-phase slate protocol:
  `StableModels::propose_slate`, `propose_lookahead`, `slate` and `commit_slate`,
  with `SlateTicket`, `SlateProposal`, `Lookahead`, `LookaheadDeclined` and
  `BatchError::SlateOrder` in zetesis-stable, and `lookahead_capacity` to size the
  slate proposed ahead. zetesis-ferraris adds `SlateId` and `SlateRef`, the
  identity that binds a slate's results to it. The general and tight GPU oracles
  add `prepare`, returning a `PreparedFormulaSubmission` or
  `PreparedTightSubmission` that holds its oracle until checked, with a
  synchronous `check` and a `check_overlapping` that runs a closure while the
  submission is in flight, both returning a `CheckedSlate`. An overlapping
  check's `CheckedSlate::finish_wait` reports the finish's wait after the
  closure, up to the submission's observed completion.
- `FormulaExecutionStatistics` reports `gpu_lookahead_slates`, the last
  `gpu_lookahead` decision (`GpuLookahead`, `GpuLookaheadDeclined`),
  `gpu_lookahead_device_ns`, `gpu_lookahead_finish_wait_ns`,
  `gpu_lookahead_unmeasured` and `first_answer_ns`, in the JSON and the human
  statistics. The device compute and the finish waits are paired per overlapped
  submission, so their difference is the device time hidden behind production
  over the submissions measured.
- The regular benchmark corpus includes integrated Family Crossing, checking all
  eight optimal answers alongside the existing 94 cases.
- Requested GPU statistics include compute-pass time when the device supports
  timestamps, separately from host preparation and waiting. Each batch's time is
  measured from its own compute pass; the final batch is read once when the solve
  settles, and a solve that stops, or cannot read it then, reports it unresolved.
- The GPU library exposes workgroup sizing and optional changed-dependency
  propagation for controlled comparisons. Fitted workgroup sizes and dense
  propagation are the defaults.
- Requested GPU statistics report the workgroup size the device checks used.
- The GPU library can begin adapter enumeration ahead of the primitive that uses
  it (`GpuDiscovery`, which creates no device). Each solve-path primitive takes a
  `GpuDeviceSource` (`from_source`): its own selection, a selection over such an
  adapter enumeration, or an existing context. `ExecutionResources::discovering`
  retains an adapter enumeration for a session. Adapter choice, errors and
  timestamp requests are those of ordinary selection at the moment the
  enumeration began; the enumeration is a snapshot of the adapters present then.
- GPU formula sessions size their candidate slates, the candidates checked and
  committed together, adaptively by default. Slates start at the batch size,
  double after a filled slate whose answers leave the objective bound unchanged,
  and return to the batch size after a slate whose answers tighten it. Growth
  stops at the device's admitted prefix, never below the batch size, and at the
  pending-memory allowance. `GpuBatching::Fixed` keeps every slate at the batch
  size for controlled comparisons. Answer sets, optima and ties are unchanged.
- Requested GPU statistics report committed candidate slates, the largest slate
  and the slates that returned to the batch size on objective-bound feedback.
- `StableModels::bound_generation` reports how many objective bounds the
  candidate stream has installed.
- `StableModels::expect_candidate_bounds` declares, before the stream's first
  proposal, a caller that tightens candidate bounds as it commits answers, so
  GPU-route producers share one frontier for the whole stream; a started stream
  refuses the declaration with `Incomplete::LateCandidateBounds`.
  `RegionSearchStatistics::frontier_order` and the statistics JSON's
  `search.candidate_regions.frontier_order` report the stream's order.
- Requested GPU statistics report how tight support checking evaluated each
  candidate (complete, dense reuse or update) and whether the update route was
  available, with its reason when it was not, and whether any batch held the
  reuse authority the route needs.
- A maintained draw-poker workload checks complete enumeration against clingo,
  with portable filenames and a recorded 36-answer contract.
- A maintained wide Mastermind workload, outside the regular benchmark corpus,
  checks complete enumeration against clingo, with its original sources kept
  byte for byte and a recorded 45,832-answer contract.
- Native sessions decide questions about a program's world view, its set of
  answer sets, by folding answer sets as they arrive instead of collecting the
  family: `SessionBuilder::known` and `possible`, whether a literal holds in
  every or in some answer set; `cautious` and `brave`, the atoms that do; and
  `answer`, a ground literal query's three-valued `QueryAnswer`, the agent's
  reading of complete families. Each returns a `WorldViewDecision` whose
  `WorldViewVerdict` is `Decided` once the fold reaches its absorbing value,
  stopping the session with at most two witness answer sets; `Complete` after
  the unrestricted family is exhausted; or `Inconsistent` when it has no answer
  set. The request is `WorldView::collect`'s with any requested model count
  cleared, so a projection, an objective's selection or `config.models` never
  narrows the folded family, and a session stopped before either is a
  `WorldViewDecisionFailure`, never a value. Brave consequences are decided only
  by exhaustion.
- `zetesis_core::Atom::contrary` gives an atom's strong contrary: the same
  tuple under the opposite classical sign.
- Learned rows generalize the founded collector's ledger. A row pairs signed
  atom conditions with signed outputs, each an atom required present or absent,
  under a consequence class; the Lean module `LearnedRegions` states what such a
  row may decide about a region. zetesis-ferraris adds `LearningOwner`, the
  explicit owner of a class's rows, `LearningLimits` with
  `LearningLimits::for_allowance`, `LearningStore`, `LearningAttempt`,
  `OriginalSubject::carrier`, the one subject of a walk that matches and
  captures rows, and `NarrowingScratch::{seed_learning, deliver_learning,
  learned_rows, learned_evictions}`. A full tier evicts the row with the fewest
  decayed hits; founded rows keep a reserved floor. Above 64 rows matching
  reads an occurrence index over condition and output atoms.
- A solve's candidate walks share learned rows through one store:
  `StableModels::set_learned_store` with `LearnedStore`, the type it takes, in
  zetesis-stable. Its public surface is creating an empty store; no public
  operation adds, seeds, edits or reads a row. Walks seed their tiers from the
  store and deliver to it at their boundaries only: their end, a parallel
  walk's handover to its workers, every join of the GPU route's producers, and
  every `publish_regions` regions visited. `SolveConfig::share_learned_rows`, on
  by default, turns sharing off for measurement; it has no command-line flag.
  Answer sets are unchanged; work counts depend on the schedule under sharing.
- Three 2QBF workloads put a hard unsatisfiable core on the universal side of
  the saturation encoding, so that one candidate's proper-subset query is the
  solve: a parity contradiction, Tseitin's formula on committed 3-regular
  graphs, and the pigeonhole formula. Each records its complete default
  contract, and the oracle gate checks their families against clingo.
- `QueryDivision` in zetesis-stable selects when a parallel region walk divides
  a candidate's proper-subset query among its workers: `WhenIdle`, the default,
  `Immediate`, for tests and measurement, or `Never`.
  `StableModels::set_query_division` sets it before the walk begins, and
  zetesis-solve re-exports it and carries it in `SolveConfig::query_division`;
  the command has no flag for it.
- `RegionWorkerStatistics::query_division` (`QueryDivisionStatistics`) reports
  the division a walk ran with, the queries it published, the published regions
  its workers served and stole, the workers that served any and the most one
  served, in the human statistics' `query division` line and the statistics
  JSON's `search.candidate_regions.workers.query_division` object.
- zetesis-cpu's `Traversal::pending` and `Traversal::surrender` report and hand
  over a traversal's regions still to visit, the oldest first.

### Changed

- Release builds use fat link-time optimization and one codegen unit. The
  [CPU build comparison](docs/book/reference/performance.md#cpu-release-build-profile)
  records executable size, retired instructions and elapsed time on four inputs.
- The candidate setup's generator order builds both adjacencies of the
  dependency graph, by source and by target, from two passes over the
  incidences where it made four, so `generator_order.work` in the receipts
  falls with the reads; the order found is unchanged.
- The native session owner `zetesis_solve::Subject`, also re-exported by
  `zetesis_cli`, is renamed to `Original`. Themelios
  `ProgramSubject` becomes `ProgramOriginal`. Result fields and accessors
  named `subject` become `original`, including solve, world-view, formula
  admission and publication failures. Variants, owner identity, typed failures
  and retained evidence are unchanged. Update imports, field patterns and
  accessor calls; no aliases retain the old names. `OriginalSubject` and
  `FrozenSubject` keep their distinct narrowing contracts.
- **Breaking Rust API:** a split preference belongs to
  `zetesis_algebra::region::Entry<S>`, alongside its `Region` and lineage state.
  Region equality compares the atom universe and decisions only. `Walk` passes
  entries to narrowing and surrenders entries intact; `with_entry` and
  `with_narrowed_root` retain an existing entry's preference. Ferraris's
  `narrow_known` and `narrow_frozen_known` now return `NarrowingAttempt`, like
  their quota variants, with the result, work receipt and completed preference.
  Propagation-only, refuted and stopped attempts return no new preference.
- **Breaking Rust API:** `zetesis-cpu` is renamed `zetesis-algebra`, with no
  compatibility alias. Its scalar region walk is now
  `zetesis_algebra::walk::Walk` instead of `zetesis_cpu::regions::Traversal`;
  `Region` and `Narrowing` live in `zetesis_algebra::region`. Finite tables move
  from `zetesis_cpu::table` to `zetesis_core::table`, and packed-word operations
  from `zetesis_core::packed` to `zetesis_algebra::words`.
- `--grounder lazy` and the hybrid formula schedule stream an integrity constraint
  only when its instances do not fit in the formula. Once the producer core and its
  completion are built, each eligible template is grounded into the core, in
  program order, while an upper bound on its instances fits the share
  `FormulaLimits::max_retained_constraint_nodes` grants and the theory ceilings.
  The ordinary resource policy grants the theory's node share, a quarter of the
  memory allowance, so lazy grounding streams only what eager grounding could not
  hold; a smaller `--memory` allowance streams more. Answer sets are unchanged.
  Streaming joined every streamed rule again in every search region, so programs
  whose constraints fit no longer pay that cost. `FormulaLimits::default()`
  grants no share, so a library caller of
  the explicit schedule with default limits streams every eligible constraint as
  before.
- The `--grounder` help no longer reads as though `auto` streams constraints: it
  says that `auto` never does, and that `lazy` streams only what does not fit.
- GPU formula and tight sessions that enumerate answers produce the next slate
  of candidates while the device checks the current slate, with one device
  submission in flight. Answer families, membership checks, failure and
  exhaustion semantics and the release of answers in proposal order are
  unchanged. Two cases can leave the slate under check undelivered, and claim
  nothing for it: a stop that arrives while the next slate is produced, and, in
  a GPU formula session, a work or decision limit that the next slate's
  production reaches or brings within reach of the current slate's completion.
  Optimizing searches still check one slate at a time. The physical gate
  compares complete CPU and device answer families on its reviewed inputs.
- Support completion keeps its integer key certificates and source-column hulls
  from one round to the next and extends them with each round's new rows instead
  of rebuilding them over every snapshot. An ordering query whose key range would
  not halve its source interval reads the interval's own keys. Recursion through
  arithmetic grounds in time linear in the rounds where it was quadratic: about
  9x fewer instructions for a 2,048-step chain under a range comparison and 13x
  for a counter whose rule assigns from the chain. Possible atoms, the emitted
  formula and answer sets are unchanged. Grounding statistics add
  `numeric_index_extensions`. The kept bytes count against `max_support_bytes`
  until completion.
- Support completion schedules an aggregate, conditional or conditioned-head
  rule whose reads all lie in dependency components before its heads' by
  component: it waits for those components to reach their fixed point and is
  traversed once, instead of once for every round in which a read grew.
  Possible atoms, the emitted formula and answer sets are unchanged.
  `max_support_rounds` still counts every round; a waiting rule adds none, but
  its heads, and their consumers, can arrive in later rounds. A disjunctive head,
  or a choice without element conditions, over a flat body is now scheduled like
  a normal rule, by delta variants of its body. Grounding statistics add
  `support_deferred_visits`. An aggregate over a 1,224-row chain grounds with
  about 27x fewer instructions.
- Numeric grounding joins combine certified divisibility and range filters before
  producing tuples; equal-size sources prefer the bindings needed by those filters.
- Repeated support checks consume initial support seeds directly after resetting
  their counters, avoiding a redundant queue round trip.
- Repeated support checks skip dependency paths already known false and reuse a
  compact list of affected heads. Packed explanations omit outputs already
  excluded from the candidate region.
- Possible-sum checks detect an allowed value while updating the packed sum set,
  avoiding a separate scan.
- Region narrowing keeps its admitted and unspent reads as one count, so
  charging a read within them is a single decrement; the work ceiling is met, or
  the quota consulted, only when they run out. Receipts, quota reservations,
  refunds and refusals are unchanged.
- Split selection walks the region's open atoms a mask word at a time, through
  `Region::mask_words` and `Region::open_word` in zetesis-cpu, instead of
  chained atom iterators. The atoms ranked, their order, the chosen atom and
  the charged reads are unchanged.
- Weighted aggregate comparisons can determine a condition when its opposite
  value leaves no possible remainder in the required interval. These deductions
  use the existing propagation queues and preserve answer-set semantics.
- GPU formula checking retains shared numeric aggregate rows instead of expanding
  them into Boolean formulas. Original satisfaction and reduct membership keep
  their existing meaning; unresolved device checks still receive exact CPU checks.
- GPU formula and tight checks choose each program's workgroup size from its
  dependency schedule: 128 or 256 invocations evaluate wide levels together,
  while serial and narrow schedules keep 64. Each solve compiles only the size it
  uses, when its first device check needs it. Answer sets are unchanged; bounded
  device checks still receive exact CPU checks.
- GPU tight checking can bring each candidate slot's previous evaluation to its
  next candidate when successive batches share a program and size, evaluating
  again only the formulas the change reaches; larger changes keep evaluating
  every formula. It engages only for programs whose dependency levels are wide
  enough that evaluating every formula takes several passes per level; other
  programs, and every batch the route cannot run, keep evaluating every
  formula, on a kernel compiled without the route, which binds no retained
  state. Each slot's retained state counts toward the batch's memory
  allowance, so adaptive slates can settle at a smaller device prefix, never
  below the batch size. Answer sets are unchanged.
- In the GPU library, tight checks report the work their route performed, and
  `TightGpuLimits` gains `min_update_candidates`. `TightGpuBatchStats` reports
  routes and the update route's availability, and
  `GpuTightOracle::UPDATE_ENGAGEMENT_STRIDES` names the strides per dependency
  level from which the route engages. The tight kernel requires eight storage
  buffers per shader stage and 48 bytes of workgroup storage.
- GPU tight checking guards its update route while it runs: after a batch
  whose slowest update costs more than evaluating every formula, both measured
  by the busiest invocation's operations under one cost table, the route waits
  for 1, 2, 4 and up to 32 batches, which run the kernel without the update
  route, before it is tried again. An update's cost includes rebuilding its
  slot's support summaries after a change too large to update. Answer sets are
  unchanged. In the GPU library, `TightGpuUpdateUnavailable::GuardDeclined`
  reports a declined batch, `TightGpuCheck::critical_path` an update's path,
  and `TightGpuBatchStats` gains `update_critical_path`, the batch's slowest,
  and `dense_critical_path`. The solver's `TightUpdateAvailability` gains
  `GuardDeclined` (`guard_declined`) and `TightUpdateStatistics` the count
  `guard_declined_batches`, which the statistics JSON and both views report.
- Command-line GPU solves begin adapter enumeration once their configuration is
  validated, while the program is read and admitted, and on the formula routes
  grounded, so the device is ready sooner; CPU solves start none.
- GPU tight checking evaluates independent formulas in parallel. General reduct
  propagation alternates directions through the same dependency schedule, carrying
  deductions between parents and operands; bounded checks retain exact CPU completion.
- GPU checks compute each shared aggregate row once when testing the original
  program, and skip backward scans when the inputs already determine the result.
- GPU candidate batches reuse host validation and upload storage, with retained
  capacity included in their existing memory allowances.
- Numeric GPU rows use narrower exact arithmetic when their bounds permit it.
  Rows certified to fit 32 bits also omit the unused high-value column.
  Supported devices can use 64-bit instructions and subgroup reductions; portable
  implementations remain available.
- Retained CPU aggregate checks update sums and counts from changed contributions.
  Shared Boolean evaluation stops reading operands once their result is known.
- Lazy constraint checks avoid revisiting the same binding through several newly
  held atoms or repeated body occurrences.
- Eligible grounding joins use completed numeric-domain analysis to filter bindings
  earlier, while retaining checked arithmetic and complete source validation.
  Certificates also cover bounded multiplication, division, absolute values and
  fixed nonnegative powers when every intermediate operation is defined.
- Candidate propagation reuses existing disjunctions to expose shared necessary
  conditions within rule bodies. Under an active restriction, split-order ties
  use the original program's dependencies. Answer-set semantics are unchanged.
- Candidate checks retain bounded explanations of missing support, allowing later
  regions to reuse deductions without repeating the support computation.
  Partially matched explanations can also determine a remaining atom before
  branching. Inactive ledgers avoid repeated statistics updates.
  Repeated support checks reuse relevant formula links, cyclic heads and fixed
  node roles; single-use theories retain their original traversal. Successful
  support cuts can also supply explanations for later regions.
  Original satisfaction and reduct membership remain unchanged.
- Stored support explanations use compact bit masks when they need less space,
  with unchanged deductions. Native count, sum and min/max conditions can supply
  support explanations. Identical conditions can share their outputs, and stronger
  explanations can replace weaker retained entries.
- Parallel region walks take their shared idle lock after publishing a region
  only when a worker is waiting for one. Answer sets are unchanged.
- GPU-route candidate producers keep a deque each, continue depth first on their
  own regions and steal a peer's oldest region only with an empty deque,
  holding one work lease per slate instead of one per region. A producer
  reserves a candidate's output slot only when it reaches a leaf, so the end of
  a slate no longer leaves one producer to find its last candidates. In a slate
  of more than one candidate a step under way when the slate fills finishes
  after it, so a step's stop, or a returned region's refused entry capacity,
  can then follow the filling emission; the slate's
  candidates are still checked and committed before the stop is reported. A
  leaf the slate cannot take is narrowed again by a later one, so the regions
  count can exceed the tree's regions. An
  optimizing search's producers instead share one deque and take the region
  published most recently, so regions far from the current work wait for
  tighter bounds. Proposal order remains schedule-dependent, and answer sets are
  unchanged.
- Lazy grounding moves a pairwise constraint into the retained core when every
  component of its pairs is complete, two-atom components included: each
  two-atom component becomes its pair constraint, once, and each larger
  component still becomes one at-most-one condition. A single two-atom
  component, such as a corner diagonal in n-queens, previously kept the whole
  constraint streamed; a constraint with an incomplete component still streams.
  Answer sets are unchanged.
- JSON answer output recognizes the atoms that reconstructed answers inherit from
  their shared base by identity instead of by structure, from the third answer
  on: the first is written whole, and the second records the identities.
  Documents are unchanged.
- GPU tight support checks may account a sixteenth of the memory allowance per
  batch, rather than the thirty-second other device batches use, so that their
  update route engages under smaller allowances. On a theory of about 790,000
  nodes and 262,000 atoms, the default allowance engages it on hosts with about
  9.3 GiB of memory, rather than about 18.7 GiB. Requested statistics report the
  tight batch bytes beside the batch bytes. Answer sets are unchanged.
- An optimizing search for one answer, the command line's default, bounds the
  candidates strictly: each better answer admits only candidates cheaper than
  itself, where it admitted those as cheap, so the search no longer walks the
  ties of incumbents it has beaten. Its exhaustion proves the optimum as before.
  On integrated Family Crossing, with one thread, it walks 115,389 candidate
  regions instead of 661,303, and returns the same answer. A request for more
  answers, `--all` included, and `--count` keep the inclusive bound, which
  still meets every optimal tie in one pass.
- Such a one-answer search counts only the optimal answers it met, not every
  tie of the optimum. `--stats` prints `full ties=unavailable` for it, its JSON
  `outcome.optimization.tied_models` is `null`, and the library reports
  `Optimization::ties_pruned`, under which
  `SemanticOutcome::complete_answer_count` gives no total. Requests for more
  answers count every tie, as before.
- The library schedule `OptimumSearch::StrictWithTiePass` bounds every request
  strictly and, when more than one answer is requested, enumerates the proved
  optimum's ties in a second pass over the same theory, bounded to cost at most
  the optimum. It returns the same optimal answers, each once, and is kept for
  measurement, as `OptimumSearch::Inclusive` keeps the earlier schedule: for all
  eight optimal answers of Family Crossing it walks 2,946,650 candidate regions,
  2,831,261 of them in the second pass, where the inclusive schedule walks
  661,303. A stop in the second pass keeps the optimum the first proved
  (`SemanticOutcome::optimum_proved`) and reports the family incomplete.
  `SolveConfig::optimum_search` selects the schedule; no command-line option
  does.
- With several CPU region workers, a candidate's proper-subset query that runs,
  from its first narrowing, for the cost of engaging one worker while another
  waits idle publishes its pending regions for any worker to serve, and the
  candidate is decided by the regions' servers: refuted by a validated
  countermodel, or proved stable once every region is resolved without one. The
  calling thread publishes its query only once its engagement deadline has
  passed, and then starts the workers. Answer sets are unchanged; a stop or a
  countermodel whose check stopped still ends the enumeration incomplete. A
  refuted query's regions, divided, may be narrowed beyond those the undivided
  query visits, so the reduct statistics' region counts of such queries depend
  on the schedule.

### Fixed

- A search within a supplied countermodel region preserves witnesses when a
  rule has multiple possible heads or a nested formula is false in the
  candidate. This also applies when the host completes a GPU residual.
- Preparing parity and count bounds for a candidate's reduct now accounts for
  simultaneously live temporary and retained storage. If the optional byte
  allowance is too small, the solver continues the ordinary reduct check.

- A default install no longer replaces the GPU-capable `zetesis` in Cargo's
  build output with the CPU front, so running that copy serves GPU requests. A
  front copied away from its install now explains that it is not an installed
  copy and points to the installed one, instead of advising a reinstall that
  cannot repair it.
- With phase timing enabled, batched completion's region queries are timed in
  the reduct phase, as scalar membership's are: in
  `SearchPhaseTimings::reduct` and the workers' `worker_reduct`, and so in the
  exact reduct membership phase of `--stats`. They were missing there.

### Compatibility

- Formula narrowing distinguishes candidate knowledge from frozen-reduct
  knowledge. `Narrower::knowledge()` returns `Knowledge<AnswerSetsSought>`;
  frozen callers use `frozen_knowledge()` and `Knowledge<Countermodels>`.
  Both sealed markers are exported by `zetesis-algebra`. Frozen execution
  has no access to the candidate worker's learned rows.

- In the Lean library, `Zetesis.Cube` and its geometry namespace become
  `Zetesis.Region`; the temporary `Zetesis.Algebra.Region` abbreviation is
  removed. `Pending.cube` becomes `Pending.region`, and `sampleCube` becomes
  `sampleRegion`. The statements and proofs retain the same mathematical
  meaning; callers must use the new names.
- `ExecutionObservation::HybridGrounding` carries one `streamed:
  StreamedConstraints` in place of `streamed_templates` and `streamed_instances`.
  `StreamedConstraints` adds `retained_templates` and `retained_instances`,
  `HybridExecutionStatistics` adds `streamed`, and `FormulaLimits` adds
  `max_retained_constraint_nodes`; a struct literal naming every field must add
  them, and one completed from a default needs no change.
- Fields added to exhaustive public structs: `zetesis_stable::Limits::learning`
  and `SolveConfig::share_learned_rows`. A struct literal naming every field must
  add them; one completed from a default needs no change.
- `Incomplete` adds `LateLearnedStore` and `LearnedStoreAlreadySet`, refusing a
  learned store for a started stream and a replacement. It is exhaustive, so a
  match without a wildcard must add them. The JSON output's interruption `code`
  names them `late_learned_store` and `learned_store_already_set`.
- In zetesis-ferraris, only a subject built by `OriginalSubject::carrier`
  matches and captures learned rows. An original subject built by
  `OriginalSubject::new` no longer does; its narrowing is otherwise unchanged.
- The clause search is removed, with no alias and no deprecation period: the
  region search, already the default, is the only formula search. Membership,
  answer sets and the region search's work are unchanged. The command line
  refuses `--search`, and `zetesis-bench run` refuses its `--search`.
  zetesis-sat removes `SearchMethod`, `StableModels::with_method`, `check_with`,
  the clause kernel (`Cnf`, `Clause`, `Clauses`, `Literal`, `Assignment`,
  `AdmissionError`, `AdmissionLimits`, `Resource`, `Solve`, `solve`,
  `solve_with_statistics`), the prepared reduct (`PreparedReduct`,
  `ReductPreparationAttempt`, `ReductPreparationLimits`,
  `ReductPreparationStatistics`, `ReductQueryStatistics`, `ReductWorkspace`),
  the projection history (`ProjectionLimits`, `ProjectionResource`,
  `ProjectionStatistics`), `SupportStatistics`, `SupportStatus` and
  `CompletionScratch`; the fields `Limits::{admission, reduct_admission,
  projections}`, `Statistics::{candidate_queries, projections, support}`,
  `ReductStatistics::{preparation, parameter_work}`,
  `SearchStatistics::{propagations, conflicts}`,
  `CertifiedStatistics::{restriction_refusal, restriction_work,
  restriction_clauses}` and `SearchPhaseTimings::reduct_preparation`; and the
  variants `Incomplete::{Admission, ProjectionLimit, RegionFilterUnsupported}`
  and `CertificateError::Restriction`. `Incomplete::ReductStorage` now reads
  "reduct query storage".
- zetesis-solve removes `SearchMethod`, `SolveConfig::search`,
  `SolveConfig::max_projection_nodes`, `SolvePhase::ReductPreparation` and the
  `search` field of `ExecutionObservation::{CpuFormula, DeviceFormula,
  DeviceTight}`. `max_projection_entries` and `max_projection_bytes` remain, for
  an explicit `#project` session's history. zetesis-validation removes
  `selected::SearchMethod`, `NativeExecution::search` and the performance
  request's `search`, and still reads archived reports and statistics that
  record the clause search; zetesis-bench removes `Search`.
- `--stats` no longer prints a search method, the clause search's classical
  query count, its projection history and necessary-support lines, or the class
  attempts' restriction fields. The statistics JSON's `search` object drops
  `candidate_queries`, `projection_history` and `necessary_support`, and the
  interruption codes `admission`, `projection_entries`, `projection_nodes`,
  `projection_bytes` and `region_filter_unsupported` no longer occur. The phase
  timing section, in text and in JSON, drops `reduct_preparation`.
- The closure route is removed, with no alias and no deprecation period: every
  program is prepared as formulas and solved by region search, whose answer
  sets equal the closure route's on normal programs
  (`NormalFerraris.answer_set_iff`). The command line refuses `--oracle closure`
  and `--source-batching`, and `--oracle auto` prepares formulas directly.
  - zetesis-solve removes the closure session and executions
    (`ClosureExecutionStatistics`, `ClosureJoinStatistics`, `ClosureRoute`, and
    the lazy and shared executions), `PreparedInput`'s relational and ground
    constructors, `Oracle::Closure`, `SourceBatching`, the closure-only
    `SolveConfig` fields, `SolveError::{Batch, ClosureReservation,
    UnsupportedSourceBatching}` and `ExecutionObservation::{CpuClosure,
    DeviceClosure}`.
  - zetesis-cpu removes the closure oracles, candidates, batches and lazy
    rounds, keeping cancellation, regions and tables.
  - zetesis-wgpu removes the static and lazy GPU oracles and their shaders.
    `GpuInfo::supports_static_oracle` is now `supports_formula_oracle`, and it
    screens adapters by the formula kernel's limits.
  - The phase timing section is schema 7, without the closure membership phase.
    zetesis-validation reads schema 7 and every earlier schema.
  - Answers arrive in the region walk's order, held branch first.
  - A facts-only program is evaluated completely at admission, so `--models 1`
    reports exhaustion.
  - `--backend gpu` with a zero device batch allowance reports an incomplete run
    instead of a GPU error.
  - An automatic run's parse error has the JSON error kind `formula_admission`
    instead of `expansion`.
- The JSON document is schema 3. Its model records are unchanged from schema
  2; its statistics drop the keys of the removed routes: the clause search's
  `search.candidate_queries`, `search.projection_history` and
  `search.necessary_support`, and the closure route's `closure_execution`,
  `lazy_execution`, `shared_execution`, `candidate_restrictions`,
  `query_execution` and `expansion`. zetesis-validation reads schemas 1 to 3,
  so documents of earlier executables can still be compared.
- zetesis-sat is renamed zetesis-stable, and its library `zetesis_sat` is now
  `zetesis_stable`, with no alias and no deprecation period: depend on
  `zetesis-stable` and import from `zetesis_stable`. With the clause search
  removed, the crate holds region search for the stable models of finite
  general-formula theories, which its new name states. Its API is otherwise
  unchanged by the rename.

- `BatchError` gains `SlateOrder`. `BatchError` is not non-exhaustive, so an
  exhaustive match by a library caller must add the variant. The new public
  enums are non-exhaustive.
- An overlapping check holds the context's lease while the production it runs
  is under way, so another operation on a shared context is refused with
  `Busy` for that span. The synchronous device forms and their `CheckedBatch`
  receipts are unchanged.
- `FormulaBatchStats`, `TightGpuBatchStats` and `FormulaExecutionStatistics`
  report the workgroup size each device batch dispatched. These statistics
  structs are now non-exhaustive: read their fields by name, and build a
  `FormulaExecutionStatistics` from `Default` before assigning its fields.
- GPU formula and tight graphs whose largest address lies within 256 of
  `u32::MAX` are refused with a capacity error, where 0.6.0 refused only those
  within 64, keeping room for the largest workgroup stride. Device buffer limits
  keep such graphs out of reach on the adapters measured.
- `zetesis_stable::Incomplete` gains `LateCandidateBounds`, so an exhaustive match
  on it needs an arm for the new variant.
- `zetesis_core::catalog::AtomIdentityMap` changes from owner-scoped to
  row-scoped identity: it keys a row of a closed catalog by the writer that was
  closed, so a value recorded for that atom through one descendant, or through
  the writer's own snapshot, is found through every other. A caller's value must
  therefore depend on the atom alone, not on the owner that presented it. Rows a
  descendant appends keep their own owner's identity, as before.
- `SolveConfig` has a new public field, `max_tight_batch_bytes`, which bounds
  the accounted bytes of each GPU tight support batch. A struct literal that
  names every field must add it; one completed from `SolveConfig::default()` or
  `SolveConfig::for_allowance` needs no change.
- `SolveConfig::max_batch_bytes` no longer bounds GPU tight support checks;
  `max_tight_batch_bytes` does. Code that sets only `max_batch_bytes` still
  compiles, but its tight checks keep the ceiling the configuration was built
  with: a sixteenth of the allowance from `Resources`, and 128 MiB under
  `SolveConfig::DEFAULT`. A caller who bounds device memory through these fields
  sets both.
- `StableModels::tighten_candidate_bound` is removed, with no alias and no
  deprecation period. `StableModels::improve_candidate_bound` replaces it: it
  takes the identity of the objective plan that compiled the bound and the
  incumbent score it was compiled at, beside the restriction. The first bound of
  a stream is accepted as given; a later one from another plan is refused with
  `Incomplete::CandidateBoundPlan`, and one at a score no better than the active
  bound's with `Incomplete::CandidateBoundNotImproving`, and the active bound
  stays. An exhaustive match on `zetesis_stable::Incomplete` needs arms for both
  variants; the JSON interruption codes name them `candidate_bound_plan` and
  `candidate_bound_not_improving`. zetesis-objective adds `PlanIdentity` and
  `Score::from_costs`, `ObjectivePlan::identity` returns a plan's identity, and
  zetesis-stable now depends on zetesis-objective.
- zetesis-themelios adds `ObjectivePlan::strict_bound`. zetesis-stable adds
  `StableModels::follow`, which reports an earlier stream's receipts before a
  stream's own, and `Limits::remaining_after`, which leaves a later pass of one
  run what the earlier passes did not spend.
- `SolveConfig` has a new public field, `optimum_search`, of the new type
  `OptimumSearch`, which zetesis-cli also exports, and `Optimization` a new
  public field, `ties_pruned`. A struct literal that names every field must add
  them; a `SolveConfig` completed from `SolveConfig::default()` or
  `SolveConfig::for_allowance` needs no change.
- `ExecutionObservation::ObjectiveBound` has a new field, `strict`, and
  `ExecutionObservation` a new variant, `ObjectiveTiePass`. A pattern that names
  every field of `ObjectiveBound` must add `strict`, and an exhaustive match on
  `ExecutionObservation` needs an arm for the variant.
- The JSON `outcome.optimization.tied_models` is `null` when a strict bound
  pruned the optimum's ties, where it was always a number.
- `SolveConfig` has a new public field, `query_division`. A struct literal that
  names every field must add it; one completed from `SolveConfig::default()` or
  `SolveConfig::for_allowance` needs no change.
- The caller-supplied candidate-region filter is removed from zetesis-stable,
  with no alias and no deprecation period: `RegionFilter`, `RegionFilterWorker`,
  `RegionFeasibility`, `RegionPass`, `RegionConsequence` and
  `StableModels::set_region_filter`. A filter could refute regions or decide
  atoms under an obligation nothing checked. The hybrid route's check of an
  admitted program's streamed integrity constraints, the only filter in the
  tree, is now zetesis-stable's own: `StreamedConstraints::new` takes the
  program's `StreamedCore` and a `ConstraintAllowance`, and
  `StableModels::set_streamed_constraints` installs it.
  `Statistics::region_filter` and its `RegionFilterStatistics` remain, as do
  `Incomplete::RegionFilter`, `InvalidRegionConsequence`, `LateRegionFilter`
  and `RegionFilterAlreadySet` and their JSON interruption codes, which now
  report this check and its installer. zetesis-stable now depends on
  zetesis-themelios, whose streamed core holds the checker; every crate that
  used zetesis-stable already depended on it.

## 0.6.0 — 2026-10-14

### Added

- `zetesis solve --count` prints the complete answer-set count, or the number of
  optimal ties. It ignores `#show` and `#project` and prints no total if the
  search is interrupted. See [answer selection](docs/book/reference/commands.md#select-answers).
- The default installer supplies a CPU executable and a separate GPU executable.
  GPU requests transfer to the latter; statistics identify the executable that
  ran. See [installation](INSTALL.md#what-gets-installed).
- Benchmark campaigns can use declared external source bundles, preserving their
  original files and include graph and checking complete results against clingo.
  See [external bundles](docs/book/reference/benchmarking.md#declared-external-bundles).

### Changed

- Everyday help presents the common CPU/GPU choices; `--help-all` retains the full
  reference, including Metal and Vulkan. The default memory allowance is half the
  memory available to the process, including a lower Linux container limit;
  two gibibytes remains the fallback when that information is unavailable.
- Aggregate assignments use the values their required and possible tuples can
  produce when checking arithmetic admission. This admits programs such as
  `p(M+1) :- M = #min{1; 5}.` and refuses families whose arithmetic is undefined
  for every proposed value. See [numeric boundaries](docs/book/reference/language.md#numeric-boundaries-and-refusal-meaning).
- Ordinary CPU solving uses shared native operations for `#count`, nonnegative
  `#sum`, `#min` and `#max` comparisons, reusing contributions and deductions
  across eligible shared Boolean conditions. See [aggregate representation](docs/book/architecture/alignment.md#ordered-comparisons-and-objective-reductions).
- Grounding reuses fact tables, join plans, body atoms and aggregate bounds, skips
  unchanged producer traversals, and uses checked integer comparisons and indexed
  arithmetic filters. Source identities and arithmetic failures are preserved.
  See [grounding](docs/book/architecture/grounding.md).
- Numeric analysis shares one engine across source and prepared input, with
  argument bounds and an optional diagnostic census. The census does not enable
  further pruning. See [numeric analysis and domain guards](docs/book/rust/source.md#optional-numeric-analysis-and-domain-guards).
- CPU candidate checks reuse prior evaluations, candidate search prefers atoms
  from choice heads, and parallel region walks delay starting their workers.
  Eligible acyclic normal programs can be evaluated during preparation.
  Answer sets and optima are unchanged; search order and bounded work can differ.
  See [membership plans](docs/book/rust/sessions.md#formula-membership-plans) and
  [parallel walks](crates/zetesis-stable/README.md#walking-the-tree-with-several-workers).
- Metered operations check cancellation at entry, exit, resource refusals and
  256-unit work boundaries. Work and storage receipts reflect the new execution
  routes, so resource ceilings can be reached at different points. See
  [resource contracts](docs/book/rust/outcomes.md#resource-contracts).
- The final 94-program CPU check records 521 ms in summed command time at
  fourteen threads, against clingo’s 804 ms. This is about 33% below the earlier
  recorded 0.5.0 result. See the [measurements and method](docs/book/reference/cpu-corpus-final-20261014.md).

### Fixed

- Closed region walks remain closed on later pulls without starting workers.
- Parallel region statistics report retained countermodel workspace peaks.
- The macOS installer preserves the previous installation if inspection of a new
  executable fails.

### Compatibility

- `Program::new` now takes `FactTables`; `rules()` includes facts, while
  `templates()` contains only explicit templates. `AdmissionError::Canonical`
  replaces `template` with `origin: AdmissionOrigin`, and matches must handle
  `FactLimitExceeded`.
- `DomainObservation::Analyzed` carries `NumericAnalysis`; `Inapplicable` is
  removed. Use `analysis()`, `catalog()` and `arguments()` to read the new view.
  Observers can decline census work with `domain_diagnostics_enabled()`, whose
  default preserves existing callbacks. See [domain observation](docs/book/rust/source.md#optional-numeric-analysis-and-domain-guards).
- `Knowledge::preferred_atom_reserved` takes `ChoiceHeads`; pass an empty value
  for the previous ranking. `RegionSearchStatistics` gains `workers` and is
  non-exhaustive; construct it through `Default`. New worker and engagement
  records are also non-exhaustive.
- Exhaustive matches must handle `RunError::GpuExecutableUnavailable`, the
  corresponding benchmark `Decision`, and `curated::Error::Irregular` and
  `examples::Error::Irregular` in `zetesis-validation`.
- Removed the GPU `new_metal` constructors and
  `GpuFormulaOracle::new_metal_with_projection`. Use `new_selected` or
  `new_selected_with_projection` with `GpuSelection { api: GpuApi::Metal }`.
  Other removed/private helpers and the new numeric `NodeView` and admission
  error variants are listed in the [library migration guide](docs/book/rust/libraries.md#migrating-from-050).
- Diagnostic bytes are unchanged, but injected writers now receive complete
  records and styled diagnostic lines through `write_all`. A record or statistics
  report whose formatting fails returns an I/O error instead of panicking.

## 0.5.0 — 2026-10-10

### Added

- Optimization with lazy grounding, including all optimal ties and explicit
  incomplete results when execution is interrupted.
- GPU execution with hybrid lazy grounding. The device checks the formula core;
  the host checks streamed constraints before returning or scoring an answer.
- Direct evaluation of eligible stratified normal programs.
- Lean laws for retaining completed constraint checks as candidate bounds change,
  with updated implementation correspondence.

### Changed

- Use streamed constraints and required choices to narrow candidate search and
  bound objective costs, preserving original-program satisfaction and reduct
  membership.
- Share objective preparation and retain checking workspaces across candidates,
  GPU batches and successive answers. Reduce repeated relation scans and answer
  reconstruction.
- Compact propagation state and avoid redundant deductions, allocation and
  statistics synchronization while keeping parallel workers independent.
- Use checked arithmetic bounds to enable incremental lazy checks for eligible
  sums and differences, preserving arithmetic diagnostics.
- Update the manual, API migration guidance and reproducible eager/lazy timing
  comparisons with clingo.

### Fixed

- Remove fixed internal size ceilings from tight and positive-program certificate
  preparation; the session's resource allowances govern preparation instead.
- Settle parallel worker statistics before reporting interrupted execution,
  preserving its original reason and incomplete status.

### Compatibility

- The `zetesis` facade API is unchanged: it provides CPU enumeration without
  objective scoring or projection. Optimization and GPU execution remain
  available through native sessions and the CLI.
- `RegionFilterWorker` now requires `Send`.
- Remove the obsolete `HybridFeature::Objectives` and `SolveError::HybridBackend`
  refusals, including the CLI's JSON `hybrid_backend` error kind.
- `ConstraintAllowance::statistics()` reports settled charges. Live readings
  may omit an active check; totals are exact after checks settle, up to counter
  saturation.

## 0.4.0 — 2026-10-07

### Added

- Ordinary and nested Mastermind scalability examples, including six positions
  and eight colours. The maintained scalability suite has fourteen workloads,
  or fifteen with Einstein.
- `zetesis_solve::Resources`, which derives source, solving and output capacities
  together for Rust applications. The CLI and `zetesis` API use the same policy.
- Finite semantic laws for grouped formulas, shared aggregate dependencies and
  support-condition regrouping. Their source and implementation obligations
  remain explicit in the [proof correspondence](docs/book/lean/correspondence.md).

### Changed

- Ordinary solving uses `--threads`, `--memory` and optional `--time-limit`.
  Grounding and search no longer stop at selected cumulative operation counts.
  Work remains visible in statistics. Storage checks, cooperative interruption
  and checked representation limits remain; the memory allowance is not a
  process-wide resident-memory cap.
- Reuse finite grounding work across aggregate assignments with identical
  inputs, structured-term queries and applicable recursive support rounds.
  Derived heads share catalog preparation, and normal rules reuse matched body
  prefixes while preserving every producer condition and source origin.
  Support indexes retain only the columns that joins can read.
- Store conjunctions and disjunctions as native groups, retaining shared
  subformulas. Grounding shares repeated support conditions and completed
  validation. Original satisfaction and the frozen reduct remain the criteria
  for answer-set membership.
- Reduce CPU search memory and repeated propagation through compact region
  state, reusable narrowing worklists and shared immutable indexes. Build the
  original narrowing index only when search needs it. Narrowing reserves work
  in bounded groups while retaining cooperative control and exact work receipts.
- Extend lazy CPU formula grounding to reconstruct eligible terminal definitions
  from each accepted base answer, alongside streamed constraints. These are
  derived predicates the remaining program does not read. Returned answers
  contain the full original atoms, independently of `#show`.
- Share constraint and reconstruction preparation across candidates and answers,
  and release support indexes that a hybrid core no longer needs. Explicitly
  bounded library checks, reconstruction and model construction use per-check
  or per-answer allowances, with cumulative statistics.
- Stream JSON atom identities without retaining complete prior answers merely
  to name their atoms. Statistics include coordinator work and the actual
  retained graph, model and checker storage; text statistics are written in one
  operation.
- Source and eager-program preparation now observe cooperative cancellation.
  Located source-admission errors include the file, line, column and excerpt.
  Update themelios parsing and lowering while preserving original occurrences,
  counted-element identity and provenance.

### Fixed

- Count formula column-demand metadata once, instead of again for every
  published support row.
- Check retained reduct-workspace storage before returning a verdict, including
  scratch grown during the query. Failed queries retain their original cause
  and the resources already used.

### Compatibility

- Remove solver `--max-*` resource flags, `--completion-workers`, `--batch-size`
  and `--gpu-formula-work`/`--gpu-formula-rounds`. Use the ordinary controls above.
  `--workers` and `--memory-budget` remain aliases. Benchmark requests use the
  same controls; historical reports retain their original settings and meaning.
- Rust applications must update the `zetesis` API's resource configuration,
  replace `Grounder::Hybrid` with `Grounder::Lazy`, and migrate direct formula
  construction to paired node/operand storage. Terminal-base and narrowing
  interfaces also change. See [Migrating from 0.3.0](docs/book/rust/libraries.md#migrating-from-030).
  Explicit bounded operations remain available in the underlying libraries.
- Lazy formula execution remains CPU-only and refuses objectives and table
  joins. Formula GPU execution needs an eager theory; host search and exact CPU
  completion remain part of its general route. A requested device is honored or
  refused. The `zetesis` facade remains CPU-only and enumerates unscored,
  unprojected answer sets; native sessions retain optimization and GPU execution.
- Direct themelios dependencies must match the workspace revision, or use
  zetesis's canonical reexports. Work counts, formula shapes and retained-byte
  receipts can change; they are not compatible performance units across releases.

### Security

- Read macOS host memory through `/usr/sbin/sysctl` by its absolute path, so an
  earlier executable on `PATH` cannot run or change the default allowance.

## 0.3.0 — 2026-10-04

### Added

- A `zetesis` Rust API for constructing programs with typed values or ASP macros,
  enumerating answer sets, and querying them. Checked examples show both
  construction styles.
- Brave and cautious consequences, computed by complete enumeration of full
  answer sets, including atoms hidden by `#show`.
- Queries using **Gelfond–Kahl three-valued semantics**: `Yes`, `No` and `Unknown`.
  Incomplete execution and inconsistency produce typed errors, not logical
  `Unknown`.
- Knowledge-base assertion and retraction, reusable answer-set snapshots,
  cooperative time budgets and cancellation. Each new question rebuilds from
  the current program.
- Lean results for finite reduct checking, normal-program closure, formula
  admission and packed interpretations, with implementation correspondence for
  the scalar reference checker under explicit library contracts. Grounding,
  full enumeration and GPU execution remain outside that verification.

### Changed

- Parsed and constructed programs share preparation without rendering and
  reparsing. Errors retain the original statement and available source location.
- Boolean choice elements count separately after pool expansion.
  `{ #true : p(1;1) } = 2. p(1).` now has answer set `{p(1)}`. Multiple
  grounding witnesses of one expanded element still share its key.
- Simplify the reference checker's admission, subset traversal and interpretation
  construction while preserving their resource checks and failure behavior.

### Compatibility

- The new `Solver` uses CPU execution with configurable grounding and workers.
  It enumerates unscored, unprojected answer sets: objectives and `#project` do
  not restrict enumeration; `#show` controls display. Native sessions retain
  optimization and GPU execution.
- `AdmittedFormula::source()` and `PreparedFormula::source()` return
  `Option<&Source>`. Formula origins and errors use `ProgramSite`, with optional
  source coordinates for constructed input. Grounding observers and verdict
  fields follow the same convention; `FormulaWarning::diagnostic()` replaces
  its `ToDiagnostic` implementation.
- `ExpansionFailure` adds `Interrupted`. `FormulaFailure` adds `Program` and
  `Logical` and removes `ChoiceSource`. Exhaustive matches need updating.
- Direct themelios dependencies must use the same revision as zetesis, or use
  the canonical types reexported by `zetesis`.

## 0.2.0 — 2026-10-01

### Added

- Single comparisons in rule heads, such as `X=Y :- p(X), p(Y).`.
  Head equality tests values; it does not bind variables.
  Conditional and compound comparison heads remain unsupported.
- A curated Sudoku example for tests and benchmarks, runnable within default
  resource limits.
- Rust APIs for reusing aggregate and objective preparation, replacing
  optimization bounds, and reading compact interpretations.

### Changed

- Reuse grounding preparation and arithmetic results across eager and hybrid
  execution.
- Infer tighter argument domains from positive rule bodies and reduce repeated
  aggregate compilation.
- Simplify candidate generation for eligible positive formulas. Reduct-based
  answer-set checking is preserved.
- Reduce memory used during search and copying before GPU checks.
- Reuse objective preparation and discard superseded bounds in the default
  search. Count preparation and work completed before interruption toward
  objective-work limits. Default resource limits are unchanged.

### Fixed

- Keep accurate objective-work statistics before the first answer is retained and
  when an output callback fails.
- Enforce shared work limits before grounding-table operations; retain
  completed-work counts when interrupted.

### Compatibility

- Exhaustive Rust matches on `zetesis_solve::Interruption` must handle the new
  `PreparedObjective` variant.
- JSON interruption records can report `prepared_objective`. Statistics include
  `objective_work`, which is `null` when that measurement is unavailable.
- `--max-objective-bound-work 0` disables pruning while allowing objective
  evaluation.
- Library callers replacing an optimization bound must ensure that the new
  bound is at least as restrictive as the old one; the library does not verify
  this requirement.

# Completion, resources, and output

Keep three questions separate: what has been proved about the program, how much
search has completed, and what an external consumer received.

This chapter uses the native `zetesis_solve::WorldView`: a complete original
family, possibly empty when the program is inconsistent. The facade's upstream
`zetesis::query::WorldView` is a nonempty live stream. Its materialized
`Snapshot` guarantees a complete, nonempty family. These types have distinct
contracts, as described in
the [library reference](libraries.md#api-reference).

| Evidence | What it establishes | What it does not establish |
| --- | --- | --- |
| Verified model | Completed membership for the original input | Exhaustive enumeration or optimality |
| Evaluated score | Cost of that verified model | A globally best cost |
| Exhausted search | Relevant candidate coverage completed | Successful external publication |
| Proved optimum | Complete relevant search establishes the incumbent | Every optimal tie was delivered |
| `WorldView` | All full answers of the original input were captured after unrestricted exhaustion | Successful external publication |
| Decided world-view question | A fold over checked answer sets reached its absorbing value, which holds over the whole world view | The world view itself, or completed search |
| Published record | The sink accepted one whole record | Flush, durability or complete search |

The CLI owns its standard-output buffer and explicitly flushes it before
returning an exit code, including for `devices`. A failed flush returns exit 2;
any original failure and later output failures remain separate diagnostics.
Redirected output has a fixed 8 KiB staging buffer, while terminal output
bypasses staging to preserve prompt answers. `HumanRenderer` also flushes its
sink after the terminal summary so appended statistics cannot overtake buffered
answers. A failed human summary flush preserves semantic evidence but leaves
that summary unacknowledged. JSON and custom-renderer callers retain ownership
of flushing their supplied writers. Flushing does not establish durability.

`SemanticOutcome::unsatisfiable()` requires exhausted coverage and zero verified
models. A zero display count, an empty consumer vector, or `completion() == None`
cannot establish inconsistency. A requested model limit and an interrupted
search are distinct completion states. If membership execution ends without
an exhausted candidate stream, `SolveError::CandidateStreamNotExhausted` retains
the checked prefix and leaves coverage unestablished. This check is also active
in release builds.

`SemanticOutcome::search_state()` carries the status and its reason together.
`SearchState::PendingInterruption(reason)` records a known batch stop while
previously checked answers remain to be consumed. After that prefix is drained,
`Interrupted(reason)` is final. The compatibility `completion()` and
`interruption()` accessors derive from this state; a pending interruption has
no final completion classification. An absent state makes no claim about why
the caller has not obtained a stopping classification.

`Interruption::Preparation` identifies cancellation or an expired deadline
observed before candidate checking starts. It does not attribute work to a
closure oracle, countermodel search or device that was never entered. JSON
uses the interruption kind `preparation`, with `cancelled` or `deadline` as
its control code.

`Interruption` implements `std::error::Error`. Error wrappers can retain it as a
typed cause; callers can downcast to `Interruption` and follow `source()` to the
underlying stop or resource error. Model-construction work and byte limits carry
their evidence directly and have no nested source. Display text is for people,
not a substitute for these typed distinctions.

JSON interruption `kind` and `code` classify the outcome for machine consumers.
`detail` is its human-readable explanation and may change as diagnostics improve;
consumers should not parse Rust debug spellings or infer completion from that text.
The public lazy source API reports exhausted rounds as `Stop::RoundLimit`,
separately from charged-work exhaustion. A stopped round sequence has not
established its final least consequence set.

`statistics.search.candidate_regions` reports the regions visited, refuted and
reached as leaves, the propagations, atoms held and cut, whether the support cut
applied, and the reading work, a subtotal of cumulative search work, and
`statistics.search.reduct_query_regions` the regions of the reduct queries. Its
`workers`
object, `null` unless several workers walk the regions, reports the workers
`configured`, the `engagement_work` in force, the coordinator's charged search
work at which the workers start (`null` for a walk that never engages), and the
walk's `engagement`: `"not_begun"`, `"unengaged"` (the walk has run on the
calling thread only, with `elapsed_ns` since it began, its own `walking_ns`
and its `coordinator_work`) or `"engaged"` (with `engaged_after_ns`,
`walking_ns`, the `coordinator_work` charged before then, the threads
`launched` and the spawn loop's `spawn_ns`). Each state's keys are `null`
outside it. `coordinator_work` is the search work charged for the
coordinator as the search limit counts it: its steps and its delivery of
what it learned. Its `query_division` object reports the `division` the walk
ran with (`"when_idle"`, `"immediate"` or `"never"`), the subset queries
`published` for any worker to serve, the published regions `served` and, of
those, `stolen` from a peer's deque, the `servers` that served any, and the
`peak_served` by one worker.

Its `preparation` object reports the candidates' inner preparations, summed
over the solve. Before a candidate's countermodel walk, its closed query root
is probed for rows of the countermodel class, consequences of the frozen reduct
alone, which the walk then applies beside the frozen reading. The object counts
the `attempts` (query roots prepared — the inline root, a served root or a
residual root — after a closure that did not refute them), the `prepared`
(preparations that installed units, rows or bounds) and the `declined` (the
lease declined; the walk proceeded without one), the `saturation_units` (guards
cut at the root by their probe, which reached the candidate or was refuted), the
`clauses` the proposal pass read under the candidates' guards and the
`unsupported_clauses` among them whose support is too wide for a group, an
all-cut one still bounding its support from below by one, the
clause `groups` proposed, the `probes`
run (narrowings of the closed root with a guard and a pattern decided, the
units' included), the probing `rounds`, the `refuted_patterns` (forbidden by a
refuted probe, or read off the clauses of the group, or of a group whose support
it contains, before probing, which runs none for them), the parity `rows` loaded with their echelon `rank` and the one-atom
`units` seeding the root, the `inexact_hulls`, the count `bounds` loaded (a table's least and
greatest allowed counts, a clique's, of pairwise exclusions from above or of
covering pairs from below, and the trivial bounds completing a partition), by side as `lower` and `upper`, the `families` whose double count
the walk compares, the preparations `root_refuted` (candidates decided stable
there, their walk one region) and the `work` charged to the search. A
preparation serves only its own candidate's query.

Under `--workers` above one the answer sets of the formula route
arrive in the schedule's order: the family is exact and each answer appears
once, but no order is promised, nor the same order between runs. Consumers
compare answer sets as sets, as the oracle comparison does.

`SemanticOutcome::selection()` identifies the family requested by the session.
`All` ranges over the original program; `Optimal` permits sound exclusion of
worse candidates. `Completion::Exhausted` therefore does not by itself identify
the unrestricted family, and an optimum proof does not prove that a consumer
retained every tie. `WorldView` owns both unrestricted enumeration and complete
capture; callers cannot attach an arbitrary vector to this evidence.

Objective presence is also semantic data. An absent objective is not an active
objective whose cost happens to be zero. Preserve the priority structure and
optional score in typed results and comparisons; flattening both cases to an
empty or zero vector can conceal a disagreement.

Unrestricted enumeration evaluates scores without retaining incumbents. Its
`scored_models()` can be positive while `incumbent()` is absent and
`retained_models()` is zero. Those fields describe objective-search retention,
not the number of answers in a `WorldView` or a consumer's own collection.

`SemanticOutcome::objective_work()` records cumulative accepted objective
preparation and scoring work, including refused attempts, even before any
incumbent exists and after an observer failure. It is independent of answer
selection and optional timing collection. An incumbent's `Optimization::work`
mirrors this account. Candidate-bound construction has a separate work budget.
With statistics enabled, JSON reports this receipt as
`statistics.objective_work`; it is `null` when no typed semantic outcome survives.
A preparation attempt can consume a small objective-work allowance, so detailed
scoring fallback receives only the remaining allowance.

## Check selection and complete capture

The next example uses `1{a;b}1.` with costs `1` for `{a}` and `2` for `{b}` at
priority `2`. Its `#show.` declaration hides both atoms from display. Every
library answer still contains its complete interpretation: two visually empty
answers are not one answer set.

| Operation | Requested family | Completed result in this example |
| --- | --- | --- |
| `Session::new` | Objective-selected answers | `{a}` at cost `1`; optimum proved |
| `Session::enumerate` | All original answers | `{a}` at cost `1` and `{b}` at cost `2` |
| `WorldView::collect` | All original answers, completely retained | The same two scored answers |
| Collection limited to one answer | All original answers | Typed failure retaining one checked answer |

Each operation starts a fresh session over the same admitted owner. The example
checks exact full interpretations and priority/cost pairs without depending on
enumeration order. It pins CPU execution and one-at-a-time batches to make the
small failure-accounting example easy to inspect.

```rust
# extern crate zetesis_solve;
# extern crate zetesis_core;
# extern crate zetesis_algebra;
# extern crate zetesis_themelios;
{{#include ../examples/selection.rs:example}}
```

Run it from the checkout root with:

```sh
cargo run --locked -p zetesis-solve --no-default-features --example book-selection
```

The failed collection has checked two models but retained only one. The second
model was already verified when the collection refused its storage, and the
iterator has not completed the final exhaustion step. Thus the failure carries
`verified_models() == 2` and `completion() == None`; its checked prefix cannot be
relabelled a complete one-answer world view. Larger batches can also retain
queued membership results in verification accounting before those answers are
scored or yielded. The retained answer's original input retains its owner.
The example uses `WorldViewFailure::into_parts()` to move that prefix and its
typed cause, original input and outcome together. This transfers ownership without
cloning answers or strengthening the incomplete evidence. `into_answer_sets()`
instead deliberately discards the cause and coverage context.

`Session::new` with an objective must finish its search phase before yielding
retained incumbents. Streaming all answers can release each answer after use;
complete collection retains the full family. With `K` answers and full payload
sizes `s₁, …, sₖ`, collection requires space proportional to their sum in addition
to the search engine and shared original input. `K` can be exponential in the atom
carrier. Objective selection retains incumbent ties under its separate limits;
the one optimum in this fixture does not bound the number of ties in general.

See the implementation contracts in
[`Session`](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-solve/src/session.rs),
[`SemanticOutcome`](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-solve/src/semantic_outcome.rs)
and [`WorldView::collect`](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-solve/src/world_view.rs).
The [world-view regressions](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-solve/tests/integration/world_views.rs)
cover additional search, scoring and storage failures. The
[source preparation example](source.md) separately checks empty and inconsistent
programs; neither an empty display nor a retained prefix decides inconsistency.

## Replace answer presentation

`AnswerRenderer` receives `AnswerView` callbacks one answer at a time, then a
borrowed `PublicationView`. Its optional `configuration(ConfigurationView)`
callback reports the selected backend, configured worker capacity and effective
grounding mode. The mode distinguishes eager, lazy, hybrid and an eager base
with host answer reconstruction. Selection does not establish completed work or
worker utilization. A later backend change can produce another callback. The
default emits nothing; a custom view decides whether to present these facts.
The controller evaluates `#show` in the themelios observation layer once per
yielded answer. Both `HumanRenderer` and
`JsonRenderer` consume that same typed `ModelView`: the complete interpretation,
selected original atoms, evaluated terms and optional priority/cost pairs remain
separate. An empty displayed projection never changes answer identity.

Library consumers can borrow evaluated `#show` terms with
`observation::Evaluation::symbols()` or take ownership with `into_symbols()`.
The latter moves the existing vector without copying terms or allocating new
storage. Read `statistics()` first if the evaluation's work receipt is needed.

`publish_prepared` accepts an admitted owner and `PublicationConfig`, containing
ordinary `SolveConfig`, observation limits and a `PublicationMode`. It needs no argument parser,
global stream or complete `WorldView` buffer. `run_with_renderer` and
`run_bundle_with_renderer` are source conveniences using the existing CLI options;
their `json` flag does not replace the injected renderer. The prepared entry
suppresses routine execution messages; warning diagnostics and typed failures
remain available.

`PublicationMode::Count` drains the selected full family, bypassing `#show`
evaluation and `#project` history. It delivers no answer callbacks and leaves
`Publication::models()` at zero: those are published model records. Pair it with
`CountRenderer` for a terminal integer and newline. The renderer publishes only
when the invocation has no failure or publication stop and semantic exhaustion
establishes `SemanticOutcome::complete_answer_count()`. Cancellation, resource
stops and failures produce no total. A writer or flush failure preserves complete
semantic evidence without acknowledging the summary.

`SessionBuilder::counting()` supplies the same writer-free policy: it clears
projection, requests exhaustive ordinary enumeration, and retains at most one
optimal representative while the existing incumbent counter counts all ties,
under inclusive bounds whatever `SolveConfig::optimum_search` selects.
Drain the session and read `complete_answer_count()` from its outcome. The method
returns `None` for incomplete or absent coverage, `Some(0)` for complete
inconsistency, and the exact full-family count after exhaustion. It also returns
`None` when a strict bound pruned the optimum's ties, as the default schedule's
does for a request of one optimal answer: `Optimization::ties_pruned` then
holds, and `tied_models` counts only the optimal models it met. The counting
policy uses the final answer selection at start, independently of builder call
order, and ignores projection requests. Search, scoring, memory and control
limits retain their usual effect; counting does not prove coverage before the
engine establishes it. An unavailable count is explained on diagnostics with the
typed stop reason, including cancellation before admission finishes.

`needs_stage_timings()` defaults to `false`. A custom renderer that needs coarse
host stages overrides it; a wrapper delegates the preference of the view it
wraps. The controller fixes this choice after `begin` succeeds. `HumanRenderer`
requests coarse stages for its default timing line without enabling detailed
phase clocks. `JsonRenderer` requests none; its optional statistics object may
be `null`, and any represented timing fields remain `null`, unless detailed
measurements are enabled through `SolveConfig::stats` or source options.
Renderer selection, including this preference, is independent of `Options::json`.
Available snapshots reach `PublicationView::phase_timings()`.
Configuration callbacks are measured as observation/output work, not solving.

The controller acknowledges a complete answer only after its renderer returns
success. A renderer can write into a supplied sink or accept typed data directly.
Failure after a partial write acknowledges no answer. Cooperative cancellation
remains a publication stop, independently of any established exhaustion or
optimum; a later writer failure remains a failure. Neither an accepted callback
nor `SummaryDelivery::Accepted` implies durability. The human renderer flushes
its terminal summary before returning `Accepted`; a flush error remains a typed
output failure. Other renderers leave flushing to their callers unless their
own contract states otherwise. The process still performs its final explicit
flush, and a successful later flush cannot clear an earlier publication failure.

The human renderer preflights one complete record under its byte ceiling. The
JSON renderer additionally retains a bounded document atom table; each invocation
starts fresh indices. Structural equality decides each atom's index, so equal
atoms of independent owners share one. The table copies each atom it spells once
and retains no answer. Once a canonical atom has been found, the table answers
its later occurrences by row-scoped identity instead of hashing the atom's
structure, for as long as something outside the table still holds the atom's
row scope: the owner whose rows name it. A row of a shared closed base is scoped
by the base's source writer, whichever descendant presents it; any other atom is
scoped by its own owner. Owners are found by hashing their identity, so a
lookup's cost does not grow with the number of owners; once the cached owners
have doubled since the last prune, a record begins by forgetting the owners
nothing else holds, whose atoms can no longer be presented — amortized constant
work per record, whether or not the consumer keeps its answers. Interleaved
closure workers therefore keep their identities across records. Answers with
reconstructed terminal definitions each bring their own descendant of one closed
base: the base rows they present keep one identity while that base lives, and
only the rows each answer appends leave the cache once that answer is
released. The public
`AtomTable::index` lookup is structural and records no identity. A refused record withdraws
the atoms it entered together with their identities. Custom renderers own their encoding
limits and any copies they retain. The controller retains no complete family
for presentation, although objective selection still uses the solver's
separately bounded incumbent store.

`SummaryStage::SearchFinished` preserves the human result and compact timing
summary before statistics are written. The command appends optional human tables
on stderr. That view cannot claim later reporting succeeded, and the callback is
not reached after a source or execution failure. The default `Finalized` stage,
used by JSON and custom renderers, includes attempted timings and later reporting
failures. The controller invokes the chosen terminal callback at most once; a
failed footer never replaces an earlier original cause.

This consumer inspects full and shown channels while retaining only two scalar
fields. It deliberately accepts typed records without producing text:

```rust
# extern crate zetesis_cli;
# extern crate zetesis_algebra;
# extern crate zetesis_themelios;
{{#include ../examples/answer-renderer.rs:example}}
```

Run the checked example with:

```sh
cargo run --locked -p zetesis-cli --no-default-features --example book-answer-renderer
```

See the [view contract](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-cli/src/view.rs),
[publication controller](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-cli/src/publication.rs)
and [bounded model views](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-themelios/src/observation/view.rs).

## Resource contracts

Each operation names the resources it bounds: source bytes, syntax depth, atoms,
substitutions, nodes, work, candidate occurrences, retained results or transport
storage. Zero is a real ceiling where those limits apply; it does not mean
unlimited. Work and storage limits are independent.

Ordinary sessions and the CLI use the shared `zetesis_solve::Resources` policy:
threads, a named memory allowance and optional cooperative cancellation or a
deadline. The CLI exposes `--threads`, `--memory` and `--time-limit` for these
controls. Mandatory cumulative work, decisions and candidate counts use checked
representation ceilings, rather than separate policy allowances. Work remains
in statistics; it is not elapsed time or a performance guarantee. Optional
fail-open analyses and bounded device dispatches retain their separate effort
limits.

Source admission, derived atoms, carrier storage, device batch bytes (with the
GPU tight support batch's own `max_tight_batch_bytes`), objective retention and
complete `WorldView` capture remain independently bounded.
The named memory allowances are not a process-wide RSS cap; requesting every
answer does not remove them. Standalone primitive limit types keep their
operation-specific defaults, and a library caller's explicit work, decision or
candidate allowance still yields an interrupted prefix when exhausted.

The [streaming regression](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-solve/tests/integration/streaming_defaults.rs)
checks every full answer for independent selections on a 24-vertex path against
an independently generated bitmask family, using both automatic specialization
and the general countermodel oracle. Both complete under ordinary solve defaults.
A separate bounded run gives the general oracle half its measured complete
search-work count and checks that it reports an interrupted prefix. The test
releases each answer after checking its identity; it does not collect a
`WorldView` or bypass that type's retention limits. This checks completed
enumeration and explicit interruption without a running-time claim or a change
to answer-set semantics.

### Cancellation and deadlines

[`zetesis_algebra::Cancellation`](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-algebra/src/cancellation.rs)
carries shared cancellation and an optional absolute deadline. `Session` owns
solving; callers pass this value to the session and can cancel it through a clone.
`Cancellation::default()` sets no deadline. `with_deadline(Instant)` starts no thread
and never fails; polls read the clock once every 64 polls per thread.
Clones observe the same flags, and `poll()` reports `Stop::Cancelled` before
`Stop::Deadline` when both apply.

Repeated polls can retain `Cancellation::polling()`'s borrowed
`CancellationPoll` view. Preparing the view resolves the token's flag references
and slot identity once, without allocation or reference-count updates. Each poll
still reads the live flags in the same order. The view borrows the token; it
neither owns a run guard nor extends a deadline. A locally polled meter
retains this view for its repeated polls; a reserved meter delegates control
observations to its caller-owned account.

Metered operations charge work per formula node or edge against a local work
limit and observe control at metered boundaries: before their first charged
operation and at least once every `zetesis_algebra::POLL_INTERVAL` (256) charged
operations thereafter, so at most 255 further charged operations follow a
requested stop. A refused work charge observes control first, and each operation
settles its outcome at its exit: when it would report a resource refusal (work,
storage, a named ceiling, a size the host cannot represent, or an allocation), it
observes control and reports an observed stop instead. A stop observed at that
exit therefore takes precedence over every resource refusal; errors about the
program's shape, identity or invariants are reported as found. These operations
are original and frozen formula evaluation (with the exhaustive reference check
and native aggregate eligibility), the tight, positive and stratified
certificates, support construction, partition construction and restriction
emission, and static closure checks. Each charges a `zetesis_algebra::Meter`, which
carries the cadence, and runs inside `Cancellation::metered`. That scope settles
the outcome where the operation returns with its error type's `Refusal`
classification; none of those operations can skip the precedence.

Grounding's cumulative work account uses the same 256-unit cadence through
`zetesis_algebra::poll_due(charged, amount)`. Its controlled scopes are charged
formula preparation, source classification and exact evaluation, instantiation,
terminal partition and admission, shared constraint-checker preparation, each
model or region check, each consequence pass, and each answer reconstruction.
Every scope observes at entry and exit. Exit settlement preserves a resource
refusal's own source site and original-program envelope. A shape, identity,
capability or semantic evaluation failure retains its original meaning.
Independent theory validation charges no grounding account and keeps its
existing failure order.

A grounding charge observes when its admitted range contains a zero-based
multiple of 256, and before refusing its work ceiling. A zero charge counts and
observes nothing. Explicit `poll` calls precede multi-element work with no
internal control hook; `absorb` records the nested operation's completed work
before observing a crossed boundary. Single-atom catalog operations are bounded
cooperative intervals. Finite-table zero callbacks mark observation points;
grounding's callback leaves them unobserved and carries the cadence on positive
charges. A resource refusal at such an allocation boundary is settled at the
controlled exit. Completed results and receipts are unchanged. Interrupted work
can include up to 255 further admitted units, plus an operation already in flight.
A completion exit reports a stop it observes there; a stop arriving after that
observation requires a later caller observation.

A metered operation that runs another's body passes it its own meter. The
positive and stratified certificates evaluate original truth this way, so the
evaluation's work counts toward the certificate's limit, the cadence continues
through it, and the certificate's exit settles both. Restriction emission lowers
cardinality bounds through aggregate lowering, an operation of another
arrangement that polls before every step. The lowering runs under the smaller of
the meter's remaining allowance and its own per-translation ceiling, and the work
it reports is counted when it returns. A lowering refused at either ceiling is
reported as its own refusal, with the work it did; refused at the remaining
allowance, that work brings the count to the limit. A lowering that overran its
allowance is counted up to the limit and refused as the emission's work limit.
So a refusal of the meter's own limit, by a charge or by an overrunning
lowering, leaves the count at the limit.

Narrowing uses the same `Meter` with a borrowed `zetesis_algebra::Quota`: permits
arrive at most `NARROWING_BATCH` (`POLL_INTERVAL`) at a time. A quota
that polls control does so when it grants a batch; the solver's quota observes
control before every grant, so a requested stop takes precedence over its
exhausted allowance. The library's fixed-ceiling route (`Narrower::narrow_known`,
`Narrower::narrow_frozen_known` and `producers`) has no quota: it observes
control once, before its first read, and refuses its ceiling without observing
control again. Its unpolled local meter keeps that boundary.

`Meter::within` runs an optional operation on the same meter under a source's
remaining work allowance. It returns `None` without calling the operation when
that allowance is zero, and converts only its own marked source exhaustion to
`None`. Other typed failures propagate. Every returned outcome deducts the
performed-count difference from the source remainder; unused global grants stay
with the meter. A nested scope debits each containing allowance, and equal
nested ceilings belong to the inner scope. The callback must retain the meter's
identity and propagate a refusal before attempting further work. Ordinary
unwinding does not manufacture a reusable completed receipt or refund a bounded
operation whose actual work was never returned.

While scoped, `remaining` and a local meter's `limit` expose the effective bound.
Leaving the scope adds no poll, reservation or refund. Its metadata is part of the
shared Meter's stack layout even when no optional scope is active, so that owner
cost also applies to Full, Off and Used callers. Pure receipt helpers such as
`Meter::check_receipt` construct no Meter and do not acquire this state.

Reserved operations return `Failure::Refused(error)` for the caller's original
typed error and `Failure::Stopped(stop)` for a local stop. The solver returns
caller errors unchanged, including storage sizes and limits. Every completed or
failed attempt retains its performed prefix and refunds only known unused
permits; publishing that receipt does not charge the account a second time.
A bounded operation that panics has returned no actual-work receipt, so its
outstanding reservation is conservatively consumed. Nested helpers share the
meter; they do not add another refund or exit-settlement boundary.

Coarser operations, such as objective reduction, search decisions
and aggregate lowering, still poll before every charged step. A computation that
completes between two boundaries may return its complete result before observing
a stop requested since its last observation; static closure checks and partition
construction and grounding's controlled scopes poll again before returning a
completed result.

Cancellation is observed at cooperative polling boundaries, not by forcibly
terminating arbitrary work. A future deadline owns a timer that sets an expiry
flag and retires then or when the last clone drops. Polling reads shared flags
without reading the clock. An already-started bounded static compilation is not
preemptible; session setup polls before it and subsequent work polls again. A
deadline is therefore not a hard process-kill guarantee.

For a reusable interrupt handle across separate runs, `CancellationSlot::open`
returns a `CancellationRun` guard. Keep the guard until that run ends and clone
its `cancellation()` token for preparation or workers. Each opening gets a fresh
identity. Opening again, clearing the slot or dropping the guard stops the old
tokens; an old guard cannot stop a newer run. Cancelling an idle slot has no
effect on a later run.

A slot cancellation makes at most one atomic update, without allocating or
waiting. Tokens from a slot add one atomic membership read to ordinary polling.
Deadlines retain their existing timer and retirement costs. Slot identities never
wrap: exhausting them returns `CancellationSlotError::GenerationExhausted`
without changing the current run.

For Rust consumers migrating from the previous API, `Cancellation` replaces
`Control`, and operations named `with_control` or ending in `_with_control` now
use `with_cancellation` or `_with_cancellation`. Update imports, named fields and
calls; no compatibility alias is retained. The cancellation/deadline behavior is
unchanged.
Typed interruption variants named `Control` that wrap broader stop reasons,
and existing serialized control codes, keep their own meaning.

The installed CLI maps `--time-limit DURATION` to this `Cancellation`.
The duration accepts nonnegative whole seconds, or a whole number with `s`, `m`
or `h`, measured from completion of input loading. Zero requests an immediate
stop; omission sets no deadline.
`--stats` reports the requested process duration. A deadline during search leaves
its coverage incomplete. A later deadline during publication preserves already
established coverage. Either stop exits with code 3, in both human and JSON output.
Input, device and output errors remain distinct failures. Source loading,
frontend operations, blocking output and a running device kernel are not
preempted. Rust library consumers construct and supply their own `Cancellation`;
the process option does not replace an explicitly supplied library value.

Admission limits also do not retroactively bound vectors constructed by the
caller. A documented logical payload budget excludes what its contract names,
such as allocator bookkeeping or worker threads. It must not be reported as
process RSS. Read the operation's own limit type rather than assuming one global
memory bound covers the entire solver.

## Views and failures

Use `Session` when the consumer wants semantic values and owns its presentation.
Use `zetesis_cli::run_finalized` when it wants the ordinary source driver and an
injected output sink. Its finalized result is `Result<PublicationOutcome,
PublicationFailure>`. `PublicationOutcome::Completed` carries a
`PublicationReport`, separating semantic evidence from
`Publication`. A writer failure can coexist with already established exhaustion;
it cannot retract that proof, and it cannot claim a partially written record as
fully published. `PublicationFailure` preserves the original cause and available
semantic, publication and timing evidence. The solver library's `SolveFailure`
retains only execution cause, original input, semantics and timings. Its owned
decomposition allows a consumer to preserve those values in its own failure
representation without constructing new semantic evidence.

`PublicationOutcome::Stopped` carries the original control reason, its
publication phase, the semantic snapshot, and complete record/summary counts.
Observation stops also retain their located observation evidence. A cooperative
stop does not itself invalidate the writer; the adapter attempts an incomplete
footer, whose write can independently fail. JSON keeps semantic
`completion` and `optimization.optimal` unchanged and adds `publication_stop`;
its overall `status` is `incomplete`. For example, cancellation between proved
optimal ties can leave `completion: "exhausted"`, `optimal: true`, and fewer
published ties. It does not establish complete delivery.

The process returns exit 3 for a cooperative publication stop and exit 2 for a
writer failure. The finalized API retains a preceding publication stop separately.
A subsequent process flush failure returns exit 2 and emits a flush diagnostic;
that process boundary has already mapped the publication outcome to an exit code.
A partial record is never counted. Encoding/resource refusals remain actual
failures, distinct from a cancellation or deadline.

The finalized API now returns the outcome enum. Match `Completed` or `Stopped`,
or call `semantic()` and `publication()` for their common evidence. `report()`
returns an optional legacy report. `PublicationOutcome::into_legacy()` is the
explicit adapter used by `run` and `run_detailed`: it maps a cooperative stop to
`RunError::PublicationStopped` while preserving semantic and partial-report
metadata. Those convenience APIs retain their original return shapes.

The driver retains one semantic snapshot and separate publication and timing
state. Legacy reports, statistics and JSON are derived views; their fields are
not copied back into the session's evidence. A successful legacy `Report`
requires an established completion classification. Requesting it before that
point is a typed driver protocol failure. Partial views retain absent completion
without substituting exhaustion or a logical interruption. Mutating a detached
compatibility report cannot change the retained semantic outcome.

The CLI's `--json` output is a versioned view. The document spells each atom
once, in the record that first holds it; a record refers to its full model and
its shown atoms by index into the document's atom table, and shown terms and
costs stay per record. Human output and JSON do not
define different solving modes. Applications should consume typed library
values or the JSON contract rather than parse styled answer lines.

The default human summary reports the selected configuration and coarse elapsed
time. Eager grounding and solving have separate intervals; lazy source work
occurs within membership and is reported together with solving. Human `--stats`
adds nonitalic tables after this summary, reporting requested policy separately
from observed execution and distinguishing unavailable measurements from zero.
Host intervals around device calls include transport, waits and readback.
Enabled session elapsed time can include the consumer's delay between pulls;
active solving spans do not include that delay. These scopes matter when using
the same library in a server or comparing it with a command-line run.

The compact human work table projects retained accounting without collecting
extra counters. Its formula region reading work is a search-work subtotal;
closure work covers completed checks and omits stopped-check partial work.
GPU submissions do not imply a decoded result, and only decoded primitive work
is shown. Eager rule/table rows cover rule instantiation. The typed statistics,
JSON and compatibility record views retain the complete counter catalog.

Closure sessions expose `SemanticOutcome::candidate_statistics()` separately
from membership results. These counters report necessary source restrictions,
their preparation and traversal work, and skipped impossible binary intervals.
An interval can contain several seeds; it is not an examined-candidate count.
Prepared and peak copied payload bytes exclude allocator and index overhead and
are not process memory. The peak includes temporary restriction templates.
Failed preparation retains its work but has no completed preparation footprint.
The CLI exposes the same fields as `statistics.candidate_restrictions` in JSON.
The ordinary resource policy derives candidate storage from `--memory` and
keeps cumulative restriction work as a checked statistic. Bounded library
callers can set `SolveConfig::max_candidate_bytes` and `max_search_work` directly.

`statistics.search.candidate_regions` says whether the region search's support
cut applied. Every proposed interpretation still needs membership checking
against the original theory and its frozen reduct.

`statistics.search.parity` and `statistics.search.cardinality` describe checked
arithmetic preparation and candidate-region inspection for that same original
owner. Their preparation fields record
source rows, preparation status, root refutation and retained storage; parity
also records rank, row additions and root units. Cardinality distinguishes
candidate family attempts from checked families. An unprepared stage is distinct
from one that ran and found no useful rows. A root refutation can report zero
visited regions because it precedes traversal.

Each object's `preparation_work` is partitioned by `phases`: source recognition,
independent provenance checking, row reduction, family discovery, independent
candidate checks, incidence indexing and root seeding. These are disjoint parts
of work already included in candidate reading work and search work. A declined
or failed preparation retains its executed prefix; its published retained bytes
are zero. `preparation_bytes` is the maximum shared named storage request through
that stage, including a refused request, not process memory. Shared peaks are
not additive.

`statistics.search.root_images` separately reports the optional original-root
image transaction. Its `preparation_work`, `copying_work` and `closure_work` are
performed work already contained in candidate reading/search work, not additional
totals to add to them. `peak_bytes` is the shared named-storage requirement
high-water through this attempt, including earlier live owners and refused
requirements; it is not incremental allocation, actual RSS or an additive peak.
`completed_rounds` excludes an interrupted or absorbing partial round.
`applied_cuts` includes decisions made in a private root that may later be
discarded. Likewise, `root_refuted` records a completed semantic contradiction
even if a later publication charge refuses. Consult this transaction's `status`
and the enclosing preparation result to determine publication; neither field
alone establishes a retained seed, exhaustive enumeration or solve completion.
An absent receipt is unavailable, not a measured zero. A declined image attempt
can coexist with an earlier complete parity/cardinality preparation. When
candidate passes are combined, work, completed rounds and applied cuts accumulate
with saturating addition, and the peak is their maximum; status, groups, pairs
and `root_refuted` describe the latest pass.

Root preparation can seed the candidate walk with proved units or refute its
root. The default candidate walk skips per-region parity and cardinality
inspections. Its `region_passes`, `refuted` and parity `forced` counters are
therefore zero even when root preparation reports a positive rank or a checked
family. The inner countermodel walk reports its own preparation under
`statistics.search.reduct_query_regions.preparation`.

Each object's `region_passes` counts completed runtime inspections, including
unchanged and refuting inspections. Repeated inspections of one region count
separately. `refuted` counts runtime semantic refutations, excluding preparation
refutations and typed failures. Parity's `forced` counts fresh held or cut
decisions applied by runtime inspections; preparation's root-unit count is
reported separately. A failed inspection keeps
its performed work and applied decisions, but adds no completed pass or
refutation. Copying arithmetic knowledge contributes ordinary candidate work,
not an inspection. These fields describe candidate-generation activity; they
do not imply that arithmetic ran on the device or in frozen-reduct checking.

`CompletionAccounting` reports requested workers and the greatest concurrency
selected at preflight. This selection alone does not mean a candidate entered
execution. `requested_scratch_bytes` records the greatest minimum envelope;
`peak_scratch_bytes` records retained query-vector and map entry capacities plus
the conservative transient/result allowance. Reservation can exceed the minimum request.
If the resulting capacity exceeds `max_completion_scratch_bytes`, the attempt
refuses before candidate work and can report a peak above the ceiling with zero
entered slots. Both byte counters exclude allocator and hash-table control
overhead, thread stacks, the original theory, the candidate cursor and GPU
storage. Neither counter measures RSS. These fields are preserved in failed
attempts and in the CLI's JSON completion statistics.

## Diagnostic writer boundaries

The CLI's injected diagnostics writer receives each execution-detail record
(metadata, information and execution observations, plus lines from the `test`
workflow) in one `write_all` call. A styled source diagnostic uses one call for
its heading, one per rendered line and one for its closing newline. A plain
source diagnostic keeps its prefix and rendering fragments separate, followed
by one call for its final newline. The statistics report remains one unit.

The emitted bytes are unchanged. A writer that fails by byte position retains
that boundary; a writer that fails by call content sees the complete units.
If rendering a record or statistics report fails before writing, the operation
returns `io::ErrorKind::Other` without writing that unit, rather than panicking.
A `write_all` call can still partially write before returning an error; one call
does not guarantee atomic publication.

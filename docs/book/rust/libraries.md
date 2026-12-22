# Library reference index

Start with [Getting started with the library](getting-started.md) for dependency
setup, then [Programs, answers and queries](agent.md) for the public `zetesis` API.
For direct control of native preparation and execution, the complete
[session example](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-solve/examples/solve.rs)
prepares source through `zetesis_themelios`, consumes checked answers from a
`zetesis_solve::Session`, and inspects its final outcome. From a checkout, run
`cargo run -p zetesis-solve --example solve --no-default-features`.
Use the tables below to find a specific capability.

## Applications and source programs

| Task | Public library entry points | Guide |
| --- | --- | --- |
| Construct canonical ASP and use upstream solve/query vocabulary | `zetesis::{Program, Symbol, program, syntax, analysis, solve, query, prelude}` | [Facade](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis/README.md) |
| Solve and query a canonical knowledge base | `zetesis::{Solver, Config}`, `zetesis::solve::agent::Agent`, `zetesis::query::AgentReading` | [Programs, answers and queries](agent.md) |
| Admit ASP source | `zetesis_themelios::{prepare_formula, admit_formula}` and bundle counterparts | [Source preparation](source.md) |
| Build a bundle from bytes already read, reading no file | `zetesis_themelios::{SourceBundle::load_sealed, SealedSources}` | [Source preparation](source.md) |
| Evaluate a closed term read outside a program, such as a contract claim | `zetesis_themelios::{closed_value, ClosedTermError}` | [Source preparation](source.md) |
| Name the constants a bundle defines or binds | `zetesis_themelios::SourceBundle::constant_names` | [Source preparation](source.md) |
| Prepare or admit a logical formula program | `zetesis_themelios::{prepare_program_formula, admit_program_formula, ProgramAdmissionOptions, PreparedFormula, ProgramSite}` | [Typed formula preparation](source.md#prepare-a-logical-formula-program) |
| Configure ordinary resource policy | `zetesis_solve::Resources` | [Sessions](sessions.md) |
| Solve admitted input | `zetesis_solve::{PreparedInput, Session, SessionBuilder, SolveConfig}` | [Sessions](sessions.md) |
| Count full answer sets or optimal ties | `zetesis_solve::{SessionBuilder::counting, SemanticOutcome::complete_answer_count}` | [Counting](outcomes.md#replace-answer-presentation) |
| Collect a complete native family | `zetesis_solve::WorldView::collect`, `SessionBuilder::collect`, `WorldViewLimits` | [Completion and output](outcomes.md) |
| Decide a world-view question without collecting the family | `SessionBuilder::{known, possible, cautious, brave, answer}`, `WorldViewDecision`, `WorldViewVerdict`, `QueryAnswer` | [Deciding questions over the world view](sessions.md#deciding-questions-over-the-world-view) |
| Answer a ground query or list a query's bindings over a complete family of answer sets | `query::{answer, bindings, BindingLimits, Literal, Pattern, PatternNode, Part, Bindings, QueryError}` | [Questions over a complete family](sessions.md#questions-over-a-complete-family) |
| Collect a complete family with each answer set's display, counted per display, with the optimum's cost | `shown_family::{ShownFamily, ShownLimits, ShownError}`, `ModelView::shown_values`, `Atom::shown_value` | [Questions over a complete family](sessions.md#questions-over-a-complete-family) |
| Read a corpus program's contract and judge each claim as elenctic 1.1.0 does | `zetesis_corpus::contract::{read, Contract, Claim, Reading, ContractError}`, `zetesis_corpus::check::{judge, Judgement, CheckError}` | [Questions over a complete family](sessions.md#questions-over-a-complete-family) |
| Run a corpus batch and judge every program's contract | `zetesis_corpus::test::{run, Request, Report, CaseResult, Outcome}`, `test::view::{table, json}`, `examples::load_sources` | [Validation](../reference/validation.md) |
| Inspect an answer or interpretation | `AnswerSet`, `zetesis_core::{Interpretation, Model}`, `catalog::{AtomRef, TermRef}` | [Interpretations and atoms](models.md) |
| Evaluate costs and source displays | `zetesis_objective`, admitted-owner observation APIs | [Costs and shown terms](costs-and-output.md) |
| Observe execution without parsing statistics text | `ExecutionObserver`, `SolveMeasurements`, `SemanticOutcome` | [Observations and measurements](measurements.md) |
| Publish answers through a custom view | `zetesis_cli::{publish_prepared, PublicationConfig, AnswerRenderer}` | [Answer presentation](outcomes.md#replace-answer-presentation) |
| Reuse test, benchmark and presentation workflows | `zetesis_validation`, `zetesis_bench`, `zetesis_presentation` | [Command workflows](workflows.md) |

The `zetesis` facade re-exports canonical themelios types and forwards all nine
construction macros through its own runtime, including under a Cargo rename.
Its `Solver` supplies the native CPU backend through `zetesis-engine`. The solve
and query modules expose the upstream contracts and readings. Construction does
not establish native engine support; each grounding route retains its admission
limits.

`zetesis-themelios` admits source text and canonical logical programs. A native
session consumes prepared input and does not parse source or choose another
admission profile after a refusal. The upstream construction and analysis APIs
retain the contracts documented in the themelios manual.

## Logical values, candidates and relations

| Task | Public library entry points | Contract or example |
| --- | --- | --- |
| Share admitted template components | `TemplateCatalogBuilder`, `TemplateCatalog`, `TemplateRow`, `PatternRef`, `TemplateTerm` | [Canonical ownership](../architecture/ownership.md) |
| Read or explicitly export canonical values | `catalog::{AtomRef, PredicateRef, TermRef}`, `TermRef::nodes`, `TermRef::write_with`, `AtomRef::to_atom` | [Borrowing and explicit copies](models.md#borrowing-and-explicit-copies) |
| Build typed vocabulary without a program or atom population | `catalog::{VocabularyBuilder, Vocabulary}` | [Scoped term workspaces](models.md#scoped-term-workspaces) |
| Retain scoped bindings and selected roots | `catalog::{CatalogRead, TermRead, TermKey, TermAssignment, AssignmentSlice, TermSet}` | [Scoped term workspaces](models.md#scoped-term-workspaces) |
| Decide each predicate of one vocabulary once | `catalog::{CatalogRead::predicate_mask_with, PredicateMask}` | [Scoped term workspaces](models.md#scoped-term-workspaces) |
| Key values by canonical atom identity per row scope | `catalog::AtomIdentityMap` | [Scoped term workspaces](models.md#scoped-term-workspaces) |
| Construct derived terms over immutable input owners | `catalog::{DerivedTerms, DeclaredConstructor}` | [Scoped term workspaces](models.md#scoped-term-workspaces) |
| Look up complete typed atoms | `Model::lookup`, `AtomIndex`, `CatalogIndex`, `AtomLookup`, `AtomPattern::key`, `BindingView` | [Checked lookup example](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-core/examples/README.md#checked-atom-lookup-probe) |
| Build an append-only atom catalog | `atom_registry::{AtomRegistry, CommittedAtoms, AtomAppender}` | [Catalog construction](models.md#building-a-catalog-during-grounding) |
| Intern content and order identities under explicit work, control and byte boundaries | `zetesis_core::intern::{ContentInterner, ContentOrder, Id, Handle, Generation, Storage, Control, ControlledFailure}` | [Native content ordering](models.md#controlling-native-content-ordering), [content-order law](https://github.com/GregoryGelfond/zetesis/blob/main/proofs/Zetesis/ContentOrderInterning.lean) |
| Select equality matches in one relation | `zetesis_core::relation::{Relation, Query, Selection, Mask}` | [Core relation API](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-core/src/relation.rs) |
| Restrict rows and project finite domains | `zetesis_core::table::{Table, Domain, Selection}` | [Finite tables](finite-tables.md) |
| Inspect source domains and keyed relations | `zetesis_domain` | [Source preparation](source.md) |

Atoms retain signed predicates, argument order and typed values. Dense positions,
query masks and indexed tokens belong to their exact owner; equal lengths or
printed values do not make them interchangeable. Constructing a model or finding a
row does not establish answer-set membership. See
[ownership and reuse](../architecture/ownership.md) for these boundaries.

## Membership and execution

`zetesis-algebra` is the bottom execution layer and depends on no workspace
crate. It owns cancellation, regions, word operations, the scalar walk and the
generic frontier. Source tables belong to `zetesis-core` alongside their typed
relations; the semantic solver libraries retain theory and answer-set meaning.

| Task | Public library entry points | Guide |
| --- | --- | --- |
| Build finite formulas and check membership | `zetesis_ferraris::{Theory, FormulaParts, NodeView, Interpretation, check}` | [Finite reducts](reducts.md) |
| Reuse original truth or a frozen reduct | `EvaluationWorkspace`, `FormulaEvaluation`, `FrozenReduct` | [Finite reducts](reducts.md) |
| Use checked formula specializations | `zetesis_ferraris::{PositivePlan, StratifiedPlan, TightPlan, TightWorkspace}` | [Formula plans](sessions.md#formula-membership-plans) |
| Cover and narrow candidate regions | `zetesis_algebra::{partial_interpretation::PartialInterpretation, search::Search}`, `zetesis_ferraris::{Narrower, producers}` | [Exact execution](../architecture/execution.md) |
| Share packed word operations | `zetesis_algebra::words` | [Exact execution](../architecture/execution.md) |
| Share parallel frontier protocols | `zetesis_algebra::search::frontier::Frontier` | [Parallel walks](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-stable/README.md#walking-the-tree-with-several-workers) |
| Enumerate formula answers and complete reduct queries | `zetesis_stable::{StableModels, check, CompletionExecutor}` | [Sessions](sessions.md) |
| Check an admitted program's streamed constraints over candidate regions | `zetesis_stable::StreamedConstraints`, `StableModels::set_streamed_constraints` | [Hybrid formula sessions](sessions.md#hybrid-formula-sessions) |
| Produce parallel candidate batches | `StableModels::with_region_producers`, `next_batch_with_completion` | [Formula plans](sessions.md#formula-membership-plans) |
| Share device resources | `zetesis_wgpu::GpuContext`, `GpuFormulaProfile`, `ExecutionResources` | [Device ownership](../architecture/ownership.md#device-resource-scope) |
| Select relation masks on a device | `zetesis_wgpu::GpuRelationExecutor` | [Relation selection](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-wgpu/README.md#immutable-relation-selection) |

`zetesis_algebra::words::Words` wraps existing packed storage or a borrowed slice
without allocating, normalizing tails or acquiring semantic owner identity.
Region and interpretation owners retain their logical extents; interpretations
also retain the exact theory. The same primitive home supplies 64-bit membership
and ascending bit traversal, numeric 32-bit halves, and 32-bit borrowed table
intersection. Each caller retains its allocation and work-admission contract.

`PreparedInput` borrows a coherent formula, hybrid, terminal-definition or
certified source owner. Keep the theory, atom catalog, objectives and source
observations from the same admission together. Borrowing a prepared owner does
not repeat admission or choose a different representation.

Prepared resources can share immutable data and reusable storage. Candidate
truth, search coverage and resource budgets remain local to the computation.
Device primitives have explicit capability, limit and failure contracts; enabling
a feature or selecting a device does not establish that work ran there. Every
answer set a session returns is decided by zetesis's own reduct check.

## Validation, measurement and presentation

| Task | Public library entry points |
| --- | --- |
| Check fixed backend examples through a command | `zetesis_validation::backend_check::{Request, run}` |
| Capture a bounded child process | `zetesis_validation::process::{Invocation, Limits, invoke_with_cancellation}` |
| Read a regular file within a byte ceiling | `zetesis_validation::files::read` |
| Admit a tool's release by its floor | `zetesis_validation::release::{Release, parse_floor_file}` |
| Measure a bounded corpus schedule | `zetesis_validation::performance::{command::run, matrix::Request}` |
| Derive a compact campaign view | `matrix::Report::summary` |
| Compare retained measurements | `zetesis_validation::performance::series::{read_compare, compare}` |
| Render human tables with explicit styling | `zetesis_presentation::{Table, Row, Column, Layout, ColorMode}` |
| Check proof records and coverage policy | `zetesis_maintenance::{proofs, coverage}` |
| Execute and retain a fresh proof check | `zetesis_maintenance::proofs::capture::capture` |

The [workflow guide](workflows.md) explains typed requests, results and views.
Executable comparison workflows intentionally launch solver children; ordinary
embedded solving does not. Validation and maintenance are separate from the
semantic solver libraries. Record checks, physical tests and Lean proofs have
different scopes; none alone certifies the complete Rust/WGSL implementation.
See [validation](../reference/validation.md) and
[proof correspondence](../lean/correspondence.md) before extending those claims.

## Shared primitive ownership

Direct callers of the former `zetesis-cpu` package use `zetesis-algebra`.
The move preserves primitive behavior, typed failures and receipts; it does not
replace the reduct check or change the available execution backends.

| Former owner | Current owner |
| --- | --- |
| `zetesis_cpu::{Cancellation, Stop, Meter, Metered, poll_due}` | Same names in `zetesis_algebra` |
| `zetesis_cpu::regions::{Region, Narrowing}` | `zetesis_algebra::partial_interpretation::{PartialInterpretation, Narrowing}` |
| `zetesis_cpu::regions::{Traversal, Counting, Visit, RegionStatistics}` | `zetesis_algebra::search::{Search, Candidate, RegionStatistics}`; `Counting` is removed, and a walk splits every open region |
| `zetesis_core::packed` | `zetesis_algebra::words` |
| `zetesis_cpu::table` | `zetesis_core::table` |
| `zetesis_solve::Subject` (also re-exported by `zetesis_cli`) | `zetesis_solve::Original`, also re-exported as `zetesis_cli::Original` |
| `zetesis_themelios::ProgramSubject` | `zetesis_themelios::ProgramOriginal` |
| Original-input result fields and accessors named `subject` | `original` |

`Original` retains the session's immutable source or theory identity.
`ProgramOriginal` identifies the program, part or statement retained by an
admission failure. Result owners and typed failure wrappers expose this
evidence through `original`; `FormulaFailure::original_program()` still
returns the whole retained program. These names do not change
`OriginalSubject`, `FrozenSubject` or the class-indexed narrowing subjects.

The scalar walk's type is `Search`; there is no old-package forwarding crate.
`zetesis_stable::RegionFrontierStatistics` keeps its public fields and now
re-exports the shared frontier's statistics. The schedules use the shared
`search::inspect` classifier and retain their receipt and publication boundaries.
These operations and the separate `Reduction`/`Verdict` interface are described
below; moving their namespaces alone establishes none of their contracts.

`zetesis_algebra::reduction::Reduction` combines pure values: `All` and `Any`
combine Booleans, tuple products combine both coordinates, `CheckedSum` records
exact nonnegative sums or overflow, and `Minimum` selects a value under its
lawful-order contract. `Verdict` separately carries accepted absorption,
completion, emptiness or a typed undecided result. The `reduction::sets` cursors
refine intersection and union on finite occurrence streams; they introduce no
set owner and leave canonical `Model` construction and its failures with the
caller. None of these value operations proves membership, coverage or optimality.

### Candidate and countermodel knowledge

`Narrower::knowledge()` constructs `Knowledge<AnswerSetsSought>` for original
formula narrowing, restrictions and objective bounds.
`Narrower::frozen_knowledge()` constructs `Knowledge<Countermodels>` for a
candidate's frozen reduct. The markers are sealed types from `zetesis_algebra`;
the two knowledge types cannot be substituted for one another.

Direct callers of frozen narrowing must use `frozen_knowledge()` and explicitly
name `Knowledge<Countermodels>` wherever they store its result. The default
`Knowledge` parameter remains `AnswerSetsSought`. Each value still belongs to
the narrower that constructed it; the class marker does not authenticate that
runtime owner. `NarrowingScratch` retains its worker-owned allocations, while
frozen execution borrows only the common scratch and cannot read learned rows.

### Region intervals and walk entries

`PartialInterpretation` contains the atom universe and its held/cut masks. Equality compares
that interval; selection policy is carried by `partial_interpretation::Pending<S>`, with the
caller's lineage state. `Pending::prefer` records an open atom, `split_atom`
rechecks it after narrowing, and `split_with` clears it in both children.

`Search::next` borrows the complete entry. `Search::surrender` transfers pending
entries, including preference and state; resume them through `with_entry`, or
`with_narrowed_root` when their closure is already established. A `Candidate`
carries each leaf region and its state to its consumer, where split policy is no
longer needed.

`search::inspect` is the shared allocation-free classification after narrowing:
refuted, fully decided, or split on an open atom. Scalar, parallel, slate and
published countermodel paths use it. The schedules keep their own receipt
publication and capacity admission; the classifier neither checks answer-set
membership nor declares a leaf accepted.

`Frontier::publish_split_with` reserves queue capacity while retaining the parent,
then constructs the children only after admission. Failure returns the original
typed error and that parent, with its preference and state intact. One queued
child and one child kept in hand still increase unresolved work by one.
`Frontier::requeue` likewise returns the entry on refusal. The scalar walk keeps
its parent for retry or surrender. Concurrent schedules retain returned owners
until they commit the terminal stop, then may deliberately abandon them; such
cleanup is not resolution or exhaustion and does not promise failed-search resumption.

Ferraris's fixed-ceiling and quota narrowing calls return one
`NarrowingAttempt`: inspect `result`, account `statistics` even on failure, and
install a completed `preferred` atom in the entry only after success. `None`
leaves existing policy untouched; it accompanies propagation-only attempts,
refutations and failures. A failed attempt's partially closed knowledge retains
the abandonment contract documented on `Narrower`.

## Migrating from 0.5.0

The changes below affect direct library callers. Source syntax is unchanged;
aggregate admission and execution/resource behavior are described in the
[language reference](../reference/language.md#numeric-boundaries-and-refusal-meaning)
and [resource contracts](outcomes.md#resource-contracts).

| Previous use | Migration |
| --- | --- |
| `zetesis_core::Program`, its fact/carrier owners, or relational admission | Use `prepare_formula` for source or `prepare_program_formula` for a canonical logical program, then choose eager or hybrid grounding. The relational compiler and its errors have been removed; shared limits remain in `AdmissionOptions` and `ProgramAdmissionOptions`. See [source preparation](source.md). |
| Matching `DomainObservation::Inapplicable` or reading its former `Analyzed(&Analysis)` payload | Remove the `Inapplicable` arm. `Analyzed` carries `NumericAnalysis`: use `analysis()` for bounds/statistics, `catalog()` for canonical keys, and `arguments()` for predicate coordinates. Finite-guard applicability is separate; see [domain observation](source.md#optional-numeric-analysis-and-domain-guards). |
| Exhaustive `zetesis_ferraris::NodeView` matches | Handle `Threshold` and `ExtremumCut`. Formula storage now includes shared numeric arenas; preserve them when copying. See [finite formulas](reducts.md#numeric-formula-storage). |
| Exhaustive `zetesis_ferraris::AdmissionError` matches | Handle `ThresholdShape`, `ThresholdMeasure`, `NumericShape`, `NumericDomain`, `OrdinalRank` and `OrdinalCut`. These distinguish numeric shape/measure refusals from allocation and configured limits. |
| Calling `zetesis_ferraris::Knowledge::preferred_atom_reserved` | Pass the theory's `&Narrower` first, the index the knowledge was closed with, and `&ChoiceHeads` before cancellation. `ChoiceHeads::default()` marks no choice; `Extraction::choice_heads` supplies the extracted choice heads. `OriginalSubject::with_choices` selects the same ranking for narrowing that chooses its own split. The ranking now puts the chains the region has shortened before the unknown-parent counts. |
| Calling `zetesis_ferraris::GeneratorOrder::preferred_atom_reserved` | Pass the theory's `&Narrower` first and the region's closed `&Knowledge` after the region. The order ranks by choice depth, then by the chains the region has shortened, then by component. |
| Constructing or destructuring `zetesis_sat::RegionSearchStatistics` | It now has `workers` and is non-exhaustive. Construct with `Default::default()` and assign fields; destructure with `..`. The new `RegionWorkerStatistics` is also non-exhaustive. |
| Selecting or matching worker engagement | `StableModels::with_region_workers_engaging` accepts `Engagement`; `Immediate` starts workers at the first pull. `Engagement` and the reported `RegionWalkEngagement` are non-exhaustive, so external matches need a fallback arm. See [parallel walks](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-stable/README.md#walking-the-tree-with-several-workers). |
| Constructing `zetesis_solve::SolveConfig` with every field | Add `query_division`, a `QueryDivision` (`WhenIdle` by default). `QueryDivision` and the reported `QueryDivisionStatistics` are non-exhaustive. See [parallel walks](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-stable/README.md#walking-the-tree-with-several-workers). |
| Exhaustive `zetesis_cli::RunError` or `zetesis_validation::performance::matrix::Decision` matches | Handle `GpuExecutableUnavailable`, meaning the installed CPU front could not run its GPU executable. This remains separate from unavailable compiled backend support. |
| Exhaustive `zetesis_validation::curated::Error` or `zetesis_validation::examples::Error` matches | Handle `Irregular(PathBuf)` for a resolved input that is not a regular file. These cases previously used `Path`; that variant still reports paths outside the selected root. |
| Injecting a diagnostics writer whose behavior depends on write-call boundaries | Records and styled diagnostic lines now reach `write_all` as complete units. Bytes are unchanged; see [writer boundaries](outcomes.md#diagnostic-writer-boundaries). |

`GroundingObserver::domain_diagnostics_enabled()` defaults to true, preserving
existing domain callbacks. An observer may return false to omit the callback,
integer-certificate requests and census work; this does not disable the shared
analysis or finite-domain guards. Delegating observers can delegate that request
alongside the callback. See [domain observation](source.md#optional-numeric-analysis-and-domain-guards).

### Removed and private helpers

Replace `zetesis_wgpu::{GpuOracle, GpuTightOracle, GpuFormulaOracle}::new_metal`
with `new_selected(options, GpuSelection { api: GpuApi::Metal })`.
For `GpuFormulaOracle::new_metal_with_projection`, use
`new_selected_with_node_kernel` with the same selection and node kernel.
`zetesis_core::catalog::CatalogRead::constructor_of_predicate` is removed.

The former `zetesis-cpu` closure helpers `CONSTRAINT_HEAD` and `InstanceAtomIter`
were removed with that route. The following helpers were public in 0.5.0 and
are now crate-private:

| Crate | Helpers |
| --- | --- |
| `zetesis-cli` | `RunFailure::into_cause` |
| `zetesis-core` | `AtomKey::compare_ref`, `AtomRef::compare_key_with`, `Model::selection_payload_bytes`, `Predicate::shares_name` |
| `zetesis-engine` | `OutputLimits::for_resources` |
| `zetesis-maintenance` | `is_record` |
| zetesis-sat (now `zetesis-stable`) | `CompletionExecutor::DEFAULT_SCRATCH_BYTES`, `ReductPreparationLimits::DEFAULT_BYTES` |
| `zetesis-themelios` | `SourceBundle::working_directory`, `Encoded::into_text`, `ProgramSite::with_location`, `ProgramSite::with_statement` |
| `zetesis-validation` | `Contract::with_witnesses`, `Contract::optimal_family`, `Capture::stderr_text`, `process::invoke_supervised_with_cancellation` |
| `zetesis-wgpu` | `GpuLazyOracle::check_batch_with_source`, `GpuTightOracle::from_context_with_support` |

## Migrating from 0.4.0

Lazy formula grounding now accepts objectives and GPU backends. The `zetesis`
facade remains CPU enumeration of unscored, unprojected answer sets; these
additions belong to the native session API and CLI.

| Previous use | Migration |
| --- | --- |
| `zetesis_sat::RegionFilterWorker` with thread-local scratch | The worker must implement `Send`: retained checkers can move between executor threads. Each checker remains exclusive to its enumeration. This callback is not part of the `zetesis` facade. |
| Matching `HybridFeature::Objectives` | Remove that arm; lazy formula admission now supports objectives. The `TableJoins` refusal remains. |
| Matching `SolveError::HybridBackend`, its CLI counterpart or JSON `hybrid_backend` | Remove that obsolete refusal. Hybrid sessions accept GPU backends; device availability and resource failures remain typed errors. |
| Reading `ConstraintAllowance::statistics()` during an active check | Treat each field as settled charges, which may omit ongoing work. Fields are read independently. Totals are exact after operations settle or workers join, up to saturation; check-local and failure statistics remain exact. |

## Migrating from 0.3.0

Version 0.4.0 changes resource configuration and several direct library interfaces.
The [command guide](../reference/commands.md#existing-scripts) covers retained CLI
aliases; removed per-stage controls have no hidden replacement flags.

For ordinary execution, construct `zetesis_solve::Resources` from memory and
workers, then derive source, solve and observation settings together. The
[`Resources` example](sessions.md#embedding-an-ordinary-solve) shows the common
preparation/session path. Work remains checked statistics, and named memory
capacities are not an aggregate process-memory guarantee. Direct primitive
limits remain available for an explicitly bounded operation.

| Previous use | Migration |
| --- | --- |
| `zetesis::Config::{admission, expansion, formula, output}` | Configure `grounder`, `workers` and `memory`; the adapter derives preparation, solve and output settings together. For individual bounds, use the underlying preparation/session APIs. |
| `zetesis::Grounder::Hybrid` | Use `Grounder::Lazy` for hybrid formula materialization. Retained streamed constraints are checked before publishing original answers; refusals are returned without changing representation. |
| `Theory::new` over `Vec<Node>` and matching binary `Node` variants | Supply `FormulaParts` containing nodes and their operand arena. Inspect `theory.view().node(index)` as `NodeView`; `And` and `Or` expose complete slices. Raw pairs use `Node::and_pair`/`or_pair`; wide rows use checked arena spans. |
| Aggregate append functions over a node vector | Use the paired `FormulaNodes` owner. Transactions commit, roll back or detach both suffixes together. `into_parts` discards topology evidence; `prepare_admission` consumes it for checked final admission. |
| Complete literals of formula/aggregate or expansion limits | Include the new operand ceilings and `ExpansionLimits::max_family_bytes`. Exhaustive failures must cover operand-span/arity and materialized-family refusals. Node count alone no longer describes graph size. |
| `TerminalFormula::base_theory() -> &Theory` | It returns `Option<&Theory>`. Match `base()` for eager versus streamed bases; a hybrid core's proposals must pass its constraints before reconstruction. Terminal observations add `base` and `streamed`, and grounding-mode matches include the hybrid terminal route. |
| Narrowing with separate theory/producer/truth arguments and per-read callbacks | Pass `OriginalSubject` or `FrozenSubject` and reusable `NarrowingScratch`. Reserved variants borrow `zetesis_algebra::Meter` over a typed `Quota`; `Failure` preserves caller refusals separately from local stops. `NarrowingQuota`, `narrow_known_metered` and `narrow_frozen_known_metered` are removed. |
| `AtomTable::index` as an identity-recording operation | It performs structural lookup; the record encoder owns identity recording. `AtomIdentityMap::retain_held` releases unneeded owners. |
| Native benchmark execution fields for workers, completion, batch and work caps | Use `NativeExecution::{threads, memory_bytes, time_limit_seconds}` with algorithm choices. New records identify the requested ordinary policy; historical report readers retain earlier fields. |

Formula work includes logical operand occurrences, even inline pairs. Reused
validation omits only scans actually avoided; raw input still receives complete
admission. See [finite reducts](reducts.md) and the
[paired aggregate contract](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-ferraris/README.md#shared-comparison-families).
Narrowing's quota is consulted at most `NARROWING_BATCH` charged reads apart
(currently 256); exact work refusal and refunds remain part of its contract.

Constraint and terminal-reconstruction allowances now bound each check or answer,
while their statistics accumulate. `SolveConfig::max_model_work` likewise bounds
each verified model's construction, with a separate allowance of the same size
for semantic-order preparation. Code interpreting these receipts must preserve
the distinction between a single operation and the session total.

The shared themelios revision is
`4c163d0d07cf67180354d9b605e19df2d355529e`. Align direct dependencies with it or use
`zetesis`'s reexports; separate revisions provide distinct Rust types. Parsed and
constructed inputs retain their logical/source identity contracts. These API and
representation changes do not extend the proof boundary to all source grounding,
parallel enumeration or GPU execution.

## API reference

Generate the [local Rust API reference](../../doc/zetesis_solve/index.html) using
[Building the documentation](../building.md). Public signatures document each
operation's ownership, cost, limits and errors. The
[solver source](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-solve/src/lib.rs)
is also available online.

`zetesis::Solver` implements `zetesis::solve::contract::Backend` through the
CPU adapter in `zetesis-engine`. It connects canonical programs to complete
unscored enumeration and the agent/query APIs. The [adapter guide](agent.md)
records its supported capabilities. A general ASPIF importer and custom theory
propagation remain unsupported; native sessions provide GPU execution,
objectives and direct control of prepared input.

The two world-view types retain different contracts.
`zetesis::query::WorldView` is a nonempty live stream over a consistent result;
it may still be incomplete. Its materialized `Snapshot` is complete and nonempty.
`zetesis_solve::WorldView` retains the complete original family and can be empty
to establish inconsistency. The adapter exports full typed answers and preserves
incomplete-result evidence; query snapshots require a complete, nonempty family.
The native solver remains responsible for reduct checking and execution.

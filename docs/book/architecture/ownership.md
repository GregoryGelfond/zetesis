# Ownership, dependencies and parallel work

An execution representation has two obligations: preserve its logical meaning
and identify who owns the storage that realizes it. Equal dimensions or equal
printed atoms establish neither obligation. A formula assignment belongs to one
original theory; a relation mask belongs to one row domain; a result belongs to
one submitted candidate occurrence.

The [semantic definitions](semantics.md) describe the mathematical objects. The
[transform map](alignment.md) describes their execution. This chapter explains
which state those operations may share and when that state can be released.

## Three distinct lifetimes

**The original input** is an immutable admitted program or theory. It supplies
the meaning of atoms, rules and formulas. Source provenance and observations
remain associated with their admitted owner. Borrowed prepared inputs let a
caller reuse that owner without parsing or admitting it again.

**Prepared execution data** describes that input for a particular operation:
a complete ground graph, typed relation columns, an indexed formula graph or a
certified support plan. It may retain a shared input handle and derived
storage. Reusing it requires the same original input, compatible capabilities and a
valid physical owner. Sharing that storage alone does not establish that a
candidate is an answer set; a semantic certificate has its own applicability
and membership contract.

**Search and invocation state** belongs to a particular computation. Candidates,
frozen truth, positive snapshots, pending deltas, work budgets and incumbents
have different roles even when several use packed bits. Reusing a device or
allocation must not reuse a previous search's truth, coverage or budget.

| State | What makes reuse valid | When it is no longer needed |
| --- | --- | --- |
| Original program or theory | Exact immutable original-input identity | After its readers and checked results release it |
| Construction indexes and support | The construction phase's atom and formula domains | After the final consumer has produced the retained representation |
| Relation columns and postings | Exact source, tuple dictionary and row domain | After the last query against that snapshot |
| Prepared reduct encoding | Exact immutable original theory | After its enumeration and borrowed queries release it |
| Original truth and query parameters | One candidate in that theory | Before another candidate uses the workspace |
| Compiled device primitive | Device capabilities and pipeline contract | After all prepared users and invocations release it |
| Frozen candidate and positive snapshot | Candidate, world, round and catalog identity | After all required evaluations of that round complete |
| Pending result and readback | Exact invocation and submitted occurrence order | After checked completion or failure cleanup |

A derived index is not necessarily wasteful duplication. Columns, postings and
packed device graphs answer different execution questions. Their denotations,
construction cost and lifetimes should be explicit. Duplicating owned logical
payload merely to index it requires a separate justification.

Core construction descriptions (`Value`, `Atom`, `Template`) are distinct from
admitted execution views. `TemplateCatalog` imports typed components into one
canonical vocabulary and retains their order and topology. Interned subterms
are not thereby members of a substitution domain. Rules and objectives share
component storage without treating an objective as a synthetic rule or source
of support. Catalog presence denotes identity, not truth.

`TemplateRow`, `PatternRef`, `FilterRef` and `TemplateTerm` borrow that storage.
`ObjectiveTemplateRef` adds objective weight polarity, priority slot and closed
condition metadata. Owned condition descriptions import into one objective tuple
authority over the same vocabulary. Conditions already backed by a source catalog
retain that supplied authority. The objective's aggregate byte allowance counts
exact shared owners once; different source prefixes can conservatively recount
shared segments. This boundary does not establish one global authority for all
source syntax, generated bindings and observation values.

Formula preparation accepts source text or a canonical logical program. Both
retain the original canonical `Program` in an `Arc` through preparation and
materialization. Typed-input failures also retain that owner. Source input
additionally retains its original bytes; constructed input needs none.
`ProgramSite` carries an optional original statement identity within that program
and any real source coordinate as separate evidence. Sharing the supplied
`Arc` avoids copying the input but keeps its allocation alive. This retention is
separate from the term authority and its named storage ceilings.

Preparation admits scalar, constructor, predicate and pattern components into
one canonical authority. Compiled expressions and patterns retain occurrence
coordinates and topology. Preparation transfers this authority and its accepted
work/storage receipts into instantiation, which retains the analysis, provenance,
activated objectives and emitted builder needed by later phases. Its atom builder
owns the evolving authority; checked AVL indexes store discovery positions and
links, while exact interning indexes store only
canonical IDs. First discovery fixes a local position. Committing a pending
suffix preserves those positions and publishes a readable prefix. Finalization
transfers the discovery map and shares its immutable payload, then releases the
construction indexes. A refused operation can retain complete canonical
components without discovering or selecting them. All checked operations consume
the enclosing work budget; catalog presence establishes no truth.

The current snapshot's segment directories can grow in place only when both
the snapshot and its growing vocabulary are exclusively owned. Frozen vocabulary
remains shared. Otherwise publication constructs fresh directories, preserving
every externally retained prefix. Reservations precede visible changes; both
retained capacity after refusal and temporary replacement overlap are counted.

The eager formula join owns its current partial binding and undo trails. A
completed row without a generated body or head suffix lends that binding to its
immediate consumer through the existing `Binding` view. The final join depth
stays intact until the borrow ends; the next advance performs its pending undo
exactly once. Generated continuations return an owned binding through the same
row interface. Support derivation and arithmetic family tasks explicitly request
owned rows: those tasks can retain a row while taking join evidence or extending
their continuation stack. Their copy still precedes complete-row filtering, so
copy-budget refusal cannot move behind an authored-expression failure.

One base-traversal state distinguishes searching, a completed nonempty row awaiting
undo, a visited empty-pattern prefix, and exhaustion. Visiting the empty prefix
does not establish exhaustion: its next traversal step still admits its ordinary
work before finishing. Generated continuations have their own finite cursors and
can finish consuming an owned row independently of that base state.

Lent and owned completion admit the same substitution and checked slot span.
An owned binding copies only scoped term IDs and explicit absence, retaining one
vocabulary witness and a capacity lease; it does not copy scalar payload. The
join's completed base-row copies record `binding_snapshots`, which is not an
enumeration count. Emitted atom selections retain source-scoped discovery
coordinates, while formula topology has its own owner. Lending changes neither
positive-row order nor source scopes, typed values, comparison meanings, negative
gates or required rejected-row validation. It does not establish a process memory
bound or a measured speedup.

Compiled observation metadata has its own immutable vocabulary, shared with the
source bundle's directives and selectors. Evaluation borrows that vocabulary and
the supplied model as fixed inputs. Captures remain borrowed term views; generated
values use scoped IDs in a per-operation derived arena. Typed wildcard-key
metadata is separate from logical ground terms. Only the final observation result
exports owned themelios symbols. These are the contracts of the source and
observation boundaries, not a claim that every subsystem shares one physical
owner or one memory allowance.

## Shared original narrowing index

Region enumeration owns one `OriginalIndex` in `zetesis-stable`, the only place
an immutable `IndexedTheory` can be constructed: the exact admitted `Theory`
and its `Narrower` index, constructed together. The enumeration builds it when
a region walk first needs it, before the walk's first step, on every route:
scalar, batched, candidate producers and native membership workers, which
receive it when they are spawned. A run decided by a positive certificate
walks no region and builds none. Scalar candidates, parallel candidate
producers and native membership workers share that owner. Proper-subset
queries use the same original DAG index under each candidate's frozen truth;
the membership state holds no index and borrows the one its owner lends.
Reuse requires `Theory::same_instance`; separately admitted equal formulas are
different subjects. This is enumeration-owned preparation, with no global
cache or public interchange of raw index handles.

Only immutable indexing is shared. Each candidate region owns its knowledge;
each reduct traversal starts with private knowledge under its candidate's mask.
A narrowing's worklists belong to whoever walks: the scalar walk, each parallel
worker and each producer keep one `NarrowingScratch` for their candidate
regions; each reduct workspace keeps one for its proper-subset queries, counted
in its retained bytes; each proposer keeps one for its positive checks. Each
narrowing empties the scratch it borrows before reading it, and no scratch is
shared between threads. Evaluation workspaces, budget leases and traversal
state remain separate.

The immutable producer index records whether any producer has several distinct
heads. If none does, holding an atom cannot block support for a competing head,
so propagation omits that scan. The property is derived from the extracted head
sets; it is not a cached conclusion about candidate truth.

A native candidate worker may keep one refuted region's knowledge allocation
until its next split or exit. Before giving it to a child, the worker overwrites
every conclusion, counter and bound generation from the current parent. Arrays
of the same shape reuse their allocation; changed shapes are copied into fresh
storage. Children retain independent ownership and no more vector capacity than
a fresh copy. This saves allocation work, not the linear cost of copying the
parent, and can retain one extra knowledge bundle per worker between splits.

Pending candidate regions keep their knowledge only near the top of each
worker's deque or stack: the newest 64 entries (`KEPT_KNOWLEDGE`). When a split
pushes an entry further below, its knowledge is replaced by the root's empty
state, and the region's first narrowing recreates every slot and learns all of
its decisions, as the root's narrowing does; the root's knowledge holds in
every region. A depth-first walk therefore retains at most 64 knowledge bundles
per worker instead of one per open split, and the deepest entries, which a peer
steals first, are the ones recomputed. Regions, their order and the visited
family are unchanged; recomputation is ordinary narrowing work on the lease of
the worker that visits the region, and the frontier's retained-byte receipts
record each exchange (`Frontier::publish_split_shedding`, `Search::with_recomputation`). Shedding happens under the publication's own deque lock, before a waiter is woken, because waiters try deques with `try_lock` under the idle gate.

Region queries check retained workspace storage before evaluation and before
returning a successful verdict. The final check includes scratch grown by the
query; every attempt records its retained peak, including a failed attempt.
An earlier typed failure keeps its cause. This is a retained-storage boundary,
not an allocator quota: a refused query may retain capacity above its limit,
but cannot publish a successful membership verdict.

Candidate-only restrictions retain their own indexes and never enter the
original theory or supply its support. Tight and positive certificates retain
their existing membership procedures and do not execute a general reduct query.

Index construction is charged once, when the walk starts, to the candidate
walk's search work and region receipt, one work unit per original node: the
charge is made before building, and a refused charge builds nothing and stops
the run incomplete. A charge admitted before a failed build stays in both
receipts, as a failed narrowing keeps its admitted prefix. Its host time is
candidate generation. Reusing that index adds no construction charge to
reduct-region work. A standalone membership check, which walks no candidate
region, constructs and charges its own index to its reduct receipt. Failed
query reads retain their existing work and query-count receipts, and sharing
does not change verification or search limits. The index constructor retains
its existing allocation boundary; the shared handle uses an infallible Arc
allocation, as does Theory. These logical work and ownership facts do not
establish a process RSS bound or a measured speedup.

## Formula reduct queries

A formula enumeration queries the reduct as a region tree over the original
formulas under the candidate's mask, as the [execution chapter](execution.md)
describes, and builds no encoding. The enumeration's one original index, built
when its walk first needs it, serves the candidate walk and every proper-subset
query; a query borrows it and never builds one. A successful
`EvaluationWorkspace` operation authenticates the candidate's original truth
against the exact candidate and theory; an arbitrary external truth mask cannot
drive the query.

A scalar check reuses its reduct workspace; concurrent completion workers own
disjoint workspaces. A workspace retains only capacity between queries: each
query recomputes original truth and starts its region tree from fresh knowledge,
so no candidate's knowledge reaches another candidate's query.

Every returned subset is independently checked against the original frozen
reduct. Candidate restrictions do not change the theory whose answer sets are
being sought.

Each query's retained workspace has an explicit byte ceiling, and its work
shares the enumeration's cumulative search budget. Completion admits its ordered
results, then measures each worker's workspace as it is created. Allocation
overhead and process RSS remain outside these named-storage accounts.

The removed clause search instead prepared one parametric encoding of the
reduct, `PreparedReduct`, and parameterized it for every candidate; the
[parametric reduct law](https://github.com/GregoryGelfond/zetesis/blob/main/proofs/guide/parametric-reduct.md)
states that encoding's semantic preservation argument.

## Candidate frontier observations

`RegionSearchStatistics::frontier` records queued, inactive candidate regions in
the parallel proposal executor's producer deques. Its byte count includes the
deques' headers, allocated entry capacity and the owned decision and knowledge
buffers of queued regions. An empty frontier can retain capacity. Each count is
changed under the lock of the deque whose change causes it, so its history is a
linearization of the deques' changes and its peak the maximum of that history;
the count and byte peaks need not occur together.

The observation excludes the regions producers hold, at most one per producer
and per hand, so a peak omits at most that many; it also excludes retired
worker storage, temporary split copies, shared immutable indexes, candidate
batches, thread stacks, allocator overhead and device storage. It is neither
peak process memory nor a memory limit. Uninstrumented traversal routes report
absence, not zero. The statistics JSON preserves that distinction in
`search.candidate_regions.frontier`. Beside it, `frontier_order` reports whether
the producers keep a deque each (`per_producer`) or share one (`shared`, an
optimizing search's order), an order fixed before the stream's first proposal,
and is `null` on routes without producers. With a shared deque the queued
regions have no per-deque bound; the receipts still record their exact peak.

## Device resource scope

[`GpuContext`](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-wgpu/src/context.rs)
owns a selected device, queue, granted capabilities and shared health. Each
primitive retains its pipelines and prepared subject. Its `from_context`
constructor shares these device resources; existing `new_selected`
constructors create independent contexts. `GpuFormulaProfile` explicitly retains
a validated formula shader, the pipeline of each workgroup size compiled for it,
its exact context and gate implementation; a fitted size is compiled by the
first check, from any oracle sharing the profile, that dispatches it.
`GpuFormulaOracle::from_profile` checks Busy, health and granted formula
capabilities, then starts fresh residency, epoch and batch accounting.
`GpuFormulaProfile::same_instance` compares the compiled owner; equal shader or
adapter metadata does not establish that identity. Preparation does not create an
answer-set claim or change the primitive's input subject.

Advertised support and enabled use are distinct observations. `GpuInfo::features`
reports the adapter's optional wgpu features; discovery creates no device.
`GpuContext::features` reports the subset granted to the retained device, and
`GpuContext::limits` exposes its granted limits. Current constructors request
supported `SUBGROUP` and `SHADER_INT64` features; timestamp queries are requested
only when timing is requested. Granted features permit a kernel specialization but
do not establish that a particular primitive uses it. These observations perform
no submission and establish neither device health nor an optimized execution path. The device inventory reports
advertised features using wgpu's names; a later feature-specific kernel still
needs explicit admission, an exact baseline and physical qualification.

Compilation reuse changes handle ownership only. Dispatch still uses that
profile's exact gate implementation, validates each candidate against the
oracle's original theory. Each oracle owns its subject residency and reusable
transport; each invocation refreshes candidate-local truth. The
profile retains no mutable truth or epoch that could influence another oracle's
frozen-reduct query. Reusing it requires fixed-cost checks and an owner clone;
each live oracle's retained graph and transport remain separate costs.

A primitive operation holds an exclusive context lease through submission,
readback and error cleanup; an overlapping check is one operation, whose lease
also spans the production it runs while its submission is in flight. Another operation receives `GpuErrorKind::Busy`
without entering a waiting queue. This is serialized composition of primitives;
their internal GPU parallelism remains unchanged. Prepared data does not retain
that execution lease. The
[composition example](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-wgpu/tests/integration/hardware_context.rs)
executes formula checks while relation columns remain prepared on the same
context, then uses those columns again.

Device failure invalidates every primitive sharing that context. A new primitive
on the same invalidated context cannot repair it. Checked preflight capacity
refusals leave the context reusable. Relation preparation submits no queue work;
it releases its mapped host access before settling scopes. A cancellation or
deadline at that stage leaves a healthy context reusable only after every scope
and device-health check succeeds. An interrupted submitted operation may still
be live and invalidates the context. Controlled static, formula and lazy batch
entry polls control and then checks shared health, including empty batches.
Readback observes control between waits of at most 50 milliseconds and releases
mapped access before returning, except after a control stop during an overlapped
check's production, when the finish observes the submission's completion without
polling the control, within the submission's timeout. Driver calls, shader execution and scope
settlement are not preempted. `GpuError::interruption()` retains the exact stop;
ordinary solving reports incomplete work without an automatic backend retry.
Candidate proposals remain accounted for even when no device result returns.
Formula work and sweep counters include decoded results only; work performed by
an interrupted unreturned submission is unknown.

Byte ceilings retain their per-primitive scope. They do not automatically sum all
prepared objects sharing a context or include device infrastructure. There is no
global context, pipeline registry or unbounded work queue. Ordinary sessions can
share an explicitly supplied context through `ExecutionResources` and
`Session::builder`. `ExecutionResources::with_formula_profile` additionally
shares the supplied profile's shader and pipelines across ordinary formula
sessions and derives its context from that profile, preventing mismatched
context/profile pairs. `ExecutionResources::discovering` instead retains an
adapter enumeration begun before the session; the session's primitive selects
over it as ordinary selection does and requests its own device. The enumeration
is a snapshot of the adapters present when it began, as `GpuDiscovery`
documents.
Each session still owns its executor, subject residency, search, candidate queue,
counters and incumbent. Context-only resources compile per session; neither
form installs a global cache. Hard adapter policy is checked before profile
reuse; CPU requests retain their CPU route. The [session example](../rust/sessions.md#reuse-and-identity) shows this composition.

## Parallelism follows the dependencies

Independent candidate checks share the immutable program while retaining
candidate-local truth and outcomes. An owned Rayon pool can execute those checks
concurrently and return them in input order. Repeated equal candidates are still
separate submitted occurrences.

The former relational closure route shared source work across worlds. Its
ownership argument remains relevant to the retained round laws, but this route
was removed in 0.7.0. Current hybrid execution materializes a producer theory
and checks streamed constraints on the host. The
[grounding comparison](grounding-comparison.md) distinguishes the schedules.

In the relational ownership model, one batch-owned
atom catalog retains each demanded identity. Its committed prefix is immutable
during a source scan; callbacks append to a disjoint pending tail. Canonically
ordered local IDs select source rows by borrowing that prefix, so the Union and
Worlds policies do not construct separate owned atom snapshots. IDs preserve
first-demand order and do not encode canonical atom order.

The union of positive snapshots supplies possible bindings; each world's own
packed snapshot and frozen seed determine whether an offered instance contributes
to that world. Catalog presence alone says neither that the atom is true nor that
the candidate is stable. World membership and pending consequence masks remain
separate from the identity index. The source visitor rebuilds its borrowed
relation grouping and offers a callback-scoped instance containing checked
`AtomKey` views. Its key buffers own metadata; they do not copy Atom/Value payload.
Retaining callback results requires a separate admitted ownership operation.

The following describes the dependency contract, not a second implementation:

```text
round_input := immutable(world_snapshots, frozen_seeds, catalog_identity)
offered_instances := source_scan(round_input)
pending := union_of_exact_chunk_consequences(offered_instances, round_input)

if source_scan_complete and all_required_evaluations_complete:
    commit_pending_atom_identities
    next_snapshots := world_snapshots union pending
else:
    retain_incomplete_progress
```

Every chunk uses the same round truth. Catalog growth must preserve existing atom
identities and each world's packed stride. A completed chunk alone cannot commit
a round. Identity commit also occurs when the last round adds no consequence:
underived offered heads still belong to the final catalog. Source snapshots drop
before the discovery map can move. Finalization transfers that map into
the shared Model catalog, with a separate selected-position list per world.
Formula checking similarly preserves the original candidate while
searching for a proper-subset model of its frozen reduct.

GPU workgroups and lanes are physical schedules for these operations. They do
not change the subject or justify dropping a dependency. Conversely, a serial
loop in one kernel is not itself a semantic requirement: another schedule is
valid when it preserves the same operation and its bounded outcome contract.

## Memory contracts

State live retained capacity separately from cumulative construction charges.
Releasing a completed phase's scratch can reduce overlap with the next phase;
it does not refund work already performed. Keeping spare buffer capacity can
avoid reallocation while increasing retained storage. An admission limit must
account for the capacity actually retained, including simultaneously live
packing, output and transport storage within its stated scope.

[`StorageOwners`](https://github.com/GregoryGelfond/zetesis/blob/main/proofs/Zetesis/StorageOwners.lean)
proves the natural-number bound obtained by summing independently bounded
owners. Its premise is admitted capacity: allocator slack can exceed a proposed
reservation before an actual-capacity check refuses it. Concrete capacity
measurement, worker scheduling and checked arithmetic remain implementation
obligations. The general law survives removal of the relational closure route;
it does not establish a hard bound on transient allocator or process memory.

Authored payload bounds exclude any costs their API says they exclude, such as
allocator metadata or driver allocations. They are not process RSS. Dropping a
device-buffer handle does not measure physical memory retirement. The
[measurement reference](../reference/measurement-protocols.md#performance-evidence) reports
elapsed time, authored storage and measured peak memory as separate evidence.

## Correctness boundaries

The Lean library supplies laws for typed row reconstruction, immutable-world
consequences, complete rounds and candidate accounting. The implementation must
still establish that its actual owners, IDs, buffers and transitions meet those
laws' premises. Rust borrowing helps enforce lifetimes; it does not prove source
coverage, reduct minimality or shader behavior.

The [implementation correspondence](../lean/correspondence.md) records those
remaining obligations. Failure and incomplete execution retain their own typed
outcomes. They never establish rejection, inconsistency, exhaustive enumeration
or proved optimality merely because no answer was delivered.

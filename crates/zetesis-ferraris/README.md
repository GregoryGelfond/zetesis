# zetesis-ferraris

A native exact kernel for **finite propositional formula reducts**. A general
reduct may have incomparable minimal models; this kernel checks proper subsets.

The input is a bounded, immutable DAG of atoms, falsum, conjunction, disjunction,
implication, nonnegative weighted thresholds and ordinal min/max cuts, plus asserted roots.
`FormulaParts` owns raw nodes and their Boolean and numeric arenas together. Conjunction/disjunction pairs are inline; wider groups
retain one arena row. `NodeView` exposes every logical child independently of
that storage. `Theory::new` validates the complete graph and asserted roots.
Default negation is implication to falsum.
One pass computes the candidate's classical truth mask. A second transform
evaluates the frozen reduct in a proposed countermodel: every candidate-false
node becomes falsum. The checker rejects a classical nonmodel immediately,
otherwise enumerates proper subsets until it finds a countermodel or proves
minimality. Rejection includes the failed root or a proper-subset witness.

The exhaustive reference checker has work/subset bounds and shared CPU
cancellation/deadline control. It is not a production search strategy for large
disjunctive programs. The aggregate constructor below translates already finite
scalar aggregates into this same formula DAG. The crate does not ground source,
evaluate optimization objectives, or run on a GPU. Source translation and execution
refinements remain separate obligations.

`proofs/Zetesis/Ferraris.lean` establishes the denotational definition and its
equivalence to minimal reduct models. It does **not** prove this Rust code.
`proofs/Zetesis/FerrarisMask.lean` separately proves that a correct frozen truth
mask can replace explicit reduct construction during formula and theory
evaluation. Its hypothesis requires mask correctness; it does not verify DAG
indices, packed bits, work accounting, or the subset counter.
Tests compare the fused transform against an independently materialized tree
reduct for 3,600 two-atom theories, all four candidates, and all four tested
interpretations, including nested implication and non-Horn reducts. Boundary
tests cover finite identities, packed words, empty theories, exact limits,
cancellation, and deadlines.

## Native weighted thresholds

`FormulaNodes::push_threshold_family` appends several lower bounds over one
shared row of condition IDs and `u64` weights. Bounds and sums use checked
`i128` arithmetic. Each tuple position contributes independently; repeated
condition IDs do not merge source tuple identities. All conditions, including
zero-weight positions, must precede their threshold node.

CPU evaluation reads predecessor truth and reduces the selected weights. Frozen
evaluation also retains the original threshold truth gate. Tight checking and
positive closure read the same rows; stratified classification accepts only the
constant, singleton and conjunction forms its certificate establishes. Region
narrowing derives lower and upper sums, mandatory contributions and implications
between bounds over the same row. Processed contribution events update shared
weighted counters; a queued value cannot advance a counter twice.

Complete storage copies, selection and remapping preserve numeric columns and
shared rows. Logical occurrence counts charge each threshold reference, while
retained bytes count shared storage once. The GPU formula and tight checkers
retain these rows and share the candidate's weight reduction across their bounds.
Clause transport uses a checked Boolean expansion with explicit capacity and work
bounds; it does not replace the original semantic theory.

The common source compiler uses native thresholds for nonnegative count and sum
guards, including choice bounds. Signed sums retain the full subset translation.
Typed minimum and maximum use the ordinal representation below.
Application performance and physical backend qualification are separate from
representation support. The retained extracted Lean evaluator describes the
preceding Boolean representation. `ThresholdReduct` proves the general semantic bridge, but does
not yet refine this Rust storage, propagation or transport.

## Native ordinal extrema

`append_value_extremum_family_refs` orders typed values once and appends one
condition/rank row shared by the requested comparisons. The dictionary includes
`#inf` and `#sup`; ranks express ASP value order, not canonical term identity.
Every tuple occurrence keeps its eligibility condition. Ordinary source guards
and assignment families share this mechanism when its preparation fits.

CPU evaluation reduces min and max once per row and interpretation. Each cut
retains its own original-truth gate when read in the reduct. Candidate propagation
uses sorted witness columns and the existing connective counters. Exact
associative witness equality is checked once in the propagation index; each
formula keeps its own truth and frozen gate. Required-witness checks stream
distinct leaves and stop at an absorbing witness or two open leaves. Resumable
frames also serve structural coverage, skipping covered subtrees and unread
siblings. Enqueue sites share one eligibility predicate to omit settled
obligations; later root events seed any new demand. Local anchor roles keep
unrelated shared formulas off the dynamic bridge route, and a per-chain bit
records whether any row anchor lies in a chain's same-kind cone, so discovery
from a chain without one returns at once. Expanded discovery
retains only proposals that can tighten a row's bounds, then authenticates their
exact witness relationship before transport.
GPU formula and tight checking retain ordinal rows and compute both extrema once
per shared row for original satisfaction. Each cut keeps its own frozen truth.
Clause transport still lowers cuts to Boolean formulas; physical device
qualification remains separate from representation support.
The [manual's aggregate account](../../docs/book/architecture/alignment.md)
describes the storage, propagation and proof boundaries.

## Reusing original satisfaction work

`EvaluationWorkspace::evaluate(&candidate, limits, control)` computes every
original node's truth, then checks asserted roots through the first failure.
Its `FormulaEvaluation` borrows the exact candidate and the workspace. Consumers
can inspect `node_truth`, `failed_root` and `is_model`; they cannot construct this
view from unverified bits or retain it while overwriting the workspace. A
successful evaluation can report a nonmodel. It does not establish an answer set.

The workspace retains capacity across candidates and independently admitted
theories, recomputing all values on every call. Work counts node and operand
visits, root tests, and numeric scratch initialization and resets. Conjunctions
stop reading operands at the first false value, and disjunctions at the first
true value; all DAG nodes still receive their own truth. Each shared
weighted or ordinal row is reduced once per pass. One 16-byte measure slot holds
either its checked sum or its minimum and maximum ranks, with packed validity
bits; the admitted row domain determines the reading. Bytes include the header
and actual truth and numeric-cache capacities. `work_bound` gives a conservative complete-evaluation
allowance; `requested_payload_bytes` supplies fresh storage requirements, which
callers must replace with observed capacities after reservation. A lowered byte
ceiling includes capacity retained by earlier calls. Cancellation, deadlines,
allocation and resource failures expose no truth view and retain their consumed
work and storage receipt. Borrowed inputs and allocator bookkeeping are excluded.
The `models` convenience operation uses this evaluator with a fresh workspace;
its theory-identity check and stop semantics are preserved.

An admitted theory records whether any node uses a numeric operator. If none do,
unused raw numeric rows and descriptors request no scratch or reset work. Otherwise
scratch uses every authoritative row ID, including unused rows: R rows request
16R measure bytes plus 8 ceil(R/64) validity bytes, initialize R cells on first use,
and reset ceil(R/64) words per pass. A weighted family with one guard therefore
adds one 16-byte slot and one validity word; sharing saves reads when several guards
reference that row. Public `Threshold::evaluate` and `ExtremumRow::reduce` keep
reading every input occurrence in order on each call, including repeated conditions
and zero weights. Whole-theory evaluation shares only completed measures within
its one original or frozen pass; every frozen node retains its own truth gate.

## Reusing a candidate's reduct

`FrozenReduct::new(&candidate, limits, control)` freezes the candidate's own
theory once. The value borrows that exact interpretation and owns its Boolean
truth mask. `is_satisfied_by(&tested, limits, control)` tests any interpretation
of the same theory instance, including interpretations outside the candidate.
Independent admission of identical syntax does not preserve instance identity.
No candidate words or original DAG are copied; `candidate()` and `theory()`
expose the bound subject. A frozen value is neither a model certificate nor an
answer set. Use the checked membership API for that conclusion.

Construction charges node and operand visits plus numeric scratch initialization,
reducing shared weighted and ordinal rows once per pass, and retains one Boolean per node.
Each query allocates temporary truth and numeric workspace and charges the same
operations, followed by root tests through the first failure. The value
is immutable and can be shared between independent callers. Construction and
each query have separate work budgets; these operations perform no subset search.
Cancellation, deadlines, foreign identity, allocation failure and exhausted
work remain explicit stops. A stopped query leaves the freeze unchanged.

The existing `models_reduct` wrapper still freezes anew on each call and uses one
combined work budget. Its identity checks and stop precedence are unchanged.
The exhaustive `check` operation already freezes once per candidate, so this API
does not speed up that checker. It gives library callers a way to avoid repeated
freezing when they separately test multiple interpretations against one reduct.
The `frozen_reduct` Criterion benchmark compares these caller patterns, including
and excluding initial freezing explicitly. It measures neither ordinary solving
nor grounding. No timing improvement is claimed without measurements.

Proptest adds generated DAGs with one to six atoms, up to 48 topological nodes,
shared subexpressions, deep chains, multiple roots, and permuted atom indices.
Each generated case checks classical truth, a frozen reduct under an arbitrary
tested interpretation, exhaustive stable membership, and returned countermodels
against an independently materialized tree. Test generation limits each root's
unrolled tree to 1,024 nodes; this protects the reference comparison from DAG
expansion without narrowing the admitted production language.

Proptest shrinks the raw instructions while preserving valid topological DAGs.
Failing seeds are persisted and replayed from
`tests/regressions/formula-dag.txt`; commit new entries after fixing their causes.
The tracked file is initially empty of failures because none has been observed.
Normal runs use Proptest's default case count; `PROPTEST_CASES` can increase it.
Focused deterministic tests also exercise shared DAG slots, sparse subset carries
across three machine words, exact work/subset limits, and all identity checks.

## Necessary mixed-head support

`support_restriction` recognizes every asserted root before constructing a
candidate-only supportedness theory. Ordinary positive disjunctive heads may
coexist with exact atomic choices `a or not a`, in either branch order and
optionally under an arbitrary original body. The choice reader is shared with
tight-plan extraction. Choices nested inside richer heads, cross-atom
alternatives and opaque asserted roots decline the complete specialization.
At least one ordinary syntactic disjunctive head is required; choices alone do
not trigger this optional construction.

An ordinary producer supports a true atom when its body is true and its other
distinct heads are false. An atomic choice contributes its body's permission
for its own atom; an unconditional choice contributes truth. Witnesses from
independent producers are combined. This is necessary support without a rank
premise, not a stability test or global exclusivity condition. Positive cycles
can remain and require the unchanged original reduct membership check.

Construction retains the existing finite formula/work limits and charged
failure prefix. No partial restriction escapes opaque-root, resource or control
refusal. The separate restriction still copies original DAG descriptors before
adding support nodes; repeated encoding of that copy remains a preparation cost.
See [support API](src/support.rs) and [complete small-family controls](tests/integration/candidate_support.rs).

## Narrowing regions by the theory's readings

A `PartialInterpretation` (`zetesis_algebra::partial_interpretation`) holds some atoms in every candidate, cuts
some from every candidate and leaves the rest open; here it decides over the
theory's atoms. Under a region every node of the DAG has
two readings: *sure* when every candidate of the region satisfies it and
*impossible* when none does. A held atom is sure, a cut atom impossible, and
the connectives combine those readings. The narrowed knowledge records them:
a node known to hold is sure, and one known to fail is impossible.
`Narrower::narrow_known` closes the knowledge to a fixed point: every root
and every decided atom is known, a node learns
from its operands and teaches its operands what its own knowledge leaves
them, in both directions until nothing changes, which is what unit
propagation over a clause form decides, and an atom known both to hold and
to fail refutes the region; and, when `producers` recognizes every root as a fact, a rule with a
positive disjunctive head, an atomic choice or a constraint, an atom none of
whose producers can support it, each having an impossible body or another
head held, is cut, a held such atom refutes the region, and an atom held
with exactly one producer able to support it forces that producer's body.
A choice supports its atom whenever its body is not impossible. Every stable model of
the region survives the narrowing, and a refuted region holds none.

The result is `Inconsistent`, or `Fixed` with whether any atom was decided; the
statistics count charged node visits and producer checks, the propagation
events, and the atoms held and cut. Ordinary node events follow newly learned truth bits.
Threshold-row events follow stricter bounds; coalesced witness notices track
changes in unresolved possibilities. Original-only residual-sum checks use their
own dirty queue after mandatory propagation settles, so arithmetic notifications
neither reorder bound transport nor rescan a row during intermediate waves.
Residual divisibility can refute a region or determine a condition by excluding
one of its values. Complementary gcds share prefix/suffix reductions over the
same grouped nonunit row, when requirements constrain both ends. A small open
coefficient and a small positive gcd of its complement can establish that these
lattice tests would yield no deduction, avoiding their preparation. This does
not establish an attainable sum. New decisions return through ordinary
propagation before the next arithmetic check; this does not replace answer-set
membership.
When lattice reasoning leaves the row unchanged, a bounded packed reduction can
also exclude an interval containing no subset sum of its open nonnegative
contributions. Correlated conditions only reduce the possible selections, so an
intersection does not establish a model. The mask and optional work are bounded
by the grouped row's payload; declining loses only this pruning. Allocation and
global interruption remain typed failures. The reduction reuses the same
packed shift-and-union kernel as source assignment sums. Its
`union_shifted_until_hit` operation checks translated bits during insertion and
can stop at the first interval witness; that partial mask is discarded. Absence
requires complete processing. Worker scratch retains capacity without carrying
truth into another region.
A `Narrower` indexes the theory once
and narrows any region of it, the root from knowledge of nothing and a child
from its parent's knowledge. The index
reads each maximal tree of one connective, a clause or a body, as one node
over its operands, a *chain*, when its inner nodes have that one parent and
are not roots. Per chain, the closure keeps one neutral-operand count
and one packed witness bit: failing operands and a holding witness for a
disjunction, holding operands and a failing witness for a conjunction.
These record processed events; a node's truth bit can precede its event.
The neutral count is exact until a processed witness settles the chain. Later
operand events still visit that parent but omit redundant counter updates and
witness notices. The original node events, other parents, support wakeups and
split ranking remain active.
The closure applies the n-ary rules, a disjunction sure
with one operand and impossible with all, forcing its one open operand when
sure, and the duals for a conjunction (`FormulaChains`). Propagating a new
decision visits its atom occurrences rather than every satisfied clause.
A node false under a frozen mask is either an operand, which fails, or an
inner node whose operands' masks already read it. A region stores held and
cut atom masks; its carried knowledge stores a snapshot of the decisions
already incorporated. The difference supplies new decisions in ascending
atom order. This scan visits `ceil(atoms / 64)` words, and each snapshot
writes that many words, including when no decision is new. Those mask scans
and writes are outside the charged node, parent, producer and open-atom reads
reported as work. The count of parents still unknown that ranks the next
split is kept as nodes become known. `Narrower::narrow_known` narrows from a
`Knowledge` the caller carries from a region to its children and leaves it
closed for them: the knowledge of a region holds in every region inside it
(`known_mono`), so a child learns only the decisions its parent did not know. `Narrower::narrow_frozen_known` narrows a region of the
theory's frozen reduct under a candidate, reading a node false in the
candidate's truth as falsum and applying no support cut, which is the
proper-subset query's narrowing; `FormulaEvaluation::truth` is that mask.
`RegionLimits` bounds charged work, and through it propagation events;
exhausting that ceiling, or a control stop, returns the stop, and the region and
the knowledge then hold what the closure had learned before it, sound but
not closed, which the proposers abandon. A narrowing that does not refute also prefers a
region's next split, which the traversal honours. A subject with a
`GeneratorOrder` takes an open generating head of least choice depth, then the
one for which the chains the region has shortened weigh the most, then the
earliest dependency component and the lowest atom. Otherwise an open atom heading one of the
subject's atomic choice roots (`ChoiceHeads`, when the subject carries them) comes before
any other, then the atom for which the shortened chains weigh the most, then the
open atom with the most parents still unknown, ties to the
lowest; without a preference the traversal splits the highest open atom. The traversal that splits regions and
covers the tree is `zetesis_algebra::search::Search`; `zetesis-stable` uses it
with original-theory narrowing for candidate generation and frozen-reduct
narrowing for proper-subset queries.

Carried knowledge requires the same narrower, theory, producer set and frozen
truth, and a region contained in the ancestor for which that knowledge was
closed. These preconditions are not checked; sibling or foreign knowledge
cannot be reused. The packed `PartialInterpretation` API replaces the old `decisions()`
history with `decided()`'s ascending `(atom, value)` pairs, and `choose` consumes
its parent. `snapshot_decided` copies only the available destination prefix;
the narrower supplies all `region.len().div_ceil(64)` words.

With complete producers, possible-foundedness additionally excludes unseeded
positive cycles. Below inherited completed knowledge, its first invalidated pass
can recompute affected cyclic heads using every incoming producer body and safe
unaffected seeds. The exact original owner authorizes only immutable preparation;
worker membership and queues carry no ancestor body truth or extra per-region
state. Full replay remains the fallback, and incomplete attempts return typed
failures. See the [execution contract](../../docs/book/architecture/execution.md)
and [proof boundary](../../docs/book/lean/correspondence.md) for the complete-result,
resource and correspondence obligations.

The general narrowing entry points take what they read, an `OriginalSubject` (the
theory and, when the support cut applies, its producers) or a `FrozenSubject`
(the theory and a candidate's node truth), then the region, its knowledge and
the walker's `NarrowingScratch`.

The `RegionLimits` methods keep their local-ceiling API.
`narrow_known_reserved` and `narrow_frozen_known_reserved` take a caller's
`NarrowingQuota` instead and return `NarrowingAttempt { result, statistics }`
with the admitted work prefix on every outcome. They reserve permits in batches
of at most `NARROWING_BATCH`, spend one per charged read, and refund the unspent
rest when narrowing returns. Entry control is checked even when no read is
needed, and the quota may poll control at each reservation, so control is seen
within `NARROWING_BATCH` charged reads. A quota that grants what remains refuses
a work limit at the same read as per-read charging and records the same work.
SAT injects its search budget, keeping its typed refusal beside the quota, so
parallel workers hold shared permits before candidate or frozen-reduct reads and
retain their receipts after failure.
Failed knowledge still must be abandoned. The [metering regressions](tests/integration/region_work.rs)
exercise every prefix of original and frozen narrowing and cancellation.
The [packed knowledge regressions](tests/integration/regions/packed_knowledge.rs) compare
carried and fresh original/frozen closure over 130 atoms and 132 nodes, including
descendant conflicts, zero-work refusals and repeated completed closure.

`OriginalSubject::narrow_small` reads a generally closed region with a
`SmallPolicy` selected in `NarrowingScratch`. Its explicit `RegionLimits` bounds
work and it returns `Metered<SmallNarrowing, Stop>`. The reserved variant,
`narrow_small_reserved`, borrows the caller's existing `Meter` and returns the
same outcome with `Failure<Q::Error>`, preserving the caller's refusal and the
charged prefix. The reserved account owns control polling at refills; the leaf
boundary also checks control before and after its operation and refunds unused
grants. The receipt counts this call's work, excluding charges made before it.
`NarrowingScratch::small_defers`, `small_guide` and
`note_general_refutation` also take cancellation and that meter, returning typed
`Metered` outcomes. Their failures cannot be treated as `false`, `None` or an
unmetered notice.

The specializations refute only through necessary conditions of the original
theory and its supplied producers. Learned search and failed-literal probing
also read guarded restrictions, whose atoms must use the original index. Packed
enumeration must visit every completion before reporting no survivor. `Open`
means no refutation was established, including when a local conflict/probe
allowance was spent; it does not certify membership. Policy or representation
ineligibility may `Decline`. Global work, allocation and control refusals return
errors rather than a successful `Open` or `Declined` result.

Leaf work includes admitted shape/encoding reads, copied words, operand and
threshold-term visits, watched propagation, reasoning, sorting and complete
packed-enumeration visits. It also includes completion publication and adoption,
steering and root-probe visits, and enabled minimization, clause compaction,
reduction and family processing. Its local conflict allowance is not a proxy
for this work. Interrupted mutable solver, enumeration and steering state is
discarded before reuse; changing theory instances clears learned cores and guards.
The logical minimization law
[`LeafRefinement.minimized_sound`](../../proofs/Zetesis/LeafRefinement.lean)
requires a sound reason whose remaining literals are covered by the original
clause apart from the removed literal; Rust reason maintenance and work admission
remain separate obligations.

Shared publication copies every word of a completion before replacing the payload
and its generation. Adoption finishes its local copy and retention before
advancing the walker's generation cursor. A copy refusal leaves no partial
shared completion; a complete publication may remain if a later operation or
final control check refuses. Such a completion only orders splits or finite
deferrals and never establishes membership or refutation.
[Frontier](../../proofs/Zetesis/Frontier.lean)'s `Pending.outputs_defer` preserves
outputs for the abstract rotation; complete coverage, finite deferral and the
Rust publication/cursor protocol remain implementation obligations.

The scratch's `retained_bytes()` includes its owned leaf capacities and local
completion copies. It excludes shared theory storage and the shared completion
payload owned by the walk, allocator/control overhead and temporary peaks; it
introduces no new hard byte ceiling or process-memory measurement. The
[leaf regressions](src/regions/small/tests.rs) cover interrupted wide rows and
multiword enumeration; [metering regressions](src/regions/small/metering_tests.rs)
cover shared publication/adoption and enabled refinements;
[public regressions](tests/integration/regions.rs) cover bounded prefixes, retry
and theory reuse.

The two mutable occurrence-count arrays use fixed-length storage: one neutral
count per chain and one unresolved-parent count per atom. The absorbing witness
needs only a bit, because propagation asks whether one exists, never how many.
Construction bounds each
cell by the largest chain length or the largest initial parent count of an
atom. The latter includes every parent occurrence of every node carrying that
atom; distinct nodes contribute separately even when they share a parent.
The smallest suitable width is selected once: `u16`, then `u32`, if narrower
than `usize`, otherwise `usize`. Checked additions and decrements preserve the
live counter meanings; width never changes while propagating. Large theories can therefore
use narrow cells when their individual counts fit. This adds no theory-size
admission cap and does not narrow cumulative work statistics. Knowledge clones
retain independent arrays, with unchanged original/frozen ownership requirements.

For A atoms and C chains, the counter payload on a 64-bit host is
2(A + C), 4(A + C) or 8(A + C) bytes for the selected width. The witness mask
adds 8 ceil(C / 64) bytes in the existing owned mask block; its final word can
have padding. The other masks are unchanged. Header layout and all owned arrays
are counted by `Knowledge::retained_bytes`; immutable indexes, scheduler state
and allocator overhead are separate. A knowledge holds no worklists: they belong
to the caller's `NarrowingScratch`, which each narrowing empties first and
whose capacity serves all of a walker's narrowings. Copies retain the selected
width. This is a storage model, not an RSS or timing result.
Construction directly allocates the selected width, with no temporary native
counter array; the per-cell bound is computed once from the existing compact index.
The two nonempty counter arrays and combined mask block require three allocations
per copied Knowledge.
All count reads and updates retain the same charged propagation operations;
storage initialization and copying remain outside that work receipt. Existing
knowledge allocation behavior remains infallible.

The processed-event representation preserves the two-count rules until an
absorbing operand has been processed. Its witness then settles the chain, so
later notifications leave the now-irrelevant neutral count unchanged.
Chain formation coalesces repeated identical node leaves, while distinct nodes
denoting the same atom remain separate operand events. Frozen-mask exclusion,
contradiction stopping, ordered unit scans and split ranking are unchanged.
The `regions::tests::units::evidence` regressions compare the changed transitions
with the former two-count rules over open, queued and processed operands,
including bounded work prefixes. Their scope is the transition boundary;
complete original/frozen closure remains covered by the existing tests.

The private `compact_counters_reduce_clone_payload` test reports counter and
complete Knowledge storage for 4,096 atoms with four-operand chains. Reproduce
its storage receipt through the normal test harness:

```sh
cargo test -p zetesis-ferraris --lib \
  regions::tests::counters::compact_counters_reduce_clone_payload -- --exact --nocapture
```

The `traversal_copies_only_live_knowledge_arrays` test wraps actual
`Search` state clones at 64, 512 and 4,096 atoms. Each fixture leaves eight
atoms free, visits all 256 complete candidates and compares native and selected
counter widths. The receipt counts completed `Knowledge::clone` calls,
initialized array representation bytes and the returned clones' nonempty
backing allocations, and checks that no copied source retains capacity beyond
its live arrays, since the worklists stay with the walker's scratch. The test
verifies the expected counter-width reduction across every measured split.

```sh
cargo test -p zetesis-ferraris --lib \
  regions::tests::copy_costs::traversal_copies_only_live_knowledge_arrays -- --exact --nocapture
```

This structural receipt excludes inline headers, region masks, shared indexes,
measurement storage and allocator bookkeeping. It is neither an allocator-call
trace nor a timing, RSS or memory-bus measurement. It covers the sequential
`Search` fixture, not application-wide clone traffic or parallel workers'
active and queued frontier. Those require separate observations; the retained
bytes reported by a queued frontier do not include active worker state.

Counter tests cover the representable boundary and native fallback, compare
both widths' complete original/frozen closures and split preferences, and
check clone independence. The existing packed-knowledge and metered-prefix
regressions exercise inherited knowledge and refusal receipts. The integer
representation must continue to realize the counts used by `FormulaChains`
and the `Known` relation in `FormulaBounds`; those semantic laws do not by
themselves prove the Rust width conversion. Mutable snapshots remain fully
copied; partial sharing and narrower incidence entries remain separate work.

The immutable node-to-chain map stores `Option<NonZeroUsize>`: a present link
encodes the zero-based chain position plus one, while absence remains `None`.
Both chain construction and its temporary live-chain renumbering map use this
layout. Encoding checks addition; positions in the allocated chain vectors
cannot reach `usize::MAX`, so the representation adds no admission limit.
Consumers decode to the original zero-based positions before reading chains or
counters. Absorption, live-chain order, operand order and charged work stay the
same. On a 64-bit host each map slot occupies 8 bytes instead of the previous
16-byte `Option<usize>`; the retained map has one slot per theory node. Its
vector header and allocation count are unchanged. This index belongs to the
shared `Narrower`, outside the owned `Knowledge::retained_bytes` receipt.

The private chain-link tests cover absence, checked encoding, live-chain
renumbering and original/frozen propagation under equivalent reordered chain
storage. Its storage fixture reports actual map capacities and element widths;
it excludes other index fields, temporary renumbering, knowledge, allocator
overhead and RSS. Reproduce that receipt with:

```sh
cargo test -p zetesis-ferraris --lib \
  regions::tests::chain_links::compact_chain_links_reduce_retained_storage -- --exact --nocapture
```

The immutable index stores five incidence maps in compact row form: parents,
atom nodes and atom operands in `Narrower`, and producers by head and by body
in `Producers`. Each map has one offset vector and one contiguous entry vector.
A row is a borrowed slice, in its original order and with its original duplicate
occurrences. Compaction does not change chain formation, producer identity,
propagation order, split ranking or mutable `Knowledge`. In particular, two
distinct atom nodes for one atom remain two atom-operand occurrences, while the
existing rule for an implication with the same node on both sides still counts
that node once.

For N theory nodes and A atoms, the five maps contain R = 3N + 2A rows in total.
Their logical payload is R + 5 offset words and E incidence words. On a 64-bit
host, replacing each row's 24-byte vector header by its 8-byte offset saves
approximately 16R bytes plus unused incidence capacity, less the small fixed
map-header/sentinel difference. This is a retained-storage model, not a measured
RSS or timing result. Each builder makes two traversals of its unchanged edge
stream plus linear row scans and storage initialization: O(rows + incidences)
placement work, with one temporary cursor word per row. Enumerating the source
streams also scans the nodes or producer records twice per map, so total added
construction remains linear in nodes, atoms, producer records and incidences.
There is no per-row allocation. Chain preparation first identifies interiors
with one parent and the same connective, excluding asserted roots. It then
collects each final chain once, preserving its distinct leaves in left-to-right
order. A node-indexed mark avoids repeated leaf searches. Preparation takes
O(N + E + roots) work and O(N) temporary storage; it does not copy every growing
prefix into its parent. Admitted theories retain native operand groups, while
shared and asserted nodes remain chain boundaries. The logical indexing receipt
counts every node and child occurrence. Additional storage construction passes
remain separate from that receipt, as do allocations and chain preparation.
Propagation charges the actual operand reads.

`Narrower::try_new` returns `Stop::Allocation` if compact incidence sizes overflow
or their storage cannot be reserved. Operational SAT callers propagate that
refusal. `Narrower::new` remains the infallible convenience constructor and
panics on those refusals. Neither constructor makes the existing chain and
knowledge allocations fallible, and neither adds a cancellation API. Producer
extraction retains its existing control/work contract and also propagates
compact-index allocation refusals. The row tests compare complete ordered
subsequences, including empty rows, shared nodes and duplicates; the existing
original/frozen propagation and quota-prefix tests cover the consumers. The
private `compact_adjacency_uses_less_retained_storage` test reports actual
before/after capacities on an implication ring; its receipt excludes all other
index fields, knowledge, scratch and allocator overhead.

`proofs/Zetesis/AdjacencyRows.lean` proves exact ordered row decoding from
concatenated rows and identical folds over the decoded row. Connecting the Rust
count/prefix/scatter construction to those mathematical lists remains a
representation obligation. `proofs/Zetesis/FormulaBounds.lean` proves the readings sound, the knowledge
sound (`Known`, `known_sound`), and the support cut and the sole-support
rule sound for stable models on the fragment `DisjunctiveSupport` names
(`unsupported_cut`, `sole_support_forces`); the
choice reading and the agreement of the Rust closure with `Known` are Rust
obligations. See [regions API](src/regions.rs) and
[the rule propositions](tests/integration/regions.rs).

## Checked tight producer plans

`TightPlan::compile` extracts normal and atomic-choice producers from every
original root and checks strict positive ranks on a linear-size formula/atom
graph. `TightPlan::certify` validates a proposed rank against the same complete
extraction. Source-analysis labels alone do not authorize either route. Bodies
admit conjunction, disjunction and default negation; each default-negated
interior is candidate-frozen. Constraints and support guards retain their
original truth checks. General disjunction, unnegated body implication and
positive cycles remain on the general reduct path.

`TightPlan::check` evaluates original satisfaction and every present atom's
support. A completed ranked support check proves stability without a subset
query. A false root remains an original-model failure; missing support returns
`Residual` until a caller completes a witness-based rejection. The plan retains
immutable theory identity and has separate producer, dependency, logical-byte
and work limits. An incomplete scan never supplies a successful certificate.

`TightPlan::prepare_updates` adds a reverse index to the plan: for every node,
the connectives, numeric rows, producer bodies and root positions that read it;
for every atom, its atom nodes; for every row, its guards. A `TightWorkspace`
that completed a check under such a plan keeps that evaluation and updates it for
the next candidate of the same theory: it re-evaluates, in ascending node order,
exactly the nodes with an input whose value changed, adjusts weighted sums by
the changed contributions, withdraws changed extrema, and maintains support counts and the
unsupported-atom and false-root sets. Readers have larger indices than what they
read, so every re-evaluation reads final inputs and each node is re-evaluated at
most once; each summary is a count over its inputs and moves with each changed
input. A completed check's verdict and witness therefore equal a complete
evaluation's. A large change, another theory, or a check after one refused or
stopped during its evaluation evaluates completely; a check refused or stopped
before its evaluation begins changes nothing. `TightPlan::check_work_bound`
bounds a check by either route. The mechanism comments in
[the workspace](src/tight/evaluate.rs) carry the full argument.

Each numeric reader records its row and occurrence in two 31-bit fields of the
existing eight-byte entry. Repeated conditions keep separate weights; updates
read them from the authoritative row. If the numeric columns exceed that optional
index's representation, checking retains complete evaluation. The theory itself
has no new admission restriction, and reader storage does not grow.

`proofs/Zetesis/TightPlans.lean` proves the formula-level satisfaction/support
characterization for this grammar, including original choices in both branch
orders. It does not prove the Rust extractor, rank implementation or missing
lazy source coverage. `proofs/Zetesis/TightEvaluation.lean` proves that
re-evaluating exactly the nodes whose inputs changed yields the new candidate's
node truth (`updated_values_exact`); the worklist, the index, numeric updates
and the maintained summaries are Rust obligations, checked by a differential
property against complete evaluation. Tests compare finite trees and their materialized reducts,
validate rank/root/identity/resource boundaries, and exercise the ordinary
candidate batch protocol.

## Positive producers and original constraints

`PositivePlan::compile_accounted` checks every original asserted root and
computes its least consequences once. Roots may be atomic facts, a positive body
implying one atom, an arbitrary body implying falsum, or falsum. Producer bodies contain
atoms, falsum, And, Or and exactly the truth constant `False -> False`. Positive
cycles are allowed. Choices, default negation and other implications in producer
bodies, and disjunctive asserted heads decline this specialization; a source-analysis label
or dependency projection cannot replace complete original-root validation.

The constructor builds forward incidence for atom and formula vertices. A true
atom signals its occurrences; Or needs one true child and And needs both child
occurrences, including aliases. Each vertex enters the queue once and each
outgoing incidence is visited once. No body is expanded into disjunctive normal
form. The graph is released before exact original evaluation checks roots on the
least interpretation through its first failure. A false producer is an invariant
refusal. The plan retains only its
exact-owner `Interpretation`, first failed original constraint and observations.

`least_consequences()` satisfies the producers. If `failed_constraint()` is
`None`, this interpretation is the unique answer set of the admitted original
theory. Otherwise it is not a model of the full theory, and no answer set exists;
larger classical models may still exist with nonmonotone constraints. The value
is not a solve `AnswerSet` and does not prove source completeness. The
[semantic laws and correspondence obligations](../../proofs/guide/constrained-positive.md)
separate this characterization from Rust queue/index/ownership correctness.

`PositivePlanLimits` independently bounds incidences, named bytes and cumulative
construction, propagation and original-evaluation work. Named bytes count the final header throughout
construction, temporary vector headers and observed capacities; they exclude
shared theory storage, allocator metadata and other stack temporaries. Actual
allocation slack is checked after reservation, so this is not a hard allocator
or RSS cap. A failed attempt preserves admitted work and observed peak capacity
but returns no partial plan. Cancellation, deadline, allocation and limit
failures remain refusals. `compile` delegates to the same implementation while
omitting the failure receipt. No timing gain follows solely from this API.

## Retained native aggregates

`native_aggregate::Group::new` imports already OR-coalesced tuple keys and
term-valued guards into one canonical vocabulary. Owned `Value` descriptions are
construction input; reductions borrow `TermRef` values. The alternative
`GroupData::new` admits metadata over an existing `CatalogRead` without importing
its payload. `bind_with` checks vocabulary identity and the required prefix before
returning a `GroupRef`. The caller retains that external vocabulary.

Both forms preserve complete-key equality, original occurrence order, empty
keys, typed ASP ordering and the original/frozen eligibility contract. Equal
complete keys are refused, even if their conditions coincide. Scalar, Rayon and
wgpu callers consume the same borrowed group; device preparation adds its own
numeric capability checks. Admission alone establishes no formula truth or
answer-set membership.

`AdmissionLimits::max_bytes` retains the logical transferred-carrier measure.
The separate `max_storage_bytes` bounds named canonical capacities, metadata,
duplicate-check scratch and publication overlap. Owned admission includes its
vocabulary; borrowed admission excludes the caller's catalog. Caller ingress,
shared theory payload and allocator bookkeeping are outside this dimension.
`Statistics::storage_bytes` and `storage_peak_bytes` report canonical admission
capacity separately from the legacy logical fields. These are bounded component
receipts, not process RSS. Refusal returns its typed cause and accounted prefix.

## Finite scalar aggregates

`append_aggregate(nodes, elements, comparison, bound, limits, control)` appends a
formula to a `FormulaNodes` owner. It returns an absolute root index,
appended-node and operand counts, translation profile and statistics. The root
is not asserted and no surrounding rule is added. Compilation uses Boolean
connectives and native nonnegative thresholds; it introduces no semantic atoms
or separate support rules.

Each `AggregateElement { weight: i32, condition: usize }` represents one distinct
whole tuple and its existing eligibility formula. Use weight one for `#count` and
the integer first tuple component for `#sum`, `#min` or `#max`. The caller must group equal complete
tuples and OR all their eligibility conditions before calling; equal weights are
not enough to group tuples. Arbitrary formula conditions, including default
negation, remain intact. In particular, an eligibility formula `p or not p` must
not be replaced by true.

The constructor admits a fixed `i64` scalar guard and `Eq`, `Ne`, `Lt`, `Le`, `Gt`
or `Ge`. The caller handles source local bindings, tuple expansion, assignment
values, multiple guards, head choices and source origins. Source intervals in a
guard, undefined/nonnumeric weights, `#sum+` and theory aggregates are not
implemented. Numeric `#min` and `#max` use the separate constructor below.
Default negation is added afterward as
`Implies(root, falsum)`; it must not be implemented by inverting the comparison.

The general translation uses one implication for every failing subset Δ:

```text
AND over failing Δ: (AND of conditions in Δ) -> (OR of conditions outside Δ)
```

Empty conjunction/disjunction mean true/false. Each complete subset antecedent,
consequent and failing-clause conjunction with at least two children retains
one native group; singleton groups reuse their child. This is the finite formula
translation from [Abstract Gringo, corrected v2, §4.7](https://arxiv.org/pdf/1507.06576v2).
Tuple grouping preserves each tuple's eligibility in both the candidate and the
frozen reduct because disjunction preserves the union of its alternative supports.
Grouping does not justify simplifying conditions by classical truth alone.

For nonnegative weights, a native formula `G(k)` reads one shared contribution
row and tests whether its selected weights sum to at least k. Bounds at most
zero or above the total become constants. Bounds equivalent to a conjunction or
disjunction retain that simpler formula. `>` shifts the threshold; `<` and `<=`
negate it. Equality conjoins `G(k)` with `not G(k+1)`. Not-equal uses
`G(k) -> G(k+1)`, preserving the implication needed at a nonconvex guard.

This follows the reduct equivalence and monotone/antimonotone laws in
[Ferraris, §§3.2–3.3, Propositions 12–13](https://arxiv.org/pdf/0812.1462).
For the not-equal specialization, frozen condition truth can only remove eligible
elements. If the candidate sum is below k, the implication's antecedent is frozen
false; if it equals k, the entire root is frozen false; if it exceeds k, the
implication tests whether the reduct-eligible sum is below or above k. This
argument requires nonnegative weights. Signed weights always use the full subset
implications and are never complemented and shifted by classical algebra.

For example, `p :- #count {1:p} != 0.` has only the empty stable model, whereas
`p :- not #count {1:p} = 0.` also has `{p}`. Both are regression cases. The
constructor is source-backed executable code; its aggregate translation has not
been refined into Lean.

## Shared comparison families

`FormulaNodes` owns the node, Boolean operand and numeric contribution arenas
when compilations share a formula. Its scalar, family and extremum methods and
the free functions use the same owner and retain completed topology validation. Raw `FormulaParts`
ingress starts unchecked. Checked appends extend a fully validated prefix;
they cannot skip an unchecked raw prefix. Read access leaves earlier rows
immutable. `FormulaTransaction` commits or rolls back every arena suffix; detachment
returns a complete suffix with absolute child IDs and rebased arena spans.
Rollback and detachment restore the checkpoint's validation frontier as well as
its buffer lengths. Reserved capacities may remain larger after refusal.

Every call still checks node and operand ceilings, tuple conditions and control.
A failed compiler reports its spent work without returning a formula. Consuming
`into_parts()` transfers every arena and discards topology evidence; a new
owner validates that topology again. A completed numeric-shape check survives
an exact copy, but remapping or raw construction requires it to be repeated. There is no node-only extraction or
truncation path. Reuse changes validation work, not aggregate semantics.

`FormulaNodes::prepare_admission(atoms, roots, limits)` instead consumes the owner
and retains its topology evidence in one opaque `TheoryAdmission`. Its `work()`
reports the remaining scan charge of the fixed `admit()` route: `2N + R`
for completed topology. Raw or incompletely checked input additionally charges
`E` logical edges, numeric rows and their declared entries, and descriptors.
Both routes independently recount logical occurrences, inspect every node for
atom-universe validity and check every root. Dimension, arena and padding bounds
remain unchanged. This is a documented pre-admission scan charge, not elapsed
instructions or the actual prefix visited before an early refusal. Preparing
moves the buffers without allocation or copies; successful admission retains the
usual shared handle allocation. Raw `Theory::new` keeps its complete validator.
The consuming door depends additionally on the transaction/frontier lifecycle;
that correspondence is distinct from the raw-constructor proof.

`append_aggregate_family(nodes, elements, guards, limits, control)` compiles an
ordered list of `AggregateGuard { comparison, bound }` against one identical
coalesced element family. It returns one root per guard, preserving order and
duplicate requests. `AggregateFamilyLimits` contains the existing aggregate
limits plus `max_guards`, which bounds the output-root vector independently.
The single-guard operation uses the same ownership and accounting contract.

For nonnegative weights, all requested thresholds share one contribution row.
Construction and retained storage are O(elements + guards), independently of the
bounds' magnitudes. Each evaluator may read that row for each threshold, so its
logical occurrence charge remains O(elements × guards). Equality and not-equal
keep their comparison wrappers. This preserves the same failing-subset and
frozen-reduct semantics as individual compilation.

Signed families share validation and constants, then compile the full
failing-subset formula for each guard. Work and subset limits apply cumulatively
to the whole transaction. A later guard that exhausts a limit rolls back every
new node; callers never receive a partial root family. Empty families still
validate the prefix and conditions and poll control, but append no nodes.
Temporary-state accounting counts contribution columns and requested bounds, or subset bits, excluding returned
roots and DAG storage. Root storage is capped by `max_guards`, whose default is
4,096; existing aggregate defaults are unchanged.

The caller must establish that tuple keys and eligibility conditions are the
same for every requested guard. In source assignment, this requires a complete
fixed support universe and independence from the changing assignment target.
This numeric constructor neither checks source binding independence nor proves
a source cache valid. Interning an appended DAG remains a separate transform.

Eight portable family tests compare 6,300 exhaustive guard configurations and
192 generated families with an independent full failing-subset definition, for
all two-atom candidates and tested reduct interpretations. Further checks cover
guard order, duplicate guards, extreme bounds, zero weights, inclusive limits,
empty families, cancellation and rollback after a later signed guard stops.
A 16-element count family covering every equality and a duplicate request uses
one contribution row; its completed work is compared with separate calls.

## Numeric minimum and maximum

`append_extremum(nodes, elements, extremum, comparison, bound, limits, control)`
appends a `Min` or `Max` comparison over the same coalesced tuple elements. The
numeric first component may be any `i32`, including negative and extreme values.
`ExtremumBound` is `NegativeInfinity`, `Number(i64)` or `PositiveInfinity`, with
conversions from `i32` and `i64` for direct numeric arguments. Infinite guards are
distinct from the smallest and largest integers. The empty minimum is `#sup`;
the empty maximum is `#inf`, following
[Abstract Gringo, corrected v2, §2.1](https://arxiv.org/pdf/1507.06576v2).
Nonnumeric or explicitly infinite element values are outside this numeric API.
Source assignment and the discovery of possible assignment values remain caller
obligations; this constructor alone admits no additional source program.

For maximum, `G` is the disjunction of conditions whose value is at least the
guard, and `H` uses strictly greater values. For minimum, these tests reverse:
`G` uses values at most the guard and `H` uses strictly smaller values. At the
appropriate empty-set sentinel, `G` includes true. The remaining comparisons
use these two monotone formulas:

| Comparison | Maximum | Minimum |
| --- | --- | --- |
| `>=` | `G` | `not H` |
| `>` | `H` | `not G` |
| `<=` | `not H` | `G` |
| `<` | `not G` | `H` |
| `=` | `G and not H` | `G and not H` |
| `!=` | `G -> H` | `G -> H` |

This is a linear factorization of the full failing-subset formula, justified by
the same monotone/antimonotone laws above. For `!=`, frozen conditions can only
remove eligible elements. When `G` is candidate-false its implication freezes
to true; at equality the entire root freezes to false; when both `G` and `H`
hold, the implication retains exactly the forbidden equality test on the
reduct-eligible elements. For minimum this argument follows increasing witness
sets for `<=` and `<`, rather than the order of numeric results. It requires no
sign restriction on the finite values. Default negation still wraps the result
with implication to falsum. For example,
`p :- #min {1:p} != #sup.` has only the empty stable model, while replacing its
body with `not #min {1:p} = #sup` also allows `{p}`.

The extremum profile charges prefix validation and a linear input scan. It adds
at most `2*n + 4` nodes and retains no dynamic threshold rows or subset carrier;
`max_states` and `max_subsets` can both be zero. Fixed local accumulators are not
counted as dynamic state cells. Signed extremes introduce no threshold shift or
integer negation. Work, nodes, elements, control polling, source-origin capacity
and transactional rollback follow the same contract as `append_aggregate`.

Seven portable tests check 12,600 exhaustive configurations and 192 generated
configurations against both direct selected-value semantics and the independent
full failing-subset formula. They compare every two-atom frozen candidate and
tested interpretation, including interpretations outside the candidate. Separate
cases cover both infinities, empty and tied values, composite and default-negated
conditions, all integer endpoints, malformed DAGs, exact budgets, cancellation
and a 4,096-element linear compilation with no subset or state budget.

Three optional equivalence tests compare 840 complete recursive source programs
with clingo, covering all comparisons, both infinities, zero/one/two default
negations, tuple coalescing, ties, interior numeric endpoint neighbours and
extreme element values. A fourth test characterizes the six known discrepancies
below; its successful execution does **not** count as six equivalence passes.

```sh
cargo test -p zetesis-ferraris --test integration -- --ignored extrema_clingo::
```

### Known clingo numeric-endpoint compatibility gaps

The direct kernel follows exact finite integer and infinity semantics. clingo
5.8.2 disagrees for the following original source shape:

```text
p :- #FUNCTION {W,k:not p} OP W.
```

| Function | `W` | `OP` |
| --- | --- | --- |
| `min` or `max` | `-2147483648` or `2147483647` | `!=` |
| `min` | `2147483647` | `>` |
| `max` | `-2147483648` | `<` |

Each of these six cases has `{}` and `{p}` under the full failing-subset
definition; clingo 5.8.2 returns only `{p}`. Adjacent interior guards agree.
The operational cause has not been established by this kernel work, and no
integer wraparound has been introduced to imitate the observation.
[The boundary evidence](tests/fixtures/extrema-clingo-5.8.2-boundaries.json)
retains all 24 endpoint/comparison probes, their exact source, raw clingo output,
ground text and separate equivalence/mismatch classification.
`known_clingo_integer_endpoint_gaps_are_reported_separately` reads the six known
mismatches from that record, checks each family against the kernel and against
clingo, and requires reassessment if the oracle changes.

A frontend promising clingo compatibility must refuse evaluated numeric min/max
guards at `i32::MIN` and `i32::MAX` until an explicit compatibility policy is
implemented. This restriction does not apply to the direct mathematical kernel,
nor does it identify `#inf`/`#sup` with numeric endpoints. No universal source or
clingo compatibility claim follows from the successful kernel tests.

## Aggregate compilation bounds

`AggregateLimits` independently caps input elements, absolute total DAG nodes,
logical child occurrences, charged work, peak threshold/subset-state cells and
enumerated subsets. `max_operands` bounds both logical occurrences and raw arena
length, including the existing prefix; inline pairs and implications each count
two occurrences. Each temporary connective row obeys that same inclusive bound.
Complete extrema witness sets retain native disjunctions without DP states.
The threshold profile stores one contribution row and the requested bounds.
Its construction cost is linear in those populations, rather than in the
numeric magnitude of a bound. Signed compilation is exponential and admits the
entire subset count before enumeration; `max_subsets` includes the empty subset.
The threshold profile does not enumerate subsets. A 64-element exact-eight count
is covered by tests with a zero subset budget.

Existing edge topology and element indices are checked under the work budget.
`Theory::new` remains responsible for validating atom-universe indices. Every
charged operation polls shared cancellation/deadline control; storage reservations
and arithmetic are checked. The state count excludes DAG storage, temporary
connective operand rows and allocator overhead; operand rows have their separate
ceiling. All ceilings are inclusive, and zero is a real ceiling.

On failure, both appended suffixes are removed and the original node and operand
prefixes remain unchanged; reserved capacities may have changed. Error statistics
report work done before rollback. Callers maintain origin tables separately and can clamp the total
node limit to the number of origins they can admit. Any stopped compilation is a
refusal, never an unsatisfiable formula.

Eight portable aggregate tests cover 6,300 exhaustive configurations and 192
generated configurations against independent frozen-condition semantics, checking
all two-atom candidate/tested worlds, including tested worlds outside the
candidate. They also cover empty aggregates, zero/signed/extreme weights, repeated
condition IDs for distinct tuples, exact budgets, rollback, bad DAG edges and
control interruption. Two optional tests compare 152 complete small recursive
source programs with clingo, including OR-coalesced tuples and default-negated
aggregates:

```sh
cargo test -p zetesis-ferraris
cargo test -p zetesis-ferraris --test integration -- --ignored aggregate_clingo::
```

The optional subprocesses use temporary files, a five-second deadline and a
64-KiB captured-output ceiling. clingo is only an independent test oracle.

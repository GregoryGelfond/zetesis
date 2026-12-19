# Source programs and grounding

Source processing and solving are separate library capabilities. themelios owns
syntax, logical terms, program structure and source provenance.
`zetesis-themelios` checks the supported semantic profile and lowers it into
a finite formula theory. It also retains objective and
observation data associated with that representation.

Text and canonical logical input meet at the same formula preparation compiler.
`prepare_formula` parses and raises checked source; `prepare_program_formula`
accepts `Arc<Program>` after bounded logical inspection. Both retain the original
canonical program, prepare the same scoped IR, and expose eager, hybrid and
adaptive materialization through `PreparedFormula`. The schedules keep their
existing applicability and cumulative budgets; none performs answer search.

The [source API](../rust/source.md#validate-input-and-control-preparation)
distinguishes validation without grounding, declaration purposes and cooperative
preparation control. Successful materialization retains the same complete-support
and reduct obligations.

Successful parsing is only the first boundary. Profile admission, binding
safety, arithmetic evaluation and resource limits can still fail. A frontend
syntax diagnostic, an unsupported zetesis construct, and an exceeded resource
ceiling have distinct meanings; none denotes an inconsistent program.

Possible support also supplies substitutions for source validation. An
aggregate assignment publishes possible heads from its carrier,
`{measure(S) | R ⊆ S ⊆ P}`, where `P` holds the tuples the completed support
makes possible and `R` the required ones: a tuple is required when one of its
elements' conditions consists only of comparisons, intervals and
`#true`/`#false`, with no atom of either sign, or of those and positive atoms of
[certain predicates](#certain-predicates). This `R` under-approximates the
tuples every interpretation contains: in `#count{1 : p; 1 : not p}` the tuple
`1` is in every interpretation, but neither condition qualifies, so it is not
required. Source validation checks the families that read those heads over the
carrier's values; that is the definition of the proposal family (see the
language reference's
[arithmetic families](../reference/language.md#numeric-boundaries-and-refusal-meaning)),
and a sound sharpening of `R` redefines it in the same way. A default negation
that support completion has [decided](#certain-predicates) narrows support in
the same direction. A rule whose body contains `not p` contributes no
answer-set atom when `p` is a fact of a certain predicate, and it then supports
no head: in
`p. d(2147483647). h(X) :- d(X), not p. k(X+1) :- h(X).` the rule of `k` has no
instance, so nothing overflows and the program is admitted with its two facts.
The excluded instance's own body and ordinary head are still validated as
written, and a negation that is not decided prunes nothing: with `{p}.` in
place of the fact, `h` stays possible and the overflow is reached.

The [checked source-preparation example](../rust/source.md) follows
`prepare_formula`, the retained analysis basis, `ground` and a complete CPU
collection. It contrasts two Boolean source families whose different counting
identities must survive materialization.

## Preserving source identity

`ProgramSite` carries an original canonical `StatementId` and optional real
source coordinates. IDs are assigned before normalization and remain tied to the
retained original program through generated rules, objectives and delayed work.
Constructed statements have identity without invented spans. Parsed coordinates
remain diagnostic evidence, including merged source occurrences. Keyed-constraint
rewriting uses this explicit statement association through canonical analysis
merges; ambiguous multi-statement projections remain written.

themelios's canonical choice collections preserve multiplicity through their
public `Identity` classification: repeated atomic elements merge by content,
while Boolean entries remain distinct. The formula compiler consumes those
counted entries directly. Provenance identifies original source evidence; it
does not determine counting identity or require a fabricated span for a
constructed value.

Each Boolean literal/condition pool product alternative receives a distinct
occurrence key before grounding. Grounding witnesses of that expanded occurrence
share its key. Separate enclosing rule groups remain separate. The original
written-element family is retained independently for arithmetic definedness and
warning handling, so changing a counting key cannot suppress required validation.
The [finite-occurrence laws](../lean/correspondence.md#representation-and-source-laws)
state the mathematical key and activity contract; Rust expansion and lowering
remain separate correspondence obligations.

Source and syntax limits still apply before raising and canonicalization. Typed
formula inspection bounds logical structure and retained provenance before
normalization. Both receipts retain the original canonical program in addition
to prepared/analysis structures; source receipts also retain original bytes.
Sharing the caller's `Arc` avoids copying that input but keeps its entire
allocation alive through preparation, grounding and retained typed failures.
Expansion budgets bound subsequent retained work. These logical limits exclude
allocator overhead and are not process-memory measurements.

At the formula boundary, tuple activity and atom permission remain independent.
For `{a}.1#count{1:#true:a;1:b}1.`, `a` activates the shared tuple through its
Boolean occurrence; an eligible selected `b` activates that same tuple through
an atomic occurrence. The tuple contributes once, while only positive atomic
head occurrences can supply atom permission. Neither a true Boolean nor a
satisfied bound supplies support for an atom in its condition. The exact three
answers `{a}`, `{b}` and `{a,b}` are covered by the maintained
[Boolean element contracts](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-themelios/tests/integration/boolean_element_contracts.rs).

`BooleanHeadElements.coalesced_group_in_context` proves preservation for an
assumed keyed row family and covering atomic permissions;
`boolean_group_in_context` establishes that a Boolean-only measured head filters
the context's answers without supplying new atom support. Their
[proof boundary](../lean/correspondence.md) leaves source occurrence assignment,
Rust formula construction and execution refinement open. These are obligations
of zetesis's source bridge and solver; this architectural account is separate
from teaching themelios's parsing and logical-program APIs.

## Fixed facts and pairwise exclusions

During formula emission, positive body occurrences of explicit facts become
true. Their fact roots, atom identities and source origins remain in the theory.
Those retained roots require the facts in every original and reduct model, so
the substitution preserves answer sets in that context. Complete support and
arithmetic validation still run; this does not prune possible support or rewrite
negative literals and objectives.

A complete family of pairwise exclusions over distinct atoms can be represented
by one native at-most-one constraint. The compiler certifies every unordered
pair within each connected component of one authored constraint; duplicates or
reversed pairs cannot fill a missing pair. Eager emission retains ordinary
constraints for uncertified components. Hybrid emission retires a streamed
template only when its entire validated family moves into the core: each
certified component as its native constraint, and each two-atom component as its
pair constraint, once, which no native constraint would make smaller. An
incomplete larger component keeps the whole template streamed. Both paths use the
same collector and existing native threshold operations. The
[compiler contract](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-themelios/docs/pairwise-exclusions.md)
states the eligibility and costs; the
[pairwise-exclusion laws](https://github.com/GregoryGelfond/zetesis/blob/main/proofs/Zetesis/PairwiseExclusions.lean)
prove original and frozen-reduct equivalence for a complete pair family.

A symmetric positive source constraint can also be grouped before enumerating
its unequal pair product. The eager emitter checks one `X != Y` comparison and
matching positive flat atom occurrences under X/Y exchange. All other variables
remain an exact typed shared key. Two fresh one-lane traversals first establish
which keys have distinct partners, then construct conditions only for those
keys. Witnesses combine with Any within a lane; different typed lanes remain
separate unit occurrences even if their condition formulas coincide. The
common guard stays outside the at-most-one count. Like any body it reads an
explicit fact or an atom of a [certain predicate](#certain-predicates) as true,
and nothing else from support. This route preserves semantic atom identity and source provenance
while permitting different internal indices and search order. Its actual
one-lane work, substitutions and live storage use the existing allowances.
The [grouped source contract](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-themelios/docs/grouped-exclusions.md)
states the exact grammar, failure and ordering boundaries; the
[grouped witness laws](https://github.com/GregoryGelfond/zetesis/blob/main/proofs/Zetesis/GroupedWitnessExclusion.lean)
separate the mathematical equality from Rust correspondence obligations.

### Certain predicates

The substitution of explicit facts at the head of this section applies also to
atoms the program derives from its facts alone. A rule is *definite* when it
has one ordinary head atom and its body holds only positive atoms, comparisons,
argument checks, guards, binders, intervals, and the decided negations and
exact assignments defined below. A predicate is *certain* when every rule that
can derive one of its atoms is definite and reads only certain predicates; a
predicate only facts define is certain. Any other default negation, a
projection, a conditional literal, any other aggregate, a head guard or any
disjunctive, conditional or choice head removes the predicates the rule
derives, and a predicate that reads a removed one is removed with it.

The rules of the certain predicates are a definite program, and completed
support derives a head from exactly the rows their positive atoms and
comparisons admit. The supported atoms of a certain predicate are therefore
that program's least model: each has a derivation from facts. The roots of those
rules stay in the theory, so each such atom is forced into every original and
reduct model, as a fact is, and a positive occurrence of it in a body becomes
true
([`CertainAtoms.derived_stable`](https://github.com/GregoryGelfond/zetesis/blob/main/proofs/Zetesis/CertainAtoms.lean)).
In `c(1..3). d(X) :- c(X). {p}. q :- d(1), p.` the last rule is emitted as
`q :- p`. The condition of a choice element or of a conditional disjunct is a
body and is read the same way. Heads and objective queries are emitted as
written, and so is a default negation that is not decided.

A default negation over a flat atom, at the top level of a rule's body, is
*decided* when the atom's predicate is certain and its relation is complete
whenever the rule is read. Support completion
[waits for that](#completed-possible-support): a rule with a head that
negates an atom of a certain predicate is not traversed until the dependency
components of the atoms it negates, where they come before its heads', are
complete. Over a complete
relation of a certain predicate a supported atom holds in every answer set and
an unsupported one in none, so `not a` is false for a supported `a` and true
otherwise, and `not not a` the reverse. A row of the rule under which such a
literal is false derives no head, and a rule whose other literals are definite
keeps its head predicate certain. The direct evaluation of a complete stratified
normal source passes over the same rows, so the atoms it publishes are those
of the completed support. In
`c(1..3). e(1). d(X) :- c(X), not e(X). {p}. q :- d(2), p.` the support of `d`
is `d(2)` and `d(3)`, both hold in every answer set, and the last rule is
emitted as `q :- p`. The certain predicates thus include what follows from a
program's facts through flat rules and plain assignments that negate only what
earlier components have settled. A rule with a conditional literal, or an
aggregate that is no plain assignment, is not definite, so the stratified
part of a program can be larger than its certain part.

Emission reads the completed support, where it decides a little more. In the
body of a rule with a head, `not a` is false when `a` is an explicit fact or a
supported atom of a certain predicate, and true when `a` is outside the
support, whatever its predicate, since no rule can derive it
([`DecidedNegation.absent_stable`](https://github.com/GregoryGelfond/zetesis/blob/main/proofs/Zetesis/DecidedNegation.lean)).
A false literal drops its instance and a true one leaves the body; in neither
case does the occurrence name its atom. Emission therefore drops every
instance support completion omitted, and may drop more: it reads the
completed support whatever the atom's predicate and component, so
`p :- not q. q :- p, r.` is emitted without `q`, which nothing supports. A
constraint's body decides a fixed atom only, and a constraint dropped that way
still names the atoms of its other literals, so that a constraint grounded
into the theory and one checked against the source name the same atoms. A
negation whose atom is supported, is no explicit fact and belongs to an
uncertain predicate is emitted as written, and so is every negation inside a
conditional literal, a projection such as `not q(_, X)`, or an element of an
aggregate or a choice.

clingo decides such negations while it grounds, component by component. It
tracks facts atom by atom where this analysis decides by predicate, so a
negation over a predicate that a choice also derives stays in the theory here.

An aggregate assignment reads certainty through its elements. A tuple that an
element yields from certain atoms and comparisons alone is in every
interpretation, so it is required. That is true of the completed support only:
a relation that still grows would give too few required tuples. The requirement
is therefore read only where the relations are complete: by a rule whose
predicates all lie in dependency components before its heads', which support
completion [traverses once](#completed-possible-support), after those
components reached their fixed point; by any other rule with a head, for the
elements support completion holds it back for; and by a constraint, which is
grounded after completion. `c(1..3). n(N) :- N = #count{X : c(X)}.`
supports `n(3)` alone, where a count over an uncertain condition supports each
of `n(0)` to `n(3)`.

A required tuple can decide whether a recursive assignment reaches a fixed
point. In `f(3). {p(N)} :- N = #count{V : p(V); V : f(V)}.` the count is at
least one, because the fact's tuple is required, and its values end at 3, whose
head adds no tuple: the program has the one answer set `f(3)`. If that tuple
were optional the count would propose 0, `p(0)` would add a tuple, and every
round would propose one value more.

A tuple is required through the predicates of its element, never through one
row, and only through certain predicates. clingo tracks facts atom by atom and
simplifies as it grounds, so it finishes some programs of this shape that
still propose without end here:

- a seed of the recursive predicate itself, as a fact or through a rule over
  facts: `p(1). {p(N)} :- N = #count{V : p(V)}.`, where clingo stops at
  `p(1)`. A choice or an assignment that also derives the predicate leaves it
  uncertain;
- an element over a predicate that a choice also derives, or that the facts
  decide only through a guard aggregate, a conditional literal or a negation
  that is not decided;
- an element whose own condition holds a default negation.

A decided negation in the rule's body does stop its proposals:
`stop. {p(N)} :- N = #count{V : p(V)}, not stop.` has the one answer set
`stop`. Counting the seed through a predicate of its own,
`s(1). p(X) :- s(X). {p(N)} :- N = #count{V : p(V); V : s(V)}.`, makes its
tuple required.

An assignment is *exact* when every element of it is required in this way. Its one value is then the aggregate's value in every interpretation, the
rule supports exactly the heads that hold, and its head predicate is certain as
well: a rank `r(C,R) :- c(C), R = #count{D : c(D), D <= C}` over `n` facts
supports `n` atoms and feeds certain predicates in turn. An objective's
assignment is not read this way and substitutes every value its tuples allow.

Certainty changes which atoms an assignment or a rule with a decided negation
supports, and so which atoms and objective priorities a theory names. It
changes the answer sets of no admitted program. A positive flat source has
only certain predicates.

It does decide which programs are admitted, in one direction, because
arithmetic is evaluated at the values an assignment can still take, and in the
instances a decided negation leaves, and no other (the
[language reference](../reference/language.md) states the rule).
`c(1..3). p(Y) :- N = #count{X : c(X)}, Y = 2000000000 * (4 - N).` is admitted
with `p(2000000000)`; over an uncertain condition it overflows at the count 0
and is refused. A zero divisor decides nothing: `Y = 6/(N-3)` in its place has
the one instance `N = 3`, which divides by zero and is omitted with a warning,
as it is beside the defined instances that an uncertain count adds.

The same follows wherever those values are read. The assignment's head has
only the atoms its values support, so a rule, a constraint, a choice body, an
aggregate element or a weak constraint that reads the head, directly or
through other rules, has only those instances: after
`n(N) :- N = #count{X : c(X)}.` the rule
`z(Y) :- n(N), Y = 2000000000 * (4 - N).` is admitted too, and
`z(Y) :- n(N), Y = 6/(N-3).` has its one instance omitted with a warning. An
assignment need not be exact for this: when some of its tuples are required
and others are not, it takes fewer values than it did. That includes a rule
held back for its required tuples.
`f(3). {p(N+1)} :- N = #max{V : p(V); V : f(V)}, N < 6.` is admitted with its
one answer set `f(3)`, where the empty maximum had refused it at `#inf + 1`.
In `f(3). {p(Y)} :- N = #count{V : p(V); V : f(V)}, N < 2, Y = 6/(N-1).` the
one value 1 divides by zero, so the rule has no instance and keeps its
warning.

A decided negation has the same effect on what reads its rule's head. In
`blocked. d(2147483647). h(X) :- d(X), not blocked. k(X+1) :- h(X).` the rule
of `h` supports nothing, so the rule of `k` has no instance to overflow in,
and the program is admitted with its facts as its one answer set. Of the
instance the negation excludes, the body and an ordinary or disjunctive head
are still validated as written: `h(X+1) :- d(X), not blocked.` in its place
overflows and is refused, and `h(1/X) :- d(X), not blocked.` over `d(0)` keeps
its warning. The elements of a choice, of a head aggregate and of a
conditional disjunct are a later stage, which an excluded instance does not
start: `{h(X+1)} :- d(X), not blocked.` is admitted, and a zero divisor in
such an element still keeps its warning. A growth that a
decided negation stops ends: `stop. p(0). p(X+1) :- p(X), not stop.` has the
answer set `{stop, p(0)}`. With a choice `{blocked}.` or `{stop}.` in place of
the fact nothing is decided, and both programs are as before: the first is
refused for the overflow, and the second does not finish.

The substitution rests on the roots that derive each atom, so emission checks
them on the theory it built rather than taking them from the analysis. Every
instance that derives an atom of a certain predicate has one ordinary head and
a body read as true, so each of its producers is an unconditional ordinary
root; an explicit fact has at least its own. Once no further body will be read,
emission requires exactly that of every atom it read as true, at a positive
occurrence or under a decided negation, and publishes nothing otherwise. A
choice, a disjunct, or a negation or an atom left as written in any producer
of a wrongly certain atom fails the check. It does not examine
why an exact assignment was emitted as its one value, which rests on the
listing of its required elements, nor a predicate no body reads. A constraint
that a hybrid schedule grounds into the core once every producer is emitted
reads certain atoms as any body does and is covered by the check. A constraint
that stays streamed is checked against the source as written and reads no
certain predicate.

## Shared aggregate guards

Multiple written bounds on one completed nonnegative tuple contribution set use
[`append_aggregate_family`](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-ferraris/src/aggregate/family.rs).
The source bridge evaluates every bound in order, retains its numeric or logical
comparison meaning, then validates the existing DAG and tuple conditions once.
One shared contribution row supplies the native threshold roots; canonical remapping and the
original conjunction retain both original and frozen-reduct truth. Logical
constant guards still affect that conjunction and exclude optional numeric count
capture. A false bound never suppresses evaluation of a later bound. The enclosing
rule retains its source origins.

When a family needs numeric thresholds, its nonconstant boundary guards remain
on that row as well. This keeps implications between bounds available to
propagation: a count below two is also below three. Equivalent “any” and “all”
bounds use common numeric boundaries. A family containing only these Boolean
cases still simplifies to conjunctions and disjunctions.

Positive weights are divided by their common divisor, and each threshold is
rounded upward in the new units. For example, weights of two can never total
three: the requirements “at least three” and “less than four” become opposing
guards at two. Equality and disequality comparisons normalize both of their
thresholds separately. Conditions, tuple multiplicity and frozen truth are
preserved; signed aggregates retain their separate compilation route.

The preservation obligation is pointwise: each grouped guard root must have the
same original and frozen-reduct truth as its separately compiled counterpart
over the same completed contributions. Conjunction then preserves the written
bound group. [`Thresholds.threshold_query_exact`](https://github.com/GregoryGelfond/zetesis/blob/main/proofs/Zetesis/Thresholds.lean)
proves the classical nonnegative recurrence; it does not prove the shared Rust
DAG or its Ferraris equivalence. The scalar-versus-family regressions check both
truth relations, while that implementation refinement remains open.

This grouping applies to written guard lists of at least two entries whose
completed numeric contributions are all nonnegative, including counts and choice
bounds. Extrema and single-guard lists retain their existing compilation routes.
Any negative contribution retains scalar compilation because the scalar subset
ceiling applies independently to each guard; the family API instead has a
cumulative subset ceiling. Assignment proposal families already use the family
primitive and share the same source-side call and receipt handling.

An assignment aggregate's retained family is identified by its source occurrence
and the inherited variables read by its element tuples and conditions. Other
bindings do not duplicate that family. The assignment value and its written
guards still select the appropriate formula in each rule instance. These
families belong to one completed support snapshot; they never carry results
across growing support rounds. Complete tuple identity and eligibility formulas
remain unchanged, including their frozen-reduct meaning.

One final builder owns the family's term coordinates and registry. A completed
candidate-value carrier is its first stage; native tuple conditions and guard
roots are later stages in the same entry. Independent cursors share the carrier
but keep their own current frames and traversal positions. Only the explicit
completed-query capability enables this retention. Growing support and other
builders keep their existing construction paths, and no formula-node identity
crosses builders.

For eligible families, the completed producer also retains the ordered tuple
occurrences, requiredness and local-plan evidence. Final emission still runs its
joins against the current frame and constructs current eligibility formulas.
Replay requires the same source, support, vocabulary and projected inputs, plus
matching element geometry and an immutable local-plan certificate for each
nonempty condition. Empty conditions have their explicit one-row case. Missing
or incompatible evidence selects ordinary native construction; a resource or
cancellation failure propagates instead of selecting a fallback. Matching tuple
sets alone does not justify ordered replay.

The row and key-byte ceilings apply when a completed family is first retained,
including a carrier whose later filters emit no formula. Native element and
guard-root ceilings retain their existing units and publication points. Support
storage includes actual shared-owner headers and reference-count control words,
carrier and occurrence buffers, and simultaneous scratch. A requested allocation
is checked before it contributes to the observed capacity peak. A failed stage
publishes no partial carrier or native stage; performed work and any already
interned source coordinates remain accounted.

This is common CPU-side source preparation for subsequent CPU or GPU solving.
It adds no device-side grounding or parallel join policy. Applicability and
end-to-end cost still require measurement; carrier reuse does not imply that
all families can replay their occurrence streams. The [ordered correspondence
boundary](../lean/correspondence.md#ordered-aggregate-family-replay) separates the
Lean laws from the remaining concrete Rust obligations.

Assignments coalesce complete tuple keys before constructing proposals, and
split them into required keys, those with an occurrence from an element whose
condition the local join decides, and optional ones. Both proposal sites, the
support rounds and final grounding, read that one bit of each element, so every
value support completion proposes has a root in final grounding's family. Each
distinct key of a count contributes one, regardless of its first field or how
many witnesses produce it. On success,
[`formula_assignment::counts`](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-themelios/src/formula_assignment/counts.rs)
constructs exactly the ordered values `|R|..=|R|+|O|` for the required keys
`R` and the optional keys `O`, using checked increments in one bounded buffer.
The carrier still includes values correlated conditions cannot realize: the
original aggregate equality decides truth, and proposal traversal preserves
required source warnings and errors. Value, storage, work and cancellation
checks remain active.

Weighted assignments compute distinct sums in ascending order: the total of
the required weights, summed exactly, plus every subset sum of the optional
ones. The
[`sum operation`](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-themelios/src/formula_assignment/sums.rs)
merges checked sorted runs seeded at that total, so every value a run holds is a
carrier value and a checked addition fails exactly when a carrier value leaves
`i32`. For a sufficiently dense nonnegative range, it can instead retain one bit
per reachable sum above the seed and add each weight by shifting and uniting
those bits. A work and storage comparison includes conversion costs; sparse or
signed contributions use the sorted operation. Each optional occurrence remains
independent, including repeated weights. The operation consumes its input once
and returns the same ordered numeric buffer; packed words are temporary storage.
Allocation, overflow, cancellation and resource failures remain explicit.
These proposals may include sums that correlated conditions cannot realize;
the original aggregate still determines truth. `#min` and `#max` assignments
with a required key propose the required extremum and the optional values
strictly before it, without the empty value.

Independent compilations share the ground builder's `FormulaNodes` owner. It
retains the node, operand and numeric arenas and the extent of committed topology
validation; subsequent compilers inspect only the unchecked suffix. Reading
borrows complete child rows. Checked logical appends extend a fully validated
prefix; raw ingress remains unchecked. Append transactions own every arena suffix. Rollback or
detachment restores their lengths and the checkpoint's validation frontier;
validation discovered through newly appended arena cells is discarded with them.
Canonical remapping cannot give replacement nodes removed validation. There is
no second formula representation or cached aggregate result in this mechanism.
Every call still checks its node and operand ceilings, tuple conditions and
control. Raw constructors retain full validation.

Final source admission consumes that same owner through
`FormulaNodes::prepare_admission`, retaining topology evidence until its fixed
`TheoryAdmission::admit` route runs. The core supplies the remaining scan charge:
`2N + R` for fully checked topology and `2N + E + R` otherwise, where `N` counts
nodes, `E` counts all logical child occurrences and `R` counts roots. Both routes
independently recount occurrences, scan atom IDs and validate roots; the saved
work is only the repeated child traversal. The source charges this amount before
publication with its existing work and cancellation checks. All dimension,
arena, atom-universe and root bounds remain independent. Raw re-entry discards
the frontier and receives full validation. The additional consuming-owner
correspondence depends on append, rollback and detach invariants; it is not
established merely by the raw-constructor extraction proof.

Aggregate work, node, operand and state ceilings apply to the whole shared
family, and its work is also bounded by
remaining formula work. The source charges guard preparation, weight inspection,
remapping and accepted compiler work, including a refused compiler prefix.
Collecting bounds before compilation changes the operation order and numerical
work cutoffs; a particularly tight former per-guard quota need not admit the
family. A refusal remains a typed failure, never an inconsistency conclusion.
Guard metadata and successfully returned root capacity remain charged together
through remapping. `AggregateFamilyBuild::root_storage_bytes()` reports the root
vector header and its actual capacity, excluding the DAG and compiler scratch.
Failed compiler transactions expose work receipts but no returned-root allocation
receipt; their internal transient allocations remain bounded by the aggregate
API's guard, operand and state ceilings rather than source support-peak
measurements.

## Canonical values and independent meanings

Source grounding computes with one canonical term and atom vocabulary. Bindings
retain term identifiers, relation columns retain those same identifiers, and
generated arithmetic values and compound terms enter that vocabulary through a
checked writer. Joins compare identities within the vocabulary; ordered
comparisons still use ASP term order. Identifier order has no logical meaning.

Comparing distinct canonical compound terms can reuse a shared immutable
constructor name. The descriptor comparison admits its exact slice identity;
equal storage needs no repeated byte scan. Kind, sign, arity and child terms
still determine the result. Different storage uses the ordinary content
comparison, and ingress values keep their existing checked comparison path.

Preparation admits static constants, signed predicates and constructor names
before the first support round. Compiled expressions and patterns keep component
coordinates and variable slots; they do not retain a second copy of those values.
`TemplateComponents` stores this metadata over the vocabulary used by generated
terms. A component coordinate identifies an occurrence in one preparation. It is
neither a portable term identifier nor evidence of semantic equality with another
occurrence.

Joining and emission borrow descriptions from the committed source prefix while
the writer admits generated identities. The prefix remains immutable during that
operation. Work and storage checks cover both retained component metadata and
temporary argument frames. Preparing and grounding separately carries the same
resource history across the boundary.

An early head check reads only the variables and constants used by that head.
If a required variable is not yet bound, the join continues. Otherwise a borrowed
pattern lookup checks canonical identity and discovery, followed by the separate
support test. It does not validate or copy unrelated binding slots. The later
insertion still checks each argument's logical limits before publication.

Several views can name the same atom without making the same claim about it:

| View | Meaning of membership |
| --- | --- |
| Completed support | The atom belongs to the computed upper bound on possible atoms. |
| Emitted theory | A local formula coordinate denotes the atom. |
| Objective condition | A local condition coordinate queries the atom in a candidate. |
| Projection | The atom participates in the program's projection policy. |
| Interpretation | The atom is true in this interpretation. |

These views retain their own occurrence maps over shared payload. Creating an
identity establishes none of these memberships. In particular, admitting a term
after support completion cannot add a support row, and a support-only atom cannot
shift the local coordinates of an already emitted formula.

Objective templates likewise retain variable slots, canonical constants and
pattern metadata over the source vocabulary. Their priorities and contribution
conditions remain separate semantic data. A constant does not become an active
contribution merely because its identifier exists.

The source writer is sealed before these views are published. A published view
keeps the shared prefix alive, including source terms it does not select. This
avoids payload copying but is a retention tradeoff: releasing eager lookup
indexes does not necessarily release all unselected source payload. Named storage
limits count shared payload once and include the live view metadata and
replacement overlap; they are not bounds on process RSS.

Hybrid checking borrows an immutable lookup over the admitted vocabulary. Each
checker owns its mutable bindings and workspace accounting. A missing identity
is an admission/refinement failure, never evidence that a literal is false.
This makes the remaining completeness obligation explicit: admission must have
visited every computed identity that the retained source checks can require.

## Eager and lazy execution

The finite formula path materializes a bounded theory. Automatic admission can
first separate [terminal positive definitions](#terminal-definition-analysis),
ground the base and reconstruct those definitions from each verified base answer.
Explicit eager admission materializes the complete theory. An explicit
**hybrid formula** profile instead retains every producer and streams the
eligible integrity constraints that do not fit in the formula, as described
below. It uses indexed host joins and the selected CPU or GPU
executor for core membership. Objectives
are scored only after the original constraint check completes. Constraints
containing aggregates, projected atoms or conditional
scopes remain eager; ordinary atom/scalar constraints use the shared binding
and evaluation operations. Certified complete pairwise exclusions become native
constraints in the core, with the two-atom components of the same template as
their pair constraints. Existing eager entry points remain unchanged.

A remaining template is streamed only when its instances do not fit in the
formula. Once the producer core and its completion are built, each remaining
template, in program order, is grounded into the core as eager grounding
grounds a constraint, provided an upper bound on what its instances add fits
two things: what remains of the share `FormulaLimits::max_retained_constraint_nodes`
grants, and what remains of the theory's node, operand, root and origin
ceilings. The bound counts, per instance, each atom literal's atom node, its
default negations and its conjunction node, plus the implication to falsum and
its root. Interning and simplification only lower the real growth, so a
template that passes the check never meets a ceiling while it is grounded. A
template that does not fit stays streamed; a later, smaller one may still fit.
Retention follows the core's completion, so it takes only room the rest of the
program left; it adds no atom, because capture already retained every atom an
instance reads and completion has guarded them.

The share comes from the resource model, with no constant of its own. The
ordinary policy grants the theory's whole node share, which the model sets at a
quarter of the memory allowance, as it does for eager grounding. Lazy grounding
therefore streams only constraints that eager grounding could not hold either,
and a smaller `--memory` allowance streams more of them. `FormulaLimits::default()`
grants no share, so a library caller of the explicit hybrid schedule with default
limits streams every eligible constraint, as before. Statistics report how many
templates and instances were streamed and how many were grounded in the core.

Hybrid admission still completes possible support and original source-family
arithmetic validation. It visits the eligible constraint instances to retain
their atom identities, without retaining their complete formula DAGs. A complete
native replacement retains the same atom identities and source evidence. Coherence
and support guards remain in the core, including guards that force unsupported
atoms false. Candidate truth cannot suppress a required admission error.

The execution composition is:

```text
admit complete support, arithmetic and atom identities
materialize producers, ineligible constraints and certified replacements as the core
walk the core's candidate regions:
    narrow the region under the core and existing candidate restrictions
    exclude templates whose signed predicates cannot supply a sure body
    select held positive rows from completed possible support
    join the selected rows through the existing binding operation
    filter substitutions by their checked scalar conditions
    read each body against the region's lower and upper bounds
    any certainly true body -> refute this original candidate region
    otherwise               -> continue splitting or core membership checking
for each surviving answer of the core:
    check the streamed constraint instances against that answer
    violation  -> reject this proposal
    complete   -> accept an answer of the original program
    stopped    -> retain an incomplete outcome
    score the accepted answer when objectives are present
    use only accepted incumbents to restrict remaining candidates
return the requested answer selection, preserving all optimal ties when requested
```

Exhausting the core with completed checks enumerates the original answer family.
For optimal selection, exhaustive search under sound incumbent bounds instead
establishes the optimum and its requested ties. A core answer alone establishes
neither conclusion. The
[constraint-filtering law](https://github.com/GregoryGelfond/zetesis/blob/main/proofs/guide/streamed-constraints.md)
justifies this composition around the reduct. Its premises still require correct
source instances, original truth and complete coverage; it does not verify the
Rust cursor or backend implementation.

The early test has a narrower conclusion than satisfaction. In a region
`L ⊆ S ⊆ U`, a positive or double-negated atom is certainly true when it is
in `L`; a default-negated atom is certainly true when its atom is outside `U`.
A conjunction of such literals, after its scalar guards pass, violates its
integrity constraint for every interpretation in the region. One witness
therefore suffices to reject that region. Finding no witness returns
`NotRefuted`; final original-constraint checking remains required. The
[region-refutation laws](https://github.com/GregoryGelfond/zetesis/blob/main/proofs/Zetesis/StreamedRegions.lean)
make the applicability and coverage argument explicit.

Streaming also permits consequences before a body becomes certainly true. If
exactly one body occurrence is open and every other literal is true, the open
literal must be false. Thus `:- p, not q.` holds q when p is held; `:- p, q.`
cuts q in the same situation. Positive and double-negated pivots are cut;
default-negated pivots are held. Several open occurrences remaining after source
normalization are conservatively left undecided, even when they name the same atom.

Candidate closure alternates formula propagation with source deductions:

```text
begin one source allowance for the candidate region
repeat:
    close the original formulas and candidate restrictions over the region
    stream joins of original constraints whose scalar guards pass
    if a body is certainly true: refute the region
    if one body occurrence is open: make that literal false in the region
    otherwise: select the next split, or submit the complete candidate
```

Each consequence decides a previously open atom, so the region's atom count
bounds the number of consequences. All source passes share one allowance;
continuing after a consequence does not renew it. An interruption leaves the
region unresolved. These consequences restrict candidates; they provide no
support for atoms and do not replace final original satisfaction or reduct
membership.

Within the admitted constructor-and-comparison fragment, one rule scan may
produce a bounded batch of deductions. Each remains valid after the region
narrows, so the solver consumes them one at a time with formula propagation
between them. Exact held/cut masks authenticate this reuse; a sibling region
starts fresh. A completed scan with no deduction is reused while every
possible atom read has unchanged bounds. For a bounded set of changed atoms,
fixed constants or constructor shapes can establish that none of a constraint's
occurrences can read an atom. Variables remain unconstrained for this test.
These charged checks use the existing packed masks and predicate dependencies,
without a table of ground constraints. After a completed scan found no deduction,
newly held atoms can also restrict the next scan to their positive occurrences.
Changes that make body occurrences false cannot enable a new consequence:
a false occurrence is neither sure nor an open unit pivot. Cutting an atom
disables its positive and double-negated occurrences; holding it disables its
default-negated occurrences. Every potentially affected occurrence must be
checked, including aliases with another sign. Newly held positive occurrences
can supply anchors; enabling default-negated occurrences require a full scan.
Changes accumulate until that rule is scanned. The current implementation keeps
up to four distinct atoms per predicate and per pending rule; overflow restores
a full scan, without limiting the program or its answer sets. Relevant generated
bindings also retain a full scan. The first matching pair of changed atom and
original positive occurrence owns each binding. Earlier changed atoms are
excluded from all positive inputs; the current changed atom is excluded from
earlier occurrences. The indexed join fixes the anchor. These row filters
partition the complete occurrence union before binding and scalar evaluation,
independently of physical join order. Repeated occurrences and aliases keep
their ordinary matching and body tests, without revisiting the same binding
under a later anchor. Unmapped rows remain conservatively eligible.

A completed productive scan can also be reused after its batch is applied.
The checker retains the batch's rule identity and checks every emitted decision,
including the delivered prefix, against the current region. Delivery alone is
insufficient. Any intervening change that could enable a body occurrence
discards this evidence; ignored units are rediscovered by a full scan.
These checks use the existing batch and changed-atom information, without
retaining ground constraint instances. Checked arithmetic can use the same
finite totality certificate as ordinary row selection, including products and
division or remainder with variable operands. Every streamed rule must
have defined scalar expressions; one unproved rule keeps the entire partition
on the sequential path, preserving its first-result diagnostic order. The
[batch and dependency laws](https://github.com/GregoryGelfond/zetesis/blob/main/proofs/guide/streamed-consequences.md)
state the semantic premises separately from runtime error and storage handling.

This is an original candidate restriction. It never enters a proper-subset
search under a frozen reduct, and never replaces that membership check. The
removed clause search retained final constraint checking without this region
operation.

The [shared source owner](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-themelios/src/formula_hybrid.rs)
retains prepared constraints, the closed canonical base and the support
relations (with their postings) that those constraints read; discovery and
order indexes and other relations are released when admission closes support. Each checker has its
own mutable state and borrows a checked dense atom lookup on its first candidate
operation. A prepared correspondence maps support rows to original dense atom
IDs without copying their tuples. Refutation selects held positive rows before
binding or scalar evaluation. In the admitted total fragment, consequences use
one traversal that permits at most one mapped open positive occurrence. Other
mapped positive rows must be held. Partial arithmetic and generated bindings
retain separate held-only and designated-open-occurrence traversals. A missing
correspondence conservatively retains the row without lending truth evidence.
A necessary template test also checks whether each signed predicate
has any held atom, or any cut atom for a default-negated literal. The latter
uses the whole original catalog, including unsupported negative occurrences.
These selections can retain extra work; the complete body test still establishes
each refutation. They do not filter the separate arithmetic-admission traversal.
The final candidate check separately selects mapped positive rows present in
that candidate's own model. It retains unmapped rows and checks every completed
body against the same model; earlier region decisions supply no authority.

Within one such scan, repeated indexed lookups can reuse a completed row
selection. The [join](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-themelios/src/formula_support/probe_selection.rs)
keeps one packed word for a posting of two to `u64::BITS` rows. Reuse requires
that exact borrowed posting, the original positive occurrence, an immutable
filter and the same permission for an open row. Every position must have been
successfully checked before the selection becomes reusable. Other postings and
incomplete scans follow ordinary traversal.

Only previously rejected rows are omitted. Retained rows still undergo matching,
scalar evaluation and current positive-evidence construction; unmapped rows stay
eligible. Receipt storage belongs to the join's existing allowance, and a capacity
proposal that does not fit leaves ordinary traversal available. The
[`TableBindings.completed_selection_reused` and `selection_consumer_preserved` laws](https://github.com/GregoryGelfond/zetesis/blob/main/proofs/Zetesis/TableBindings.lean)
preserve ordered rows and any downstream consumer under complete selection and
an unchanged predicate. These laws state the correspondence obligation; they do
not certify the Rust cursor or resource handling.

A selected join can lend evidence that every positive occurrence in its current
body already matched a mapped, held row, or that exactly one matched occurrence
is open. In the latter case it also lends that occurrence's dense atom identity.
The cursor keeps constant-sized prefix evidence; backtracking truncates it with
the binding. Once scalar checks pass, the body check can omit those repeated
positive atom lookups.
The evidence belongs to the exact body, binding and immutable region, and ends
before cursor advance. Unmapped rows, generated bindings and head suffixes keep
ordinary lookup. Negative and double-negative literals still inspect their
truth; complete model checks never use this region evidence.

Invalidating a pending batch does not scan the atom catalog. The undelivered
entries identify exactly which deduplication slots need clearing. Cleanup is
charged and must finish before any new consequence can be delivered; interruption
retains cleanup progress without retaining authority to use the old deductions.

The core also shares an immutable mapping from rules to signed predicates and
from original atom IDs to those predicates. The first successful builder
publishes it; each checker admits its retained capacity against its own storage
ceiling. Candidate masks, dirty flags, pending deductions and workspace remain
local. Predicate references used while building the mapping are temporary.

Serial traversal, native persistent workers and joined producers retain
their checkers. Each traversal or producer prepares at most once, borrows the same
immutable core mappings and reuses its worklists across batches; source truth remains specific to each
checked region. Separate singleton validation still prepares a checker per
operation. The indexed query wrapper borrows existing indexes and allocates
nothing. Ordinary rows remain borrowed,
and typed candidate lookup copies no atom. The eager builder keeps its bulk
materialization path. No channel or task is created for each instance.

A hybrid checker also retains a rule's join order and comparison schedule after
that rule first needs a scan. The plan belongs to the exact rule and completed
support owner; it carries no candidate truth. Each scan starts fresh binding,
probe and evaluation state. Preparation is charged once and retained plan storage
counts against the support-byte allowance. A failed preparation publishes no plan.
Ordinary eager joins still prepare against their current support snapshot, whose
row counts can change as the fixed point grows.

Each source model check, region-refutation check or candidate closure gets its
own work, substitution and scalar-capture ceilings. All consequence passes of
one closure share those ceilings; publishing a pass's receipt does not renew
them. Checker preparation belongs to its first check's allowance.

Checkers share a cumulative receipt, not a cumulative admission ceiling.
Each charge is checked against its ceiling before its operations run. Cancellation
is observed at entry, at each charged range containing a multiple of 256, before
a refused work charge, and at exit. The account counts locally: before them or, for an integer comparison
form's attempt, after them as the work the attempt performed, within what the
check admitted. Local counts are published when preparation or a check returns,
fails or unwinds, and when a checker drops.
In-flight charges may remain local; live receipt fields are independent,
monotone lower bounds. Joined receipts are exact until their fields saturate.
Zero work charges admit and observe nothing; explicit observations precede
multi-element work without an internal control hook. Nested completed work is
absorbed into the same receipt before a due observation. At the controlled exit,
a stop observed there outranks a resource refusal at that refusal's own site and
inside its original-program envelope; shape, identity and arithmetic failures
retain their meaning. Terminal partition includes deferred-storage observation,
and terminal admission includes its final generated-value and storage ceilings.
Theory validation remains outside this account. A stop arriving after the exit
poll is left to a later caller observation. The final outcome joins workers
before publishing settled receipts. Region attempts and refutations remain
distinct from core answers checked, original answers accepted and
frozen-reduct work.

Streaming can avoid a constraint-node or root ceiling, but the finite atom
and support envelope must still fit. Retained source plans and support also
occupy memory. Early refutation avoids some complete candidates, but repeated
region joins and checker preparation can increase execution work. Reduced
formula storage therefore does not imply a time
or RSS improvement, and streaming usually costs time. Each region's narrowing
re-joins the streamed bodies over the complete possible support. A rule is
rescanned from its first row whenever the walk moves to a region that does not
extend the last one, or a predicate it reads changes in more than a few atoms.
The work thus grows with the possible support and the number of streamed rules,
not with the region's change, while eager grounding's propagation touches only
the instances a change reaches. When the search is long and the instances are
few, streaming can cost many times eager grounding's work. This is why lazy
grounding streams only the constraints that do not fit, and why automatic
grounding never streams: its terminal deferral, which lazy grounding shares, is
where lazy grounding's gains on deferrable programs come from. Full
demand-driven producer/atom discovery and device
constraint streaming are not implemented by this profile. See the
[checked hybrid session example](../rust/sessions.md#hybrid-formula-sessions).

## Source instances as a composition

The useful lower-level operations have logical contracts:

| Operation | Input and result | Obligation |
| --- | --- | --- |
| Bind | Join finite positive witnesses into substitutions | Preserve repeated-variable agreement and local scope |
| Filter | Evaluate scalar conditions on bound values | Never invent missing bindings or use undefined arithmetic as a value |
| Gate | Test frozen positive/negative candidate conditions | Use the candidate, not the growing consequence set |
| Project | Construct a head or constraint instance | Preserve the complete atom and its source instance |

The formula path evaluates terms as finite expression plans. In strict mode,
each operation reads the completed prefix of earlier results. The final operation uses the same
checked evaluator and returns its value directly; only intermediate results
occupy scratch storage. Storage reuse retains each executed operation's work
admission and strict first-error order. Source mode separately tracks missing
results in a transient mask bounded by the admitted expression's node count.
The mask is reserved fallibly and cleared after each evaluation; it does not consume the
cumulative scalar-payload allowance. Continued independent checks retain their
per-node work charges. The [evaluator](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-themelios/src/formula_support/evaluation.rs)
clears its value prefix on success, failure and unwind, retaining at most 32 empty
integer cells and 32 empty term-ID cells between evaluations. A single constant
or variable returns its authenticated existing canonical key, including numeric
leaves, without reconstructing that term. It needs no intermediate cells or
missing mask; an unavailable partial variable still reports typed undefined
arithmetic. Workspace admission and node work remain charged. Constructing
composite results can allocate. This storage schedule has a separate
[preservation law](../lean/correspondence.md).

A comparison whose operands are integer arithmetic of at most sixteen nodes each
is decided with an integer comparison form instead of this evaluator. The form
belongs to the comparison literal: the compiler builds each comparison literal
with its
[form](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-themelios/src/formula_ir/integer.rs)
once, with the prepared program, through the one constructor of its
[type](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-themelios/src/formula_ir/comparison.rs),
which reads every constant itself. Both operands' nodes become its steps, eight
bytes each: a variable keeps its slot, a numeric constant becomes its value and
an operation keeps its argument positions. Compiling charges one expansion
`TermWork` unit per step, the form's bytes as `ScalarBytes`, and five formula
work units for each constant read. A literal without a form is counted under
one reason, with the statistics record's spelling: `long_operand` (more than
sixteen nodes), `wide_slot` (a variable slot beyond 32 bits), `constructor`
(a function or tuple construction), `nonnumeric_constant`, or
`argument_position` (an argument naming itself or a later node). The compiler
checks the left operand's shape before the right's and both shapes before the
constants; within a shape it checks node count before nodes in order. Copies
of a literal keep its form. Joins borrow the literal's form, so each site takes
the same route on the same literal and values in capture and in a frozen check.

The append computation can admit operand values; a frozen computation can only
read already admitted ones. The evaluation sites use the
[form](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-themelios/src/formula_support/integer_comparisons.rs)
as follows:

| Site | Computations | Route |
| --- | --- | --- |
| `Join::filter_prefix`, decided prefix comparisons | Append and frozen | Form first, evaluator if it declines or is absent |
| `Join::filters`, complete-row filters | Append and frozen | Form first, evaluator if it declines or is absent |
| `pending_check`, checks after a generator fails | Append and frozen | Form first, evaluator if it declines or is absent |
| Factored component joins | Append only | The same join sites, with copied forms |
| Domain narrowing | Append only | Evaluator; never tries a form |
| Totality preparation | Append and frozen, over completed columns | Evaluator; never tries a form |
| Covered-projection domains | Append and frozen | Equality of stored results; evaluates no expression and never tries a form |

On a row the form checks its constant, one unit per step and per variable step
of both operands,
against the work ceiling, applying the charged-range cadence and observing before
a work refusal, and counts nothing yet. It
then reads the operands' variables, evaluates with the same checked operations
in machine integers, and compares the two integers, which is the ASP order on
numbers; it constructs no term and reads no projection. Afterwards it counts what
it performed: the units of the steps it reached, the failing one included, one
expression evaluation per operand it entered and one expression node per step it
reached. A row with a variable that is unbound, unavailable or not a number, or
with a failing operation, stops at that step and declines, and this evaluator
then decides it with its own charges, diagnostics and failure order. A
comparison decided this way uses less work than the evaluator unless a
projection would have answered it, and a row that declines counts both its
attempt and the evaluator, so a work ceiling can be reached earlier or later
than before; support bytes fall where a number would have been newly
constructed. The grounding counters `integer_comparisons` and
`integer_comparison_declines` count decided and declined rows. The prepared and
admitted formulas' `comparison_forms()` counts the program's comparison literals
with a form, and without one by reason, once per literal; the statistics records
print it. A hybrid check's joins decide comparisons the same way but are not
observed by the grounding counters.

Support rounds and eager emission of a flat normal rule can use checked numeric
probes. At the occurrence that decides a comparison, one operand must use only
that occurrence's columns and the other must already be bound. Equality accepts
a checked expression of columns; ordering accepts one column. An ordinary
bound-column posting takes precedence, followed by expression equality, then
ordering. The snapshot's query owner checks the key on every source row with the
scalar operations above. Only an entirely numeric, defined result publishes an
index; a nonnumeric value or arithmetic failure records an unavailable index for
that descriptor and snapshot. The general traversal retains its mixed-term
ordering and arithmetic diagnostics. A relational guard such as `X > 5` supplies
no integer premise.

One index keeps `(integer key, source row)` entries in that order. Equality lends
a matching posting in source order. Ordering finds the numeric bounds, clips
those entries to the occurrence's source interval, and sorts the surviving
source IDs before visiting them. Both queries keep the ordinary matcher and the
original comparison. Each support-round occurrence keeps its first-new delta
interval: earlier occurrences read old rows, the pivot new rows, and later
occurrences all rows. Queries share one snapshot certificate across variants;
no tuple payload or canonical term is copied.

For `n` rows and `m` expression nodes the first build uses
`O(n*m + n*log(n))` work and `O(n+m)` storage. Equality uses `O(log(n))` lookup
work and constant query storage. An ordering query with `k` numeric candidates
and `s` rows inside its source interval uses `O(log(n) + k + s*log(s))` work and
`O(s)` transient leased storage when the key range would at least halve the
interval (`2*k <= s`). Otherwise it reads the interval's own keys in source
order, `O(log(n) + s)` work with no sort: a round's new rows are usually far
fewer than the keys in range.

Support completion keeps these certificates from one round to the next instead
of rebuilding them over each round's snapshot. Support rows are only appended
and keep their positions, so a certificate over a relation's first rows remains
a certificate over those rows, and a decline stays a decline. The next round
finds a kept certificate by its relation's name, arity and sign, and extends it
with the `Δ` rows appended since: `O(Δ*m + Δ*log(Δ))` work to evaluate and sort
them, plus a merge from the end that moves only kept entries whose key exceeds
the smallest new key. None move when the new keys are at or above the kept
maximum, as for a counter. An undefined new key declines the whole certificate,
exactly as a build over the complete snapshot would. `numeric_index_extensions`
counts these extensions. The kept bytes stay leased in the support workspace,
and so under `max_support_bytes`, for the whole fixpoint; completion releases
them before its final publication. Support completion likewise keeps the
integer hull of each source column that a totality proof or scalar selection
reads, and extends it with the appended rows' values, `O(Δ)` a round instead of
the column's `O(d)` distinct values. Other snapshots read hulls afresh. Descriptor matching scans retained indexes and compares column mappings;
the bound operand is evaluated on each queried prefix. Builds and queries use
the existing work, support-byte and support-index-entry limits. Resource and
cancellation failures propagate; they never publish a partial certificate or
become an arithmetic decline. Workspace and relation ownership are checked
before a cached result is used.

Arithmetic admission is not a blanket totality premise: constraints with only
literal nonzero divisors may defer fatal checks to emission. A skipped row has a
defined false plan-decided comparison, so an independent arithmetic failure on
that same substitution is excluded by the ordinary complete-row policy. Matching
rows still reach every residual check and retain its failures. Tuple comparisons
and default-negated atoms supply no additional exclusion premise.

The source-rule gate covers flat normal bodies with atom, comparison and tuple
comparison literals and no generated head arguments. Generated bindings and
structural or nested scopes retain their existing traversal unless an explicit
consumer establishes the restricted local certificate below. Family evidence
never enables numeric probes: it retains every false row. Outside those local
consumers, direct-source exact activity, retained emission, hybrid capture and
model checks keep their previous traversal, though their support completion can
use the support-round route above.

Assignment aggregate collection, final aggregate eligibility and ordered family
replay share a separate local selector with factored rule components. A component
installs its fixed prefix before selection; its prepared or fresh join order is
unchanged. The exact local condition must contain only positive flat atoms and
scalar comparisons whose operands are bare variables. Every comparison input
must already be bound in that prefix or occur in a positive pattern in the same
plan. Negative atoms, structural patterns, arithmetic expressions, assignments,
generators and nested conditions decline this local certificate. A join marked
as original source evidence cannot select it.

This grammar check does not establish numeric type or a complete assignment.
The existing query owner still checks the entire indexed source column and the
current bound. A mixed column or unavailable bound retains ordinary traversal.
Selected rows keep source order, repeated occurrences, aliases, the occurrence's
delta interval and all residual comparisons. Aggregate tuple evaluation and fresh
eligibility use the same passing rows; retained carriers do not replace those
checks. These shared grounding operations apply before either CPU or GPU solving.

Local admission allocates no new owner, but its inspected literals, input slots
and pattern columns spend grounding work. Index construction, lookup, temporary
selected rows and retained capacity use the existing work and storage limits.
The selector is published only after its whole grammar check succeeds. A work,
allocation, owner or cancellation failure remains a typed failure, with performed
work retained; it is not a reason to retry the ordinary join. Different work and
query costs can move refusal and cancellation boundaries. The
[local correspondence obligations](../lean/correspondence.md#numeric-selection-in-local-joins)
distinguish exact successful streams from these concrete execution obligations.
The [numeric-domain design](https://github.com/GregoryGelfond/zetesis/blob/main/docs/design/numeric-argument-domains.md) states the
failure inventory and deferred coverage.
`numeric_index_builds` counts published certificates, `numeric_index_declines`
counts cached data declines, `numeric_index_extensions` counts kept certificates
extended by a later support round, and `expression_key_probes` and `range_probes` count
completed queries including empty results. `expression_key_rows` and
`range_probe_rows` count rows actually visited after the delta cut and before the
matcher. These receipts describe execution; they do not establish a performance
gain or a proved Rust refinement.

A positive body is joined in an order chosen once per join, before a row is
read, from what the body says: each relation's size, the variables each
occurrence binds and the variables each comparison waits on. Extending the
bound prefix one occurrence at a time, the
[criterion](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-themelios/src/formula_support/order.rs)
takes first an occurrence whose variables are all bound, which is a test and
never widens the join; then an empty source, followed by the generator that
decides the most waiting comparisons. A false comparison can then prune before
deeper joins multiply the rows. Among equally decisive generators, a constant
or already-bound whole argument takes precedence over an independent domain:
that argument can use an equality posting. The remaining criteria prefer the
smaller relation, then progress toward other waiting comparisons, then binding
an unbound divisor of a flat remainder equality before its dividend. This last
preference only arranges the join: it evaluates no constant and supplies no
permission to skip rows. The remaining tie goes to the earlier occurrence of
the canonical body, which orders literals
by predicate and then by variable name rather than by their position in the
source text. A known argument is a preference, not a bound on the number of
matching rows: a skewed posting may contain the whole relation, and a comparison
may accept every row. This ordering criterion does not treat bound children
of a structured argument as a known whole argument. Exact structural probes
resolve those children later, at the selected occurrence.
Every order yields the same complete bindings, and the
semi-naive partition reads source occurrence, not this order. In the pruning
path, a comparison is checked at the depth whose occurrence binds its last
variable. A defined false comparison can prune the prefix. Complete arithmetic
evidence traversals retain false rows to establish joint definedness instead of
using that pruning. An evaluation failure met at a depth is retained until that
depth is undone and is classified only for
a complete substitution no independent comparison excludes, as the
[language reference](../reference/language.md) states. Binders, interval
checks, tuple comparisons and guards are validated on the substitutions the
comparisons leave. The order decides how early an exclusion is decided,
never whether it is.

An eligible `X \ D = 0` comparison can select existing rows by generating
positive multiples of an already-bound divisor. The target column must have a
complete positive numeric range within the immutable support snapshot, every
body expression must be proved defined, and all atom-key variables must be
supplied by the positive join. Other comparisons remain residual filters. The
operation looks up canonical values without inserting new terms, then sorts the
matching row IDs to retain ordinary traversal order and complete tuple identity.
When an existing numeric range probe selects that same dividend, the two
necessary domains are intersected before any range union is allocated. This
requires the same checked multiples descriptor; a scheduling preference alone
supplies no numeric evidence. Existing equality postings keep precedence, and
sparse or high-fanout selections still fall back to the ordinary range probe.

The same selector serves post-admission formula emission and eligible support
rounds.
A round proves totality on its current full columns. After one variant succeeds,
the rule can retain that cursor's successful expression map for later variants
of the same immutable snapshot. Each later variant still prepares its own join
order and checks target/divisor readiness; an ineligible plan uses ordinary
scalar evaluation. The map is borrowed read-only, its live storage remains
charged, and a final or only variant retains no new owner. Failed or declined
proofs are not shared. Neither the proof nor selected postings survives support
publication. Each posting is intersected with
the old, new or unrestricted interval of its original body occurrence before
counting retained rows. This preserves the first-new partition even when the join
order changes or a predicate occurs more than once. A round-local proof enables
only this selector, not generic computed-domain tables or completed source-family
evidence. Evidence cursors keep their complete traversal.

The optional numeric analysis supplies a separate, static totality certificate
for flat normal producers with division or remainder. It includes every compiled
producer and certifies every scalar body expression over complete-binding domains
before support completion. Such a rule can use the ordinary prefix filters in
every support round, including delta joins. The retained evidence names the exact
rule occurrence; it neither retains another analysis nor grants computed-key or
source-family authority. All source-family checks keep complete traversal, and
prefix arithmetic remains checked because an early binding need not satisfy a
later relation. Unknown or mixed inputs, possible zero divisors and overflow
decline the optimization. Diagnostic output does not control its activation.

Existing structural, computed-domain and table probes retain priority. Multiple
generation must offer fewer values and retained rows than the ordinary indexed
probe; otherwise the existing probe is used and spent work remains charged.
This bounds the selected population, not total runtime: dictionary lookups and
sorting can still cost more than an ordinary scan. The fixed join order must
already bind the divisor first; this operation does not reorder a rule or make
every divisibility join sieve-like. Unknown, mixed or nonpositive target domains
retain checked scalar evaluation.

A closed body range can supply the same full-domain numeric evidence. After
complete arithmetic admission, eligible flat positive rules step directly over
the ascending multiples of a positive constant or already-bound divisor. The
existing range cursor still checks its original width, constructs canonical
numbers and runs residual filters. This selection is used during eager producer
emission, including a hybrid program's eager base; streamed constraints and
support completion keep their original traversals.

Source-family evidence is finalized over completed support and the original
source occurrence, not one support round or normalized fragment. Evaluated
numeric division or remainder by zero omits its instance, whatever else the
family holds, and its statement keeps a warning; a family of such instances
alone contributes nothing. An empty positive join is silent. Each local element
has a separate family for each fixed outer binding. Original objective-element identities keep their pooled fragments
together without merging distinct elements. Successful owners retain one typed
warning per original statement site within the finite warning ceiling.

The separate family-evidence traversal is omitted for a restricted class of
flat constraints: every normalized fragment of the original source occurrence
contains division or remainder, and every divisor operation directly names a
canonical nonzero numeric constant. Atoms and scalar comparisons or guards may
appear in the body. Ordinary comparison heads lowered to constraints can also
qualify; generated values, local scopes and other lowered heads retain the family
pass. This classifier alone retains complete substitution checks; the separate
finite totality certificate below can justify ordinary row selection. Constant
divisors certify only the absence of zero divisors, not total arithmetic: nonnumeric operands, overflow and invalid exponents remain checked
by ordinary eager instantiation or hybrid capture. A fatal error can therefore
be reported in rule instantiation instead of support completion. Classification
reads spend grounding work; omitted joins and binding copies spend none.
Resource limits remain cumulative, so the numerical work needed for the same
source can decrease without changing the completed arithmetic verdict.

A separate [whole-family certificate](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-themelios/src/formula_ground/arithmetic/certified.rs)
can omit the evidence scan for flat normal rules and constraints. Every
normalized sibling of the original source occurrence must pass: completed
positive columns prove all scalar expressions total, with checked body
assignments extending their variable coverage in dependency order. This covers
every body and head key, including negative atoms. Head suffixes may copy values
or construct terms from covered inputs; arithmetic head expressions, local
scopes and other heads keep the ordinary scan. Ordinary head construction and
its resource limits still apply. The proof uses no comparison truth or candidate
membership as a premise.

This certificate supplies no defined substitution. Empty required columns
decline to the existing traversal, and an empty join remains silent. One
unsupported or unproved sibling retains the complete family's diagnostics,
including warnings and fatal errors. Successful proof scratch is released before
the next sibling; no evidence survives the attempt. Preparation spends the
ordinary grounding work and live-storage allowances, and resource, cancellation
and owner refusals remain failures. Support-delta production and ordinary formula
emission retain their existing contracts.

Complete-row scalar comparisons may reuse successful unary projections within
one join. Descriptors borrow the exact source expressions and are prepared when
a complete row is first reached or a finite totality attempt needs them. The existing canonical `TermTable` indexes
each distinct input; a `Binding` retains its corresponding successful result.
Value reuse alone copies no scalar payload and skips no row or comparison. A
comparison decided by an integer comparison form uses neither projections nor the
evaluator; other leaves, multivariable expressions and partial evaluations use
the ordinary evaluator;
failed computations are not retained, so later rows still supply their original
arithmetic checks and family evidence. Hits authenticate the canonical owner and
accessible term prefix, clear stale zero-divisor state, and spend work under the
same cancellation and live-storage boundaries as misses.

For one expression with D distinct successful inputs, the projection retains
O(D) scoped IDs and positions. Lookup takes O(log D) identity comparisons;
inserting all D values can require O(D²) position shifts in the shared sorted
coordinate index. Descriptor preparation, misses, lookup and insertion remain
cumulative grounding work, while retained metadata uses `SupportBytes`. The
[expression-memo regressions](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-themelios/src/formula_support/expression_memos/tests.rs)
check value reuse, owner boundaries, arithmetic failures and inclusive limits.

After source-family validation, a flat normal-rule body can establish finite
totality from completed positive columns. Constraints and deterministic scalar
assignments qualify too; body constructors, range generators, structural captures
and nested scopes do not. Head-only variables retain their later evaluation.
A smallest covering column supplies all possible values of each variable
in complete bindings. An expression reading one variable is checked on that
whole domain. Sums, differences, negation, products and division or remainder
with variable operands can instead use numeric column intervals when several
variables occur. Every intermediate must be defined and fit the checked integer
range; division and remainder retain truncation toward zero. This
overapproximates correlations and uses no scalar comparison as a premise.
Unknown or mixed numeric domains, divisor intervals containing zero and possible
overflow decline the certificate, including `i32::MIN / -1`; the remainder of
those operands is 0. No Cartesian table of arithmetic results is retained. Within one
body’s totality attempt, repeated variable occurrences share the completed
numeric column’s bounds, and expressions reuse one temporary range buffer. This
leased workspace is created when interval analysis is needed, including for
scalar body assignments, and is released at the end of the attempt; evidence
never crosses rules or source snapshots. Every
intermediate remains checked independently. The checked interval transfers are
shared with keyed-rewrite safety. Resource and owner failures
remain located failures. Only success for every expression permits this
certified selection. A reached prefix may still contain a value absent from its
later covering column; its arithmetic failures retain the ordinary deferred handling.
Evidence cursors always traverse complete rows. The certificate concerns body
expressions, not head evaluation or candidate truth; mixed-type ASP comparisons
retain their ordinary ordering.

Scalar assignment chains propagate checked intervals in dependency order,
including assignments whose results are unused. A certified body may expose
those dependencies to join planning without changing its original instructions.
The selected comparison view shares repeated expression nodes; interval masks
reject a partial binding only when no extension in the full column bounds can
satisfy a comparison. Support production uses this evidence only within its
current immutable snapshot. Eager emission and hybrid checks use the same
selection mechanism after source admission. Each cursor currently prepares its
own derived comparisons and interval scratch.

A separate full-family check can omit a duplicate arithmetic evidence scan when
all body expressions are total and every generated key is covered. Pure
constructor heads qualify; head arithmetic conservatively retains the scan.
Actual head construction still checks allocation, size and depth for each
reached instance. These certificates change neither arithmetic errors nor the
distinction between body and head evaluation.

After complete join and source-family checks, a rejected flat body validates
atom keys without interning atoms or constructing a discarded
formula. Ordinary rules and streamed constraints share that validation, retaining
their typed binding errors, source locations and work charges. Generated bindings
and nested scopes still use complete scoped lowering. A false body does not
trigger head evaluation, and this shortcut does not skip source-family diagnostics.

Hybrid capture and later model/region checks use this same preparation and
selector. Capture runs after original family admission, with the completed
carrier and an append-capable canonical term owner. It admits successful values
from the whole covering columns, including values belonging to rows that cannot
complete the source pattern. On the first reached runtime use, the prepared rule
checks that optional certificate against its frozen owner and full completed
carrier, before any candidate row filter applies. Later cursors borrow the same
successful map read-only. A missing frozen term remains a typed failure, not an
optimization fallback. An arithmetic decline retains ordinary checked traversal;
it supplies no certificate and needs no identical totality retry. Resource and
owner failures stop preparation without publishing a partial map. Candidate
filtering establishes no new source completion or arithmetic certificate.
Preparation and retained map storage are charged once per prepared rule; each
cursor still pays for its queries, bindings and temporary domains. Inputs outside
the map use the ordinary evaluator without changing that retained map. These
lifetimes keep mutable scratch local to each check.

The same preparation seals each projection's covered input prefix. At probe
preparation, an equality between a covered unary expression and a known operand
can select the inputs whose results equal that operand. A missing known input
supplies no restriction. One restricting equality per unbound variable supplies
a necessary finite domain; all comparisons remain with the residual checks.
Multiple variables' domains meet the ordinary constant and bound-variable
restrictions through the existing `Table::select` operation. The selector keeps
original relation positions and whole-tuple aliases, then the ordinary matcher
checks every retained row. This also applies under `JoinStrategy::Indexed`;
ordinary probes continue to use their requested strategy and both paths share
one lazy table workspace. No table is prepared when every covered input remains
allowed or the opposite operand is unavailable. An empty derived domain uses an
empty probe directly.

A table keeps one row mask for each distinct value of each of its columns, so
a column of distinct keys over `R` rows costs `R²` bits to hold and as much
work to fill, where a scan of the relation reads `R` rows. Under the indexed
strategy the table is only a way to narrow a probe the join can make without
it, so the selector prepares one at its first probe only while it is small:
its row masks may take 65536 words of 32 bits. That admits a single column of distinct keys up
to 1440 rows, and a larger relation only while its columns hold few distinct
values; a column no join binds has no postings to count and is taken to hold
a value for each row. Past that bound the derived domain is not used at
first: the ordinary probe offers its rows and the comparison, which remains a
residual check, selects among them. `d(0..199999). q(X) :- d(X), X \ 2 = 0.`
is grounded that way; its table would need about ten gigabytes.

One probe is cheaper as a scan; a probe that a join repeats for every row of
its outer prefix is not. `q(X,Y) :- m(Y), d(X), X / 3 = Y.` selects from `d`
once for each row of `m`. The snapshot therefore counts, for each relation,
the rows its joins read in place of a declined selection: the rows that the
probe which took its place offered, a scan or a posting of another bound
column. A numeric index, as in eager emission, already offers the rows its
equality selects, which the table would offer too, so a probe it serves
counts nothing. The selector prepares the table once the counted rows,
weighed at eight words of masks each, have cost what the masks would. The
joins that share a snapshot add to the one count, so several rules that each
probe a few times repay the table together, and the table then serves them
all. A constraint that is streamed lazily is checked over a snapshot of its
own, and its count is that check's.

Under the indexed strategy a narrowing table is declined when its conservative
preparation estimate does not fit the current limits and storage share. A table,
small or not, is prepared only if twice its preparation, with what the tables
already prepared hold, is within what the support's limits leave. The
preparation is weighed as the table's accounting charges it: the masks grow
by doubling, a growth is charged with the buffer it replaces still live, and
the list that holds the tables grows the same way. Otherwise the table is not
attempted and the join keeps its scan; a count the limits leave no room for
is not kept either. A table stays for its snapshot, so what the grounding
needs afterwards, the atoms its rules append among it, finds less room: by
this rule, at least as much as the tables hold. A grounding that grows by
more than that after its last table is refused, where scanning throughout it
could have grown by twice as much. Under the table strategy the caller asked
for tables, and none of this applies.

Domain derivation scans the existing input/result coordinates, without another
value dictionary or reverse-result cache. The first scan locates a rejected
input before allocating a domain; the collector reuses its already-matched
prefix and checks only the remaining suffix. Input reads and retained values
remain charged in their original order. Two transient leased buffers hold
borrowed input references and their variable ranges. Preparation, domain scans,
mask construction and all refused prefixes spend the same cumulative grounding
work; tables, masks and lists share `SupportBytes`. Numerical work cutoffs can
change, and optional preparation can itself refuse. These operations establish
no runtime speedup or default-budget admission for an arbitrary program. The
[computed-domain regressions](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-themelios/src/formula_support/expression_memos/domains/tests.rs)
check exact selected bindings, typed equality, evidence coverage and refusal
boundaries. The [Lean correspondence](../lean/correspondence.md) states the
separate obligations connecting finite coverage, table selection and reduct
preservation.

Each formula join owns one reusable expression workspace. Prefix checks, binding
generators and final filters borrow it in sequence; pending generators do not
retain another workspace. Strict evaluation stops at its first fault. Source
evaluation uses the same checked scalar operations but continues independent
branches within the reached phase after a numeric zero divisor, so an independent overflow, type error
or invalid exponent remains fatal. It does not evaluate a parent whose operand
is undefined. Body and condition selection still precede head and consequent
evaluation. An omitted body does not enter those later phases or objective
fields; a defined false body does not enter head or consequent evaluation.
The relational comparison exclusion above remains separate from
rejection by a binder, interval, tuple comparison or aggregate guard; those
rejections cannot hide required arithmetic in other fields. Closed constants
and post-solve observations retain their strict checks. The [caller regressions](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-themelios/src/formula_support/evaluation/scratch/tests/callers.rs)
check these actual consumers as well as their values and failure boundaries.

Formula bindings retain source variable identities in optional slots. A pending
producer or an unrelated component variable is absent; numeric zero remains an
ordinary value. Body-prefix views borrow only the original body scope, excluding
head-only generated slots. Every scalar and atom reader checks availability and
returns a located failure for a missing required input. Local joins cannot bind
an absent outer input. Generator backtracking clears exhausted outputs before an
earlier input changes. Owning frame capacities, including optional cells, are
charged separately from copied value payloads.

Single-slot transfers copy authenticated canonical IDs between the existing
frames without creating temporary ownership handles. Source authority, slot
presence and destination checks retain their specified order. Comparisons whose
two operands are immutable variable or constant leaves likewise borrow their
values from one reader. General expressions retain owned keys while later
evaluation may extend the vocabulary. Both routes retain arithmetic diagnostics,
workspace admission and interruption checks.

Support generation and rule instantiation consume ordinary completed bindings
through the same borrowed-row mechanism. Head admission finishes before the join
resumes its suspended undo; it does not need a second assignment vector. A nested
join reads the borrowed outer prefix to initialize its own scoped frame. Arithmetic generators that
retain a continuation still own their frames. Both routes apply the same scalar
filters and source-family checks; their allocation and work costs differ.

The [binding implementation](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-themelios/src/formula_binding.rs)
and [scope laws](https://github.com/GregoryGelfond/zetesis/blob/main/proofs/Zetesis/BindingScopes.lean)
state these distinct responsibilities. The laws prove restriction and checked
read properties for abstract partial assignments; concrete source compilation,
arithmetic error order and Rust execution remain correspondence obligations.

Formula construction has an explicit ownership boundary. Source instantiation
consumes the source IR and owns the completed support catalog and its snapshot
while it emits formulas and activates objectives. Eager grounding releases that
support after its consumers finish; hybrid grounding retains it with nonempty
streamed constraint plans. An empty streamed plan releases both. A consuming
builder then adds coherence and support guards.
It passes nodes and roots into theory validation and retains the ordered atoms
and origins for the compiled owner. Interning indexes, producer tables and
aggregate caches remain construction scratch.
The [finalizer](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-themelios/src/formula_ground.rs)
preserves vector order and cumulative work/resource charges. Releasing completed
scratch reduces overlap between phases; it does not establish a lower earlier
construction peak or process RSS. The [ownership chapter](ownership.md) relates
these lifetimes to prepared views and execution state.

The final formula catalog uses the shared core
[`AtomRegistry`](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-core/src/catalog/registry.rs).
It owns one canonical term/atom authority. Authenticated tuple queries reuse that
store's exact identity index, then an integer-key inverse translates identity to
discovery. A known same-authority atom ID avoids tuple lookup altogether. An
interned row without a discovery entry remains absent from this population.

A separate semantic AVL view, grouped by predicate, provides typed enumeration,
foreign input lookup and insertion placement. It does not make canonical IDs
into semantic ranks. Insertion plans both index updates in reusable scratch and
admits all capacity and publication work before publishing discovery. Complete
canonical rows can survive a refusal without entering either discovery index.
Both views retain only metadata over the same authoritative payload; their
actual capacities and growth overlap are charged.

Prepared head patterns retain candidate locations for their predicate's column
block and discovery subtree. Each insertion checks that those locations still
name the same signed predicate; a changed directory uses ordinary lookup.
Tuple identity is checked afresh, so no absence result survives an insertion.
This reuses predicate preparation across a family without another atom store.
The larger preparation headers remain included in resource accounting.

A committed prefix supplies the count-plan collector's exact dense occurrence
view. The first commit transfers the pending ID map; later commits move only
pending IDs after borrowed views end. Finalization transfers that mapping and
shares the canonical prefix with an immutable `AtomCatalog`. Possible support and emitted atoms retain
distinct populations, and commitment establishes no truth.

Publication extends the current segment directories when their snapshot is
exclusively owned. Existing entries move only when a directory grows its
capacity; successive small publications therefore take amortized linear
directory work. A retained snapshot instead requires a fresh directory, leaving
the older readable prefix unchanged. Canonical payload is shared in both cases.
All work and reservations precede visible publication. Refusal may retain spare
capacity, which remains charged, but exposes no partial prefix. This local reuse
introduces no shared execution queue or synchronization between workers.

The located source
[adapter](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-themelios/src/formula_ground/atoms.rs)
charges lookup, canonical import, index construction and commit against cumulative
formula work; exact refusal cutoffs can change with these operations.
`FormulaLimits::max_atom_storage_bytes` independently bounds the shared source
authority during publication: canonical payload, indexes, current prefix
directories and scratch, including named growth overlap. Its payload includes
identities outside the emitted occurrence map; unrelated support indexes and
query buffers retain their own bound. A refusal preserves existing discovery IDs,
although complete canonical components and capacity can remain.
`FormulaResource::AtomStorageBytes` reports this storage ceiling;
`FormulaFailure::AtomCatalog` preserves canonical faults, while vector reservation
failure retains its `TryReserveError` in `FormulaFailure::AtomAllocation`.
The separate scalar-byte budget bounds cumulative source expansion. Neither
measure is process RSS.

An atom in a **possible support relation** is a witness available to source
enumeration. It is not thereby true in a candidate, and an aggregate's proposed
result is not thereby its evaluated result. The emitted formula must retain the
original activation and equality conditions. Structured positive witnesses can
bind local variables before dependent arithmetic is checked. Positive-witness
matching does not invert arithmetic or introduce a global guessed value universe.

Independent existential body components can share a formula once head values
are fixed, avoiding the product of their witness families. Fixed-input
arithmetic is eligible only after it is checked over every matching completed
head row. Fixed assignments remain equality tests; local arithmetic generators
and connected components retain the complete join. Each component must supply
a selected witness before any component publishes atoms or source provenance.
Emission then retains every witness alternative. This preserves original and
frozen truth; possible support alone does not make any body true.

Each reached component prepares its join order and comparison schedule once
over the completed support snapshot and fixed head-slot shape. Existence checks
and subsequent emission borrow that metadata; each cursor owns its current
bindings and selected rows. Plans retain neither witness results nor body truth.
Preparation is lazy, so an empty earlier component does not prepare later ones.
The original join order is preserved. Plan storage is leased until that rule's
emission ends, while cursor storage is released after each traversal.

The arithmetic check includes matching head rows introduced by other producers.
Undefined arithmetic on such a row declines optional factoring and retains the
complete join. Authoritative source-family diagnostics run before formula
emission, so this decline cannot suppress their warnings or errors. Storage,
work and cancellation failures propagate as typed failures; they do not become
an optimization decline or a successfully emitted partial formula.

A checked `AtomKey` borrows a pattern and its current binding. Support and delta
membership use that full typed identity without making a temporary atom. Formula
head admission validates a borrowed projection of constants and assigned
variables. The same immutable coordinates serve discovery lookup and canonical
row interning before publishing a discovery position. No argument vector,
replacement assignment or owned atom is needed. The projection preserves repeated
arguments and accounts for its fixed preparation metadata. Constant resolution
may still read the canonical segment directory; borrowing avoids copying, not
all lookup work.
Missing required inputs still produce a located failure; an incomplete head
prefix defers the membership check. Membership does not discharge authored-body
validation. Existing support, current delta and formula atoms retain distinct
roles even though they share the identity operation.

### Keyed constraints

Before completion, preparation reads the program's keyed relations, the
choice rules `1 { p(K, V) : c(V) } 1 :- b(K).` that are their relation's only
producer, and asks every constraint that reads such a value only to compare
it as the one atom the key admits, in the two patterns the
[source guide](../rust/source.md#constraints-over-keyed-values) states with
their meaning arguments. The transformation is per rule and changes no
answer set; what it changes is the grounding: a disequality over a product
of a demanded value with every value the key admits becomes a negated lookup
of the demanded atom, and the product is never formed. The asked statements
keep the written constraint's provenance and take the place of its compiled
rules; the rest of the program is compiled once. The analysis is bounded by
the key work ceiling and the term work remaining, charged to the term work,
and a stop, reported on the admitted formula and by the CLI, leaves the
constraints not yet asked as written.

### Facts as fact blocks

A fact is a rule with an empty body: its reduct with respect to any candidate is
itself, so every answer set contains it. The formula route compiles a fact
statement into the [fact arena](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-themelios/src/formula_facts.rs)
instead of into one such rule per fact. A statement with one argument
alternative of one row supplies a run row; consecutive such statements of one
predicate share a run stored by column. Every other argument alternative
becomes a product. Its predicate is admitted once, each column's values are
admitted once in the order the rows first reach them, and the statement's
evidence is stored once. Each product, and each run, is one item of the prepared
program, a fact block. Facts that keep a function, tuple or arithmetic subterm
after normalization stay rules.

Every reader of the prepared program visits its items, a rule or a fact block,
in the order the rules stood; readers that never see facts name the rules alone
and the reason. Support completion interns each block's rows by the atom
operation a fact rule's head reaches, into its first round at the block's item
position, and publishes them in the same canonical order; facts have no producer
slot and no visit. Exact activity stages each row required at the block's plan
position. Final emission asserts each row as the rule form did: the head
atom, the node `⊤ → head`, its root with the statement's evidence, the head's
producer and its origins. No join is built for a fact, and no factoring,
continuation, producer-rule, range-multiple, witness or domain-guard attempt is
made: each declines on a ground rule with an empty body. Source activity for
objectives and projection retains each row as required. Atoms, roots, origins
and output are therefore those of the rule form, and the
[differential tests](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-themelios/src/formula_facts/tests.rs)
compare both forms on the examples tree and generated fact shapes.

The receipts measure the work performed. A fact's origins are charged once with
its statement, not again for a rule's own vector; support visits, joins and
attempts for facts are not charged; and the arena's storage, which replaces the
facts' pattern rows, counts against `max_support_bytes`. Each growth of the
arena is admitted before it is allocated, with its whole replacement (the old
and the new capacity together) counted, and grows geometrically only when that
replacement fits. Compilation lays out one argument alternative at a time in
reused scratch: column descriptors, first-value coordinates and scalar/interval
segments. Its growth is charged to the expansion's scalar bytes. Initial
reservations depend on arity and source segment count, not expanded interval
width; gaps in admitted coordinates can require additional segments. A run's
rows do not accumulate in this scratch. When adaptive materialization defers fact
blocks, both sides of the move are reserved and admitted before anything moves;
the deferred blocks are copies, and the base keeps their storage, leased, until
it is dropped. Grounding observers see one rule-instantiation phase per fact
block, at its first statement.

### Completed possible support

Formula grounding grows possible support by complete rounds. Each round uses an
immutable snapshot, exhausts the admitted positive joins and binding proposals,
and collects new positive head atoms. Aggregate and conditional truth remains in
the emitted formulas; it does not prune possible producers. A proposed aggregate
assignment value retains its original equality, unless the assignment is
[exact](#certain-predicates): it then proposes the one value it has, and that
equality is emitted as true.

An ordinary nonempty head with a checked aggregate binding plan can reuse a
completed support continuation when the next positive binding agrees on every
relational input read by that continuation. The compiler's
[`continuation_inputs`](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-themelios/src/formula_assignment_ir.rs)
summary covers generators, scalar filters, arithmetic, negative literals,
aggregate tuples and conditions, and the head. It excludes generated targets
and reads confined to the positive witness patterns. Thus different anonymous
witnesses can share head production without treating their atoms as true.
Rich heads and unplanned scopes retain their existing traversal.

Reuse is local to one rule and immutable support snapshot. Positive matching,
row restrictions and prefix checks still run before the comparison. Only an
exhausted continuation qualifies: all its selected heads have been visited,
and its defined-witness and first-error evidence remains in the join. The
existing cursor frame owns the comparison inputs; no additional key map or
binding snapshot is retained. A different or missing input restarts the
continuation. Every support round creates fresh joins. Final formula emission
continues to visit every original witness, preserving its activation, aggregate
equalities and provenance.

Final formula construction can also share a continuation, with a different
observation: it retains every positive activation. For an ordinary nonempty head
with the checked plan, flat positive patterns and total prefix comparisons,
[`formula_factor::continuations`](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-themelios/src/formula_factor/continuations/mod.rs)
groups consecutive bindings with equal continuation inputs. It forms a
disjunction of their whole positive-witness conjunctions and conjoins that guard
with each shared continuation's remaining body. Each resulting implication and
producer keeps the original head and source origins. Correlations between atoms
within a witness, aggregate equality, and negative conditions remain formulas;
possible support does not establish their truth.

The first selected row completes body filters and head arithmetic before witness
atoms are published. Empty or entirely rejected continuations introduce none;
rejected rows retain scoped body validation. Lookahead uses the existing matcher,
row restrictions and a lent base frame, while the active proposal keeps its own
comparison certificate. A differing key starts another run, including when an
earlier key reappears. One retained proposal row and the formula guard replace
repeated proposal products; there is no global grouping table. Partial prefix
evaluation and other unchecked shapes keep complete traversal. All ordinary
storage, work and interruption checks remain active, and an unfinished run
cannot produce an admitted theory. The finite factorization law preserves
original and arbitrary frozen-reduct truth; source scope and runtime admission
remain separate implementation obligations.

Preparing the summary scans the source footprint twice. With V outer variables,
S plan steps and F source-footprint entries, its worst-case work is O(V(S + F));
all inspections are charged to source term work. Its retained slot indices are
charged once to `ScalarBytes`. Comparing a new frame costs O(V + K) for K retained
input indices, with canonical scope checks and the simultaneous old/new frame
storage admitted through the existing work and byte limits. The compiler's
source-footprint extraction and this producer-continuation correspondence are
executable obligations, not a Lean-verified Rust implementation. The
[support continuation regressions](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-themelios/src/formula_support/continuations.rs)
compare full support, formula graphs, diagnostics and provenance with reuse
disabled.

For a normalized positive-flat program without objective declarations, a private
[producer plan](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-themelios/src/formula_support/producers.rs)
checks every original IR occurrence against the rule certificate also used by
optional domain guards. Scheduling separately excludes objectives, including
empty declarations; domain guards permit them. The plan checks signed predicate
names and arities, positive dependency edges and the existing themelios SCC order. Canonical source
rules may coalesce duplicates; plan slots still refer to the original IR rules
and preserve their provenance. Facts have no slot ([Facts as fact blocks](#facts-as-fact-blocks), above). The plan borrows that preparation and caches
positive body occurrence IDs. Reverse signed-predicate postings mark original
producer IDs in a packed active set. Bootstrap visits zero-input producers;
later rounds visit only producers affected by the previous round's newly
published predicates. Selected producers retain their original order and the
same first-new binding partitions. All selected scans finish before new atoms
are published. An empty active set still admits the final support round but
needs no new catalog/query snapshot.

Plan construction and traversal consume the cumulative formula work allowance.
Its header, occurrence arrays, borrowed predicate postings, packed active set
and temporary construction arrays count
against `max_support_bytes` beside the live catalog and query views. Preparation
uses checked signature searches, and charges each dependency validation one
logarithmic lookup in the upstream graph plus the edges it walks, so the plan
costs O(B log N) for B body occurrences over N predicates. Wake lookup,
posting visits and packed-set reads/writes are also charged. Temporary graph metadata is released after preparation, and
the plan is released before completed support is returned. These
checks qualify support scheduling, not satisfiability, unique-answer claims or
source-to-Rust semantic refinement. Richer programs keep the existing schedule.
`GroundingWork.support_producer_visits` counts charged producer visits, including
those skipped by registration. Its disjoint subsets `support_rich_traversals`,
`support_unchanged_visits` and `support_deferred_visits` count rich visits
selected for traversal (including the first round) with the one traversal the
component schedule gives each producer that waited, those skipped because no
registered input changed or a component-scheduled producer was already
traversed, and those of a producer still waiting;
`support_snapshot_preparations` counts charged growing
snapshot attempts, including attempts that subsequently fail. These optional
fields do not retroactively turn missing historical observations into zeros.
The [producer scheduling laws](https://github.com/GregoryGelfond/zetesis/blob/main/proofs/guide/producer-scheduling.md)
state complete input registration and published old-head history as explicit
premises. Fewer visits do not by themselves establish a timing improvement.

Structural positive patterns stage borrowed canonical subterms before changing
bindings. Each join owns one reusable capture buffer under its existing support
storage lease; capacity growth consumes scalar-byte reservation, while actual
retained capacity and replacement overlap remain under `max_support_bytes`.
A mismatch or refusal clears the staged captures, and a successful match clears
them after committing bindings to the ordinary undo trail. This changes neither
candidate-row selection nor constructor, constant and repeated-variable checks.

After capture, lazy constraint checkers can prepare
[`PatternRows`](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-themelios/src/formula_support/prepared/pattern_rows.rs)
over completed support. The ordinary structural matcher selects source row
positions using an empty incoming binding, preserving constructors, constants
and repeated-variable relationships. Later bindings add equalities, so they
cannot make an excluded row match. Each probe chooses this selection or a
smaller existing equality posting, then runs the ordinary matcher and body
checks. Original rows and canonical terms keep their existing owners; the
selection carries no candidate truth. A full, nonselective list is discarded.
Preparation visits each source row and charges temporary and retained capacity.
Selections live with the checker's prepared rules; independent checkers prepare
and retain their own selections. The
[correspondence boundary](../lean/correspondence.md) distinguishes the necessary
selection law from executable matching, ownership and resource obligations.

Ordinary positive atom heads with positive flat or structural witnesses and pure
scalar checks or generators use [delta joins](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-themelios/src/formula_support/delta.rs).
Flat ordinary `not` and `not not` atoms may occur between these inputs. They
provide no bindings and do not test truth during possible-support discovery;
their arguments use the existing admitted bindings and scalar evaluation.
Their truth remains in the original emitted formula and its frozen reduct.
Each new tuple combination has one first source occurrence that selects a newly
appended row. Earlier occurrences select old rows; later occurrences select all
current rows. This partitions the combinations even when one predicate occurs
several times or cardinality planning changes execution order:

```text
for pivot in PositiveSourceOccurrences(rule):
    inputs = MapOccurrences(rule, occurrence =>
        oldRows       if occurrence < pivot
        newRows       if occurrence = pivot
        currentRows   if occurrence > pivot)
    proposals = Union(proposals, JoinAndEvaluate(rule, inputs))
```

Each variant supplies these populations to initial join preparation. Ordering
and comparison readiness are built once from its old/new/current row counts;
the cursor does not first prepare an unrestricted order and then replace it.

An ordinary producer without positive inputs runs once, even if it has negative
non-input atoms. Changing such atoms' possible presence cannot enable another
head proposal, because support generation ignores their truth. Aggregate,
conditional, projected and conditioned-head producers are traversed in full
when they are traversed at all. A disjunctive head, or a choice whose elements
have no condition, over a flat body is ordinary for scheduling: each body
binding makes every positive head atom possible, so its body takes the same
delta variants as a normal rule. Without a whole-program plan, each producer is
registered once per completion: an ordinary producer with its positive
occurrences, and a rich producer with its read set, the distinct signed
predicates of every atom occurrence in its body and its head elements'
conditions, at every depth and of either sign.

Every registered producer is visited in the first round, in rule order, so
that a fact block still enters support at its position among the rules.
After that an ordinary producer is visited only in a round that follows the
publication of a new row of one of its positive occurrences' predicates. Its
delta variants join the rows of the last publication alone, so in any other
round it has no variant and a visit would derive nothing. The registration
keeps the same reverse postings and packed active set the whole-program plan
keeps. A rich producer is visited in every round, where its registration
decides whether it is traversed, and so is an ordinary producer with an
occurrence whose predicate the dependency graph does not name. An ordinary
producer that the component schedule holds back is visited like any other:
such a visit takes no variant and is counted as deferred, and the schedule
traverses the producer outside the round's visits, whether or not the round
visited it. A program that grows for many rounds therefore pays in each
round for the rules that round can affect, and no longer for every rule it
has. The reverse postings and active set add admitted setup storage and work;
subsequent rounds charge their actual wake work. At tight work or storage
ceilings this can change where preparation refuses. A refusal remains a typed
stop and publishes no completed support; the registration does not fall back to
an all-producers schedule when its preparation is refused.

A rich producer whose reads all lie in dependency components before its heads'
components is scheduled by component. Components come from the dependency
graph's dependency-before-dependent order; a component depends on the
components its producers read, and its fixed point is decidable when each of
those precedes it, or is itself, and each earlier one is decidable. After a
round's other producers ran, a component has reached its fixed point when it
gained no atom this round, its earlier dependencies have, and every
component-scheduled producer of its predicates was traversed. Such a producer
is traversed once, in the round in which every component it reads reaches its
fixed point, over that round's snapshot, whose rows of those components are
final; one traversal then proposes every head the per-change traversals would.
Its visits before that are counted in `support_deferred_visits`. The test runs
in component order and repeats until no producer is ready; when a round
proposes nothing, the earliest waiting producer always reads only components
that reached their fixed point, so completion never ends with one untraversed.
It costs one visit per pending atom, a signature search per run of one
predicate, and one visit per component, dependency and waited read each round,
until every producer that waits was traversed.

A rich producer that is not scheduled this way, because it reads its own
component, a later one or one whose fixed point is not decidable, cannot wait
for everything it reads, but it is held back for the part an assignment needs
complete. When one of its assignment aggregates has an element with a tuple key
and a condition of positive atoms and comparisons, each atom in a decidable
component before the producer's heads, the producer is not traversed until the
components those elements read reach their fixed point. It is then traversed
in full, in that round, as a component-scheduled producer is, and from the
next round on it is traversed as any other rich producer. Its head components
wait for that first traversal, so a producer scheduled on them cannot run
before it. Each traversal therefore reads those elements over final rows: the
tuples they make required are the same in every one. With the required tuples
fixed, the values the assignment proposes only grow as the support the rule
reads grows, whether through its own component or through another relation
that is still gaining rows, and final grounding's family has a root for each.
Its visits before the first traversal are counted in `support_deferred_visits`.

A producer that is not scheduled by component also waits for the atoms it
negates. When a default-negated flat atom at the top level of its body lies in
a decidable component before the producer's heads, the producer is not
traversed until that component is complete. It is then traversed
in full, in that round, and afterwards an ordinary producer takes its delta
variants, whose new rows are the ones published since that traversal's
snapshot, and a rich one is traversed as any other rich producer. Each of its
traversals therefore reads those negated atoms over final rows, which is what
lets a [decided negation](#certain-predicates) omit a row for good: an
ordinary producer never revisits a row it has joined. Its head components wait
for that first traversal, and the components it waits for precede its heads,
so the argument above covers it. Its visits before the first traversal are
counted in `support_deferred_visits`.

An ordinary producer that waits only for atoms it negates does not need them
in the snapshot. It reads a negated atom over the snapshot and the round's
pending atoms, so it can go as soon as the component is *settled*: decidable,
with every other dependency at its fixed point, and with nothing to gain
beyond this round's atoms. That holds when every waiting producer of the
component was traversed and it either gained no atom this round or has no
producer that reads the component itself. It also holds when its waiting
producers are queued by the same readiness test, ahead of the producer that
asks, and none reads the component itself: they are traversed first. What
such a component gains this round feeds none of its own producers, so the
snapshot and the pending atoms are its complete relation. One test thereby
queues a chain of strata, each negating the one before, in dependency order,
and the chain is traversed in one round, not in one round for each stratum.
A stratum that reads itself is complete only in a round in which it gains
nothing, so strata of that kind follow one another: each begins when the one
it negates has stopped growing, and their rounds add up where, with the
negation ignored, they overlapped. A rich producer joins what it waits for,
and still waits for the fixed point.

Waiting for a negated atom pays only where the atom is decided: support
completion reads a negated atom to decide it and for nothing else. An
ordinary producer none of whose negated atoms has a certain predicate would
keep every row whatever those atoms' support, in whatever round it is
traversed. The analysis of certain predicates runs before the first round and
releases such a producer, which is then visited as one that negates nothing:
`{u(X)} :- c(X). d(X) :- c(X), not u(X).` holds no rule back.

Every other rich producer, and a held-back one after that traversal, is
traversed after the first round exactly when one of its read predicates gained
rows at the last publication. Otherwise every relation it reads is the one its
last traversal read, and support membership only grows, so another traversal
would follow the same plan over the same rows and propose only heads already
supported. Facts have no producer slot: a fact's rows are published at the end
of the first round and wake a rich producer that reads them in the second.
`max_support_rounds` counts every round of the completion as before: a
component-scheduled producer runs inside an ordinary round and adds none, though
the heads it proposes, and so their consumers' rounds, can come later than on
the per-change schedule. The
[scheduling law](https://github.com/GregoryGelfond/zetesis/blob/main/proofs/guide/producer-scheduling.md)
covers both registrations: its rule-level form the ordinary producers, which
their positive occurrences wake, and its general form the rich producers'
read sets. An ordinary producer held back for the atoms it negates is first
traversed by the component schedule, as described above, and falls under the
rule-level form only after that traversal.
Structural occurrences use the original whole-row capture and the same nested
constructor, constant, repeated-variable and anonymous-pattern checks. Bound
structural postings intersect the old/new interval by actual relation row position.
This per-rule certificate does not require the whole program to be positive:
objectives or richer rules elsewhere leave eligible normal rules eligible, while
the separate whole-program wake schedule retains its narrower applicability.
Every selected input still passes the same typed tuple matcher and scalar evaluator.
An empty proposal set establishes completion only after every required variant
and conservative producer has finished. Final formula emission visits all
complete authored-body families and preserves their arithmetic evidence: every
omitted zero divisor and every fatal failure. Independent relational exclusions
and empty joins supply no arithmetic failure. Possible support membership alone
cannot conceal a required arithmetic error or the warning of an omission.

The preservation argument concerns possible heads, not answer-set truth.
Removing these flat negative non-inputs leaves the positive occurrence order,
binding generation, scalar validity and head projection unchanged. Old
combinations have already proposed their heads; each new combination belongs to
one delta partition. `NormalSupport.propose_negation_independent` states the
corresponding invariance law for mathematical normalized rules. Connecting
the compiler's typed instances and checked expressions to that law remains a
representation obligation. Scheduling fewer old combinations can change the
charged work and the first bounded refusal; it does not change the cumulative
generated-value population or turn a failed attempt into completed support. The
same holds for rich producers that the registration does not traverse: their
skipped traversals no longer charge work, while each later visit charges its read
set's test, so a work ceiling can be reached earlier or later than before, and
the registration's bytes count against `max_support_bytes` for the completion.

The [support builder](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-themelios/src/formula_support.rs)
returns `CompletedCatalog` only after an entire round adds no atom. Its
`CompletedSupport` view borrows the same authoritative catalog used by final
formula grounding. Intermediate snapshots have no completion capability, and a
round, work, value or storage failure returns an error before objective activation.
A finite snapshot during growth does not establish that value generation will
terminate.

Before publishing a round, the builder orders its new support positions by
typed atom identity. Dense selections filter the canonical catalog's existing
semantic ordering index; sparse selections use in-place comparison sorting.
The dense route is selected only when the complete indexed population is at
most twice the selected population, the selection has at least two entries,
and its prospective temporary-storage envelope fits the current allowance.
Actual allocator capacity is checked during execution and may still cause a
refusal. Thus a chain adding one atom per round does not rescan its history.
A failed chosen operation remains a failure; it does not trigger a retry through
the other strategy.

The selection contains exactly this round's newly supported discoveries. It can
include an older discovery that was not previously supported, so neither an ID
suffix nor the global support bitset is a substitute. The dense route uses a
temporary membership mask and position vector, retaining the caller's selection
until every replacement write is admitted. Both routes preserve the same typed
publication order and use the same canonical payload.

The shared [source-activity module](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-themelios/src/formula_source_activity.rs)
uses this completed view for objective and projection eligibility. Acyclic
producer dependencies are evaluated in order. Unresolved components begin with
optional atoms from complete possible support, then aggregate every producer's
activity in complete rounds. Each changing round resolves at least one optional
atom as required or absent; established information cannot be retracted. The
old and new activity tables are admitted together. This finite refinement does
not enumerate answer sets or decide whether optional literals can hold together.

Rich producer bodies share the original scoped aggregate, conditional and
projection lowering. A three-state fold covers their original Boolean truth;
an optional atom and its negation remain optional. Actual costs still test the
original model through the objective query, with weight, priority and complete
tuple resolved from one binding. Source activity neither rewrites that model's
theory nor evaluates its frozen reduct.

An independently established absent producer contributes no objective row or
redundant zero-cost priority slot. For example, a required `a` makes the proposed
`n(0)` impossible in `n(N):-N=#count{1:a}`; a downstream observer of that absent
row need not publish its priority. This can shorten the raw cost vector while
preserving costs aligned by priority, the complete answer family and optimum
ties. Other conservative carriers still retain zero slots when the abstraction
does not establish absence.

The semantic bridge requires more than an empty delta. Complete typed rule and
value generation must ensure that restricting an original model to any closed
support carrier preserves its frozen reduct. Answer-set minimality then rules
out atoms outside that carrier. [SourceSupport](../lean/theorems.md) and the
[proof guide](https://github.com/GregoryGelfond/zetesis/blob/main/proofs/guide/source-support.md)
state this premise explicitly; successful Rust completion is not a proof of the
source-to-reduct correspondence.

Before formula emission, the builder records explicit ground facts in an
owner-checked source selection. Every fact retains its original root, atom and
provenance. Positive body occurrences are still named and validated, then those
of recorded facts and of supported atoms of
[certain predicates](#certain-predicates) become true; other possible support
rows do not. The same
replacement applies inside shared positive producer groups. Heads and objective
queries keep their existing representation, and so does a negative occurrence
unless it is [decided](#certain-predicates). Retained facts
force their atoms into every original model and every tested reduct model, which
justifies the replacement in the enclosing formula; a candidate omitting a fact
fails its unchanged root.

This preparation repeats fact identity reads without copying canonical atom
payload or assigning formula IDs. It collects R fact occurrences, sorts their
source IDs with O(R log R) metered work and deduplicates before publishing F
distinct identities. Temporary and retained capacity is O(R). Each emitted atom
needs at most one O(log(F + 1)) membership lookup and, when it is no recorded
fact, one lookup of its predicate among the P certain ones, O(log(P + 1))
signature comparisons; both are cached in its existing
construction metadata, and shared group nodes never repeat those lookups. Work and
retained selection storage are charged to the existing grounding limits. Collection happens during formula initialization,
so its located resource or allocation refusal can precede a later ordinary
formula-emission refusal. Semantic fact admission already completed in support.
The original source-order emission still validates all body occurrences.

Ordinary rule emission, independent component emission and streamed constraint
capture name planned positive
body atoms from the join's held [matched rows](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-themelios/src/formula_support/witnesses.rs).
The same `Witnesses` record serves support production and the producer route.
Only a passing completion lends the record and resets its unchanged-prefix
count. A lent completion holds every planned depth; a generated or head-slot
completion already undid its deepest depth, whose literal keeps the general
naming path. Owned continuation adapters carry no view.

`Builder::matched_atom` imports the row's canonical atom identity at the same
literal position where general naming would project the tuple. One
`MatchedNodes` owner per cursor and consumer retains nodes by join depth and, when
needed, a literal-to-depth inverse. It reuses only populated depths inside the
reported unchanged prefix. That cache stays current within the same traversal
and Builder; aggregate transactions append and detach only their own suffix,
leaving previously interned atomic nodes intact. Negative literals, unheld
positive depths and nested element joins keep their existing path. Factored
components use their own copied literal positions and a separate owner for each
component cursor. Scalar-rejected rows name no atoms; the existence preflight
still precedes every component's publication.

The public `row_atoms` count records successful emission/capture
naming through held rows; `row_atom_reuses` counts its unchanged-prefix subset.
The earlier producer route is excluded from both. In successful complete
comparisons with the same producer and factoring policies, each such reuse
removes one `atom_lookups` and one `node_lookups` operation. Added witness,
cache and inverse storage is leased; pushes, undo, initialization, lookup and
stores consume their actual work. An explicit work or support-byte bound can
therefore stop at a different point. An identity memo remains staged after
measurement; see [body-atom identity](https://github.com/GregoryGelfond/zetesis/blob/main/docs/design/body-atom-identity.md).

These source operations run on the host for both CPU and GPU backends. Device
membership checks consume their resulting formula graph and candidate stream;
sharing this preparation does not mean that the GPU executes source joins.

Ordinary normal rules with at least two flat positive body atoms additionally
share head projection and balanced subformulas through their [matched rows](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-themelios/src/formula_support/witnesses.rs).
The join lends the exact relation occurrences and identifies the prefix left
unchanged by its last advance. A prepared head projects arguments from those
rows into the existing canonical atom store. Repeated variables, constants and
strong negation keep their original meaning. The same projection serves
possible-support discovery and formula emission; the latter still visits every
producer, even when its head is already known.

The [formula consumer](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-themelios/src/formula_ground/producer.rs)
constructs atomic formulas and balanced groups of two or three conjuncts only
after a complete selected binding exists. Unchanged prefixes retain their
subformulas. Eligible non-prefix groups of two or three atomic witnesses also
retain reached ordered row-position tuples and their canonical formula IDs.
Each map belongs to one group with fixed source occurrences in one immutable
join snapshot; row positions from another owner cannot identify its atoms.
A hit reuses the existing subformula. A miss constructs it through the same
canonical node index. No possible row product is precomputed, and every complete
producer still publishes its implication, root and producer metadata.

Cursor and group metadata are linear in body width. The maps additionally retain
space linear in the number of distinct reached subtuples across eligible groups.
A sorted map with `m` entries takes logarithmic lookup work and can shift `m`
entries on insertion, giving quadratic total movement in the worst insertion
order. Key reads, searches, movement, retained capacity and replacement peaks
consume the existing work and storage allowances; reuse still checks
cancellation. Arithmetic, default negation and local generators retain their
existing construction path beyond the held positive-row naming above. The producer's shared node-cache owner retains its existing work units and leaves compiled groups unrecorded.

These are representation and execution changes, not an inference that possible
support is true. All producer conditions and source origins remain represented.
Finite conjunction and frozen-reduct laws justify regrouping; the join's exact
row identity and complete producer coverage are separate implementation
obligations. The `DagSharing.intern_stable_under_extension` list-model law
supports reuse of an earlier interned node; exact matching, generator safety,
passing-lend reset and cache currency remain Rust obligations. Differential
tests compare catalog order, node identities, roots and origins, including
out-of-order and owned completions. Producer tests also check original and
frozen truth for arbitrary interpretations. These tests do not establish a
source-to-Rust formal refinement.

Formula nodes use an exact-key index with the shared deterministic word hash. The separate
node sequence establishes dense IDs and output order; hash-table iteration never
participates in formula construction. Complete-key equality preserves node
identity under hash collisions. Collision probes consume the work allowance,
and node ceilings are checked before a new ID is published.

Completed formula theories always include double-negated necessary support
guards. These guards strengthen candidate checks while preserving reduct subset
freedom; they are mathematically redundant, not a selectable construction option.
An atom with an unconditional producer has none. A fact, an atom the program
derives from its facts, and the head of a choice or disjunction whose body is
true each have a producer that requires nothing, so their guard would require
truth itself: every interpretation satisfies it and its frozen form holds in
every reduct (`SupportTransposition.unconditional_guards_omitted`). Leaving it
out removes three nodes and a root for each such atom and changes no answer
set; a theory of facts and what follows from them is less than half the size.
Finding such a producer reads each of an atom's producers once, before its
guard does.
Construction uses one
[`Metadata` owner](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-themelios/src/formula_ground/metadata.rs)
with flat atom headers and shared append arenas. Each header identifies its
producer sequence, ordered source locations and first atom occurrence. Producer
links preserve insertion order and repetitions. Origin links preserve full source
identity and span order, with duplicates removed when encountered. Collecting
metadata creates no formula nodes early. The final support stage uses complete
producer sequences from this same owner.

Atoms with one recorded nonconstant producer can share necessary conditions.
For each such body, the compiler reads only its direct conjunction children;
other formulas stay opaque singleton conditions. It groups exact child-node
identities and replaces the selected family of guards
`not not (h -> AND conditions)` by guards
`not not ((OR requiring heads) -> condition)`. Both families require every
incidence's true head to have a true condition in the original interpretation.
Double negation freezes precisely that predicate for every tested interpretation,
so the conjunction of roots has the same original and arbitrary frozen truth.
Ordinary roots and shared body prefixes are unchanged. No positive support is
created by the guard disjunction. Multiple recorded producers, even duplicates,
and a false or missing producer retain their per-atom guard construction.

Complete singleton producers can also share a condition beneath several nested
conjunctions. A second pass follows only conjunction edges and can append a
double-negated requirement for a nested condition shared by at least two
heads, using an existing premise as described below. It retains the original
guards: each additional requirement is a
consequence of them. Disjunctions, implications and aggregate nodes remain
opaque conditions, and an unfinished or multiple-producer family supplies no
such inference. Repeated paths count each head once; direct conditions already
handled above are excluded.

The added requirement reuses an already represented disjunction of requiring
heads. Read-only canonical lookup finds an existing binary fold or its longest
prefix covering at least two heads, and an existing flat disjunction of the
whole group. Distinct represented premises retain their separate propagation
routes. A prefix uses only its covered heads' source evidence; the original
guards still cover the remaining heads. If neither premise exists, no extra
requirement is added. This exposes a condition when a represented disjunction
is required even though its individual heads remain undecided, without adding
new disjunction operands.

Two marked walks visit each eligible producer's conjunction DAG rather than
its unfolded tree. They use the same counted directory and incidence arena as
the direct pass, plus reusable visit marks and a queue. At most two supplemental
guards are added per shared condition. Traversal, canonical lookup, guard
publication and temporary storage retain ordinary accounting. Existing premise
reuse bounds additional graph structure; it does not eliminate preparation cost.

For direct transposition, a deterministic shape check precedes incidence-row and
formula publication. It
requires fewer estimated guard nodes, no more logical child occurrences and no
more roots; these estimates precede canonical interning and do not promise less
work for every input. Before allocating the directory, a charged catalog scan
counts eligible heads and direct incidences. Empty conjunction rows decline
sharing, and a necessary operand bound rejects families that cannot fit the
existing guard price even with perfect sharing. This precheck does not detect all
unprofitable families. They use the existing guard path after charging their
planning work. Planning can exhaust work or live workspace on a program admitted
by the original path; the compiler reports that typed refusal without refunding
work or hiding cancellation.

The shared plan uses a directory over the fixed node prefix, ordered group headers
and one complete incidence arena. Directory entries explicitly distinguish absent
groups from present indices in one machine word. The coordinate passes take
O(P + A + I) visits and O(P + I) temporary cells, for P prefix nodes, A emitted
atoms and I direct incidences. Semantic node lookup and evidence union add their
own charged comparisons, movement, copies and temporary evidence. New buffers use
the existing live workspace allowance, including growth overlap. Repeated
incidences are visited and charged; retained native operands count against the
ordinary operand ceiling.

Unselected guards keep their atom order; shared groups follow in first-incidence
order. Each shared root retains the sorted union of all participating heads'
producer sites and first occurrences. Root identity and multiplicity can change,
while every original source site remains represented. Counting, filling or
publication failure returns an admission refusal, never a partial theory.

This removes each atom's intermediate heap buffers. It adds a link word per
entry, and origin insertion can still inspect all locations associated with an
atom. The final public `formula_origins()` view owns a vector per root. Once root
and origin limits admit a guard, its ordered locations are copied directly into
that final vector. The shared arena remains live during this output assembly;
lower peak memory or faster solving does not follow from allocation count alone.
Grounding work includes shared arena relocation, origin comparisons and inserts,
producer traversal, and the final evidence traversal and copy. Allocation failure
and either origin ceiling remain located admission failures, never UNSAT.


### Optional final-rule domain guards

Eager formula preparation can request a domain attempt through the library's
`with_domain_analysis` method. The library leaves it off and the ordinary
command requests it, independently of `Indexed` or `Table`; it changes the
rows possible-support completion and final instantiation read, never the
original formula/reduct semantics. The source guide provides a
[checked on/off example](../rust/source.md#optional-domains-during-final-instantiation).

Numeric analysis reads all prepared producers and compact fact columns through
their canonical owners, without reconstructing the expanded source `Program`.
Finite guards have a separate applicability check over the exact normalized
source and its original positive flat rule occurrences, body comparisons
included. That guard profile excludes computed or generated terms in rule atoms,
negative rule-body literals, structural/local scopes in rules and richer
producers; a favorable dependency projection cannot qualify. Guard candidates
retain canonical value IDs and borrow the prepared rule occurrences through
final instantiation. Normalized statement deduplication does not merge those
occurrences or their provenance.

Objective declarations may accompany those rules. They rank answer sets and do
not produce argument values, so the domain analysis ignores their restrictions.
Guards narrow only rule joins; objective grounding, arithmetic checks, tuple
identity and scoring keep their existing paths. The guard profile still excludes
choice and aggregate producers. Producer scheduling retains its separate
applicability conditions.

The source analyzer intersects the positive argument domains binding one head
variable within each producer, then unions the results of alternative producers.
For `p(X) :- a(X), b(X).`, the bound on `p/1` is therefore the intersection of
the bounds on `a/1` and `b/1`. This information propagates to downstream rules.
Unknown is unrestricted: another finite input can still bound the conjunction.
Inflationary passes continue to a fixed point, including recursive dependencies;
a stopped analysis publishes no partial finite bounds. Argument domains do not
assert correlations between different columns of a relation.

Every complete binding must belong to the upper domain of each mandatory
positive argument. Intersecting those domains for one source variable remains
necessary, including repeated occurrences. A comparison that reads one
variable alone is decided on that variable's value, so every value it is
defined and false at is removed from the candidates as well: the candidates
that remain are exactly the values the exclusion rule leaves, decided before
any row is read. A value the comparison cannot evaluate stays a candidate, so
the join reaches it and refuses as the language reference requires. The candidates
are prepared once per rule, with the analysis; a guard resolves them into a
snapshot's dictionary, for every completion round and the final one, and
only where the candidates are fewer than the argument's domain, since a
relation offers no value outside it. Unknown contributes no
restriction. A stopped analysis or an inapplicable guard profile keeps complete
fallback. These are upper bounds on source bindings, not facts about candidate
truth or answer-set membership.

The guard builder intersects finite values by coordinates in one analysis,
retains their existing canonical term IDs, and resolves them through each support
snapshot's equality dictionaries. It exports and re-admits no term payload.
Candidates retain their original rule/row/column ownership. Both join strategies
offer their original rows to the same guard before binding and deeper probes. An
Indexed posting can include rows that fail another bound column; Table intersects its equalities
before offering rows. Thus offered-row and guard-rejection counts need not
match across strategies, even when complete bindings do.

`DomainProducers.transfer_monotone` and `derivation_covered` state the abstract
producer contract: enlarging inputs cannot shrink proposals, and every finite
producer derivation belongs to a closed upper-bound assignment. Concrete source
extraction and completed Rust iteration remain correspondence obligations.
`DomainBindings.complete_binding_survives` states the necessary-meet law under
explicit argument coverage, and `kept_binding_survives` the narrowed-candidate
law for the bindings the exclusion rule keeps. `guarded_continuations_exact` preserves the ordered
complete result list, allowing a locally matching row with no complete
continuation to disappear. The [domain-binding guide](https://github.com/GregoryGelfond/zetesis/blob/main/proofs/guide/domain-bindings.md)
keeps analyzer soundness, source/IR correspondence, dictionary identity and
recursive Rust enumeration as separate obligations. The laws are not an
end-to-end proof of the source grounder or its resource failures. Arithmetic
validation stays on the existing complete path for the excluded profiles.

Applicability, analysis, bridge and guard work consume the remaining cumulative
formula budget. Analysis has separate finite logical populations and bounded
standard allocations, outside the named support/guard byte allowance and
without a new caller-control API. Rule guards account their named scratch and
actual capacities alongside live support/table/query owners; failed work and
observed capacity remain in receipts. Optional analysis may cost more work or
storage than it saves. Its observations establish activity and completion scope,
not elapsed-time, memory or scalability improvement.

### Terminal definition analysis

The domain library separately recognizes positive definitions whose predicates
are never read by a logical rule or constraint. Every producer of a selected
predicate must qualify; complementary strong negation blocks selection because
coherence introduces a dependency. This is a structural property, independent
of predicate names, constants, filenames and `#show` declarations. Choices may
remain in the base program. Their possible atoms are an upper bound, even when
an exact-one rule selects a single value in each answer set.

For this one-layer class, the
[`TerminalDefinitions` laws](https://github.com/GregoryGelfond/zetesis/blob/main/proofs/Zetesis/TerminalDefinitions.lean)
give each base answer set a unique extension: add all heads whose positive
bodies hold in that answer. The
[`terminal::analyze` API](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-domain/src/terminal.rs)
classifies the source. Adaptive formula admission then checks complete
source-to-IR correspondence before removing any producer from the base.
Every producer must match a complete flat positive source rule, including its
typed constants and one consistent variable mapping, and every definition must
be matched by some producer. A producer's parsed origin nominates the
definition at the same place among that origin's definitions, and only a
miss falls back to trying every definition; a definition left unmatched is
tried against every producer. The certificate is the same as checking every
pair, at a cost linear in producers and definitions when compilation keeps
their order, and a shared origin alone never establishes a match. A
dependency projection cannot supply this certificate. Objectives and explicit
projection currently exclude this schedule; ordinary eager materialization
remains available.

After correspondence is established, a physical policy defers a complete group
of producers sharing predicate name, arity and sign only if at least one lowered
producer has a variable. Body-only and anonymous variables count. All producers
of that signed signature then defer together, including ground facts and rules.
Ground-only groups remain in the base, even when their rules have nonempty
positive bodies. The domain classification remains mathematically general; this
policy chooses a subset for reconstruction. The remaining source is analyzed as
the actual base. If no group is selected, ordinary materialization retains the
original preparation and its cumulative charges.

```text
prepare original source and certify terminal producer groups
select complete groups with at least one variable-bearing producer
ground the base using the original remaining allowance
close its canonical storage without retaining possible-support indexes
for each answer verified against the base reduct:
    select exactly its true base rows
    join true rows for each terminal definition
    union the resulting heads with the base answer
    publish the full answer, then evaluate its observations
```

The [source bridge](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-themelios/src/formula_terminal.rs)
retains the original program separately from the base theory and its analysis.
Reconstruction shares immutable term and tuple storage, but starts with a fresh
truth selection for every answer. Its joins use the shared whole-argument matcher
and borrowed typed keys. It neither imports a second value universe nor treats
possible support as truth. Duplicate witnesses coalesce only at head publication.
The base selection authenticates the original closed catalog once and discovers
its existing IDs in the model's semantic order, using the ordinary discovery
indexes without repeated tuple interning or semantic lookup. Only selected base
atoms become discovered; every later derived head still uses ordinary insertion.
The first reconstruction prepares the retained head and body patterns, in their
original order. Later answers reuse those patterns while initializing their own
bindings and row cursors. Preparation is charged once; its retained capacity is
counted on every call. A failed preparation publishes no partial plan.

The automatic formula route chooses this schedule over an eager base, and the
lazy formula route over a hybrid base, whose eligible constraints that do not
fit in the formula are streamed and checked before an answer is reconstructed. Explicit eager grounding still
materializes the complete theory. Base membership uses the selected CPU or GPU executor. Reconstruction
currently runs on the host. Each reconstruction starts from source admission's
account under a per-answer allowance of work and substitutions — the headroom
the formula ceilings left after grounding — whatever earlier answers used: the
number of answers is bounded by enumeration limits, time and cancellation, not
by a cumulative grounding ceiling. Session totals are reported. A refused extension
publishes no original answer and cannot establish exhausted enumeration.

### Relation rows and vector operations

A relation row is one complete typed tuple. Formula support's
[`SupportCatalog`](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-themelios/src/formula_support/relations.rs)
owns each possible atom once, with append-only, predicate-local row identities.
A checked AVL index of those identities supports membership checks without
another atom collection. The core relation owner retains its equality dictionary
and argument columns across growth rounds. A dictionary entry refers to one
whole canonical term; it does not copy that term. Each column has a
`BTreeMap<u32, Vec<usize>>` from dictionary IDs to original row positions;
insertion extends only the new row's postings. An immutable snapshot borrows
these existing columns and postings. Row and equality IDs survive append, while
queries remain bound to one particular immutable view. Numeric ID order is not
ASP term order.

Round publication opens one checked catalog append session for each contiguous
predicate run. The session reuses the one-row transaction's equality IDs and
tentative dictionary patches; scalar insertion uses the same transaction engine.
It lends each newly committed row's equality IDs directly to posting insertion,
without rebuilding a relation view. A duplicate keeps its original row and adds
no posting. Each row still admits all comparisons, reservations and publication
work before its indivisible commit. Earlier committed rows survive a later
refusal; the support build then fails, without claiming completed support.
Session capacities are charged separately from retained catalog storage,
including actual growth overlap, and are released at the end of the run.
Reusing these allocations removes repeated preparation, not dictionary searches
or per-row index maintenance.

An insertion beyond the relation's current greatest tuple reuses the published
rightmost index path. Each row still undergoes the typed maximum comparison;
numeric IDs do not establish this order. The relation and atom interner share
the same checked path mechanism. Only changed links and balances are published,
with rotation and path-refresh work admitted before the row commits. Interior
insertions or failed path preparation invalidate the retained path. This reuses
the existing mutation buffer without another tuple collection or lookup index.

The append dictionary also retains a sparse inverse from canonical term identity
to local equality ID. Tuple insertion and equality queries share that lookup.
It authenticates the term's vocabulary and readable prefix before probing the
inverse. A hit returns the established local ID; an eligible miss proves absence
from this relation's dictionary, not absence from the vocabulary or falsity.
Foreign and ingress terms use typed comparison, as do valid query terms outside
the supplied canonical prefix. The relation reader must still cover every
retained row. Static sorted dictionaries retain their own immutable lookup.

Support keeps posting lists only for the columns a join can bind: a column
holding a constant, or a variable that occurs again in the same rule, body or
head (factorization binds head variables before it probes the body), in some
join occurrence of its predicate. The rule is syntactic, and keeps a superset of
the postings its two readers consult — probes, which choose the shortest posting
among the columns a pattern binds, and totality domains, which read a column's
keys. For rules with an ordinary head and a flat body of atoms, comparisons and
bindings it keeps no column that holds only a variable occurring once, and no
column of a negated atom, which is decided by exact lookup once safety has bound
its variables (those variables still count as occurrences for the other
columns). It still keeps one kind no reader consults there: columns whose
variable's only other occurrence consumes it (in a comparison or the head)
without binding it first. A choice or conditional head, a projection and every
nested frame index every column they name. A predicate no join reads, such as a
terminal definition under eager grounding or a predicate a flat rule reads only
under negation, keeps none, and neither does a column of a flat rule holding a
variable that occurs once. The demand is
computed from the compiled rules before support grows, and its storage counts
toward the support byte ceiling once, separately from the relation indexes that
grow during publication. A column without postings is absent, not
empty: a probe still resolves its equality and narrows by its other columns, and
a totality certificate declines it as a domain of distinct values.

For a positive witness, the selector resolves known whole-column equalities and
chooses the shortest posting list. Equal-length lists retain the first known
column's list. The matcher then checks the complete tuple in original row order,
including repeated variables and structured terms. Without a known equality,
the selector offers all relation rows; a missing bound key selects none:

```text
rows = ShortestPosting(relation, KnownEqualities(pattern, binding))
bindings = FilterMap(MatchWholeTuple(pattern, binding), rows)
```

A structural argument such as `f(X,g(Y))` supplies an exact equality when all
its named variables are bound and it contains no anonymous position. The cursor
resolves its constructors through the canonical vocabulary's existing lookup,
including name, sign, arity and ordered children. It then uses the same
whole-column posting as an already bound flat argument. A missing constructor
identity selects no rows from that snapshot. Partial arguments and anonymous
positions retain the ordinary matcher; one exact argument can restrict a tuple
whose other arguments remain partial. The full matcher still checks every
offered row.

These queries admit no terms and change no incoming binding. Append-side queries
borrow a fresh lookup from the writer; completed support uses its retained
read-only lookup. Neither retains negative results across writer growth. A
cursor reuses leased term-ID frames and child-index scratch, clearing provisional
IDs after every result. Existing support-byte and work limits cover this scratch,
the temporary append lookup header and the lookup's local child capacity.
Refusal and cancellation remain typed failures. Eliminated matcher visits are
no longer charged; the additional exact-query work is charged where performed.

A cursor also retains at most one successful resolution per actual structured
source argument. Its immutable argument nodes name the input slots; one scoped
term-ID frame stores the last complete inputs and result. Reuse requires every
current input to be present and canonically identical. The fresh whole-capture
slot addresses the record directly, and the record checks the actual source
argument; ambiguous capture coordinates in manually assembled IR decline reuse.
No absence, relation row or logical activation is cached.

These records belong to one join, its source plan and its fixed support snapshot.
The append vocabulary grows monotonically; the ordinary checked argument view
still validates the result against the current reader prefix. Backtracking owns
the incoming slots and does not publish retained results into them. A changed
input invalidates the record before replacement, and a complete successful
replacement alone makes it reusable. Refusal leaves no partial valid record.
Preparation, dependency checks, ID transfers and retained capacity are charged;
only the constructor reconstruction and lookup actually avoided are omitted.

Each cursor resolves a positive occurrence to its borrowed snapshot relation on
first entry and retains that reference across backtracking. Row access and later
probes use the same immutable row owner, without searching the predicate directory
again. References remain local to the cursor's snapshot; a new support round
resolves its own relations, including predicates newly inserted in the directory.

The indexed selector folds known equalities directly into its shortest posting.
It uses the core relation's checked single-equality resolver, shared with owned
`Query` construction. Flat probes need no temporary key or equality vectors;
structural probes supply their resolved argument frame. Within this resolver,
every later variable slot and column is still checked after a missing value;
interruption returns no partial posting. Per-step work admission and completed
failure prefixes remain observable. Owned public queries retain their existing
frame and equality-vector capacity receipts. The cursor's resolved-reference
capacity is charged with its other retained join storage.

This describes witness selection, not complete grounding. Scope, generators,
scalar guards and candidate gates retain their separate contracts. The
[bounded posting diagnostic](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-themelios/README.md#inspect-posting-selectivity)
compares intersections with an independent full-row scan. It is compiled only
for tests and does not replace production selection. Its counters measure
selectivity; integer comparisons and complete tuple probes have different costs.

The catalog cannot grow while its snapshot is borrowed. Once a round finishes,
the snapshot drops before new atoms are appended. A failed tuple or posting
extension returns no usable support owner. The completed final snapshot supplies
formula emission and objective eligibility. The core catalog uses the shared
checked AVL implementation for row order only. Nodes contain only IDs and
links; typed comparisons inspect their actual descriptor/text prefixes. An
insertion resolves existing values through the inverse; a genuinely new value
is appended to the dictionary and chained under its semantic content hash
(`Hash for TermRef`, consistent with term equality), with no value order to
search or rebalance. A value the read cannot name (uninterned or foreign) is
found by hashing it once and comparing only the values in its hash chain, so
its comparisons do not grow with the dictionary. Hashing reads every payload
word once and is charged one unit per expanded node and per eight canonical
bytes, at insertion and at each such lookup; the chain adds one `u32` link per
value and a head table to the catalog's named bytes. Repeated new values share
the same tentative local ID. Row membership, dictionary representatives,
inverse and content entries and columns publish together after all fallible
checks. No historical sorted row or dictionary sequence is shifted.
Typed comparisons, node inspection, append copies and posting construction
consume the grounding work budget. Inverse lookup uses fixed integer keys with
expected constant-time hash lookup; internal hash probes are not individually
cancellable. Reservations, relocation and publication are admitted before they
run. Named storage includes addressable key/value capacity and conservative
growth overlap, excluding opaque hash-control and allocator storage. It is not
a process-memory bound. Snapshot construction visits predicates without
revisiting their rows.

These catalogs belong to possible-support construction. A completed support
owner is published only after a complete round adds no new head. Formula
emission and hybrid constraint checking borrow that support; its possible rows
do not establish candidate truth or reduct membership. Prepared hybrid rules
retain ordering, necessary pattern rows and successful totality evidence for
one exact completed support owner, with no candidate truth or traversal cursor.

Finite-table queries use
[`zetesis_core::table::Table`](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-core/src/table.rs).
Preparation borrows an immutable typed relation and builds value-to-row bitsets.
The formula query workspace prepares each table index on demand; ordinary table
joins and necessary finite-domain selection use the same table and mask
operations. Each selection owns its row mask, while value projections borrow the
prepared table. Typed comparison, work admission and cancellation remain part
of these operations. A refusal publishes no partial table or selection and
preserves its completed work and capacity receipts.

`FormulaLimits::max_support_bytes` bounds one evolving canonical support authority
and its current prefix, relation/equality metadata, postings, borrowed snapshot
objects and query capacity, including scratch and named growth overlap. Terms
and atoms are counted by that authority once; predicate relations and pending
rounds retain scoped IDs. Named shared-family headers and reference-count control
words are included. Unmodelled allocator/tree/runtime overhead and unrelated
grounding state remain separate. The independent cumulative source-expansion
budget still applies, and this support limit is not RSS.

Ordinary execution derives this support capacity from the shared `--memory`
allowance. Zero memory supplies zero capacity. The library's explicit
`FormulaLimits` remains available for callers that need to bound individual
operations. Work statistics retain their meaning independently of that policy.

Row identity connects relational semantics to masks, intersections and gathers.
Combining two column masks means intersecting positions in the same relation
snapshot; it must not combine values from different tuples. The bounded
[`relation` library](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-core/src/relation.rs)
provides the immutable column view used by eager formula support. It borrows canonical `AtomRef` rows or construction descriptions,
then encodes complete typed values through a dictionary of borrowed references.
It preserves row occurrences and their order, including duplicate tuples, and
keeps original catalog indices distinct from local positions. Explicit predicate
arity and row count distinguish an empty relation from a nullary tuple.

The equality columns use 8-, 16- or 32-bit cells behind one borrowed `Column`
view. Decoding returns the same `u32` dictionary identifier; it neither renumbers
values nor changes typed term order. Immutable construction chooses a sufficient
width from its dictionary. An appendable catalog widens a column before a new
identifier is published, charging the copied cells and simultaneous old/new
storage. A later refusal can retain that wider capacity while preserving every
published row. Clearing a catalog retains its reusable capacity. There is no
retained unpacked copy. Headers, indexes and allocator capacity still count, so
narrower cells alone do not establish a smaller complete owner or faster query.

Hybrid constraint checks map completed support rows to the formula's atom IDs
and filter them by the current region's decisions. They retain no truth from an
earlier region or model; the possible-support owner remains unchanged. Queries
and selections borrow their exact relation owner. A selection validates
ordered positions; it does not establish complete grounding or answer-set
membership. Equality filtering is complete relative to its supplied input rows:

```text
query = ResolveEqualities(relation, known_values)
selected = Filter(AllEqualitiesHold(query), supplied_rows)
bindings = FilterMap(MatchWholeTuple(pattern, binding), selected)
```

This conjunction-filter primitive does not replace the eager grounder's shortest
posting policy. Intersecting every posting would skip additional budgeted matcher
visits and value extraction, which can change checked-failure boundaries. Such a
consumer must establish preservation of successful bindings and typed failures
for its own matching operation.

The same equality predicate can produce ordered positions or packed row bits.
[`Relation::select_mask`](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-core/src/relation/selection.rs)
writes matching input positions directly into their mask words. This avoids a
position-vector intermediate when the consumer requires masks. Decoding the
result over original row order yields the same selected occurrences; distinct
rows containing equal tuples keep distinct bits. The packed output still spans
the original relation, so sparse inputs do not imply small mask storage.

An empty conjunction retains every supplied row; a missing dictionary value
retains none. Numeric ID order does not implement numeric comparison, ASP term
order or arithmetic. The existing matcher remains responsible for structural
terms, repeated variables and checked binding generation. The
[column laws](https://github.com/GregoryGelfond/zetesis/blob/main/proofs/guide/column-relations.md)
state the reconstruction and ordered-selection arguments and their limits.
The eager support catalog uses this representation as described above. Adoption
by other grounding consumers requires the same coherent tuple ownership and
removal of redundant stores; an experimental copy alone establishes neither a
smaller memory footprint nor faster grounding.

The formula binding planner also derives finite integer envelopes from directed
affine comparisons when ordinary binding steps cannot advance. For an inequality
`a₁X₁ + … + aₙXₙ ≤ b`, it derives an endpoint for one variable from known
endpoints of the other terms. Each round reads the previous intervals, combines
simultaneous proposals by minimum or maximum, and installs only missing
endpoints. At most two endpoints per variable can be installed. This bounds the
analysis independently of numeric tightening or contradictory cycles.

```text
intervals = EmptyEndpoints(variables)
repeat at most 2 × Count(variables):
    proposals = ReduceBounds(Map(DeriveFrom(intervals), inequalities))
    additions = MissingEndpoints(intervals, proposals)
    if Empty(additions): stop
    intervals = Install(intervals, additions)
range = FirstFiniteUnboundRange(intervals, boundVariables)
return range
```

This is the finite-envelope fallback, not the complete source planner. Existing
joins and generators remain responsible for their own scopes and dependencies.
The scheduler consumes the returned range and resumes binding. Its cursor
enumerates the resulting plan and retains every original condition.
The [implementation](https://github.com/GregoryGelfond/zetesis/blob/main/crates/zetesis-themelios/src/formula_binding_guard/envelope.rs)
uses checked coefficients and bounds, charges analysis work and storage, and
retains the original scalar conditions. A conservative interval may propose
extra rows; it may not omit a satisfying substitution.

For `V` scoped variables, `C` inequalities and at most `E` expression nodes,
one fallback uses `O(EV + CV + V)` logical storage and at most `O(CV³)` endpoint
work. Existing binding steps run first, so already resolved scopes avoid this
analysis. These bounds describe the dense implementation, not the size of its
subsequent substitution family.

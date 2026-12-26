# 0.10.0 names: the table, the method and the order of work

This is the working document of [ruling 0020](../rulings/0020-names-levels-and-the-literature.md). The ruling
states the rules; this page holds the list they apply to, and it changes as names are settled. It adds to the
0.10.0 work of [ruling 0012](../rulings/0012-cleanup-and-optimization.md): the cleanup pass now has a
vocabulary to clean toward.

A row's **state** is one of:

- **decided**: the owner decided it, by his own word or by his confirmation of ruling 0020 on 2026-12-19;
- **proposed**: a candidate that was not yet discussed with the owner;
- **open**: no candidate is good enough yet.

"Ours" in the source column marks a term this project introduces (ruling 0020, rule 2).

## The search

> Close the partial interpretation under the program. If it is inconsistent, it has no answer set. If it is
> total, verify that it is an answer set. Otherwise choose an open atom and do the same for both refinements.

Every name in the first three tables is a word of this sentence or of its proof.

## The partial interpretation

Source for the object and its order: Van Gelder, Ross and Schlipf (1991), Definitions 2.4 and 2.6. A partial
interpretation is a consistent set of literals; it is total when it contains every atom or its negation; the
order is inclusion. The negation of that definition is falsity, not strong negation: an atom is *false* in a
partial interpretation when it is decided not to belong to the set sought. At level I the atoms of the search
are the program's literals, so `p` and `-p` are two atoms, and `{p}. {-p}.` has the empty answer set as the
total partial interpretation in which both are false. Assigning false to `p` never asserts `-p`.

| Old (`zetesis-algebra`, `region.rs`) | New | State | Note |
| --- | --- | --- | --- |
| `Region` | `PartialInterpretation` | decided | `PartialModel` only with a proved guarantee. In the Lean this is a change of shape, not of word: `Search.Region` admits a lower bound that is not within its upper bound, and `Algebra.refuting` uses it; consistent regions map to partial interpretations and the others to the inconsistent outcome |
| `all_open(n)`, `try_all_open` | `new(n)`, `try_new`, `try_new_with` | decided | a constructor is a noun or `new` |
| `hold(a)`, `cut(a)` | `assign(a, true)`, `assign(a, false)` | decided | an assertion; it never overwrites: the result extends the input or is inconsistent |
| `decision(a)` | `value(a)` | decided | the one primitive query; three values |
| `is_held`, `is_cut` | `is_true`, `is_false` | decided | |
| `is_open` | `is_undefined` | decided | |
| `held()`, `open()`, `decided()` | sets by comprehension from `value` | decided | named only where a caller needs the set |
| `split(a)` | `choose(a)` | decided | gives the two refinements |
| `len`, `is_empty` | `atom_count`; `is_empty` removed or renamed | proposed | they count atoms, not assigned values |
| `highest_open` | `next_atom` or a name of the order of choices | open | level I heuristic |
| `Entry<S>` | `Pending<S>` | decided | produced, not yet processed; may become private |
| `prefer`, `defer`, `take_deferred`, `split_atom`, `with_held_first` | `SearchOrder` | open | the owner's word for the group; its shape is to be settled from the code |
| `mask_words`, `open_word`, `decision_words`, `snapshot_decided`, `retained_bytes` | kept, with *open* and *decided* replaced | proposed | level I names |
| (none) | *extends*, *refinement*, *total* | decided | ours for *extends* and *refinement*; *total* is the source's word |

## The closure

| Old | New | State | Note |
| --- | --- | --- | --- |
| narrowing (the operation) | closure | decided | laws owed: see the table of laws |
| `Narrowing` (the outcome) | open | open | `Closure` was proposed; a type named for an operation's result needs a noun |
| `Narrowing::Refuted` | `Inconsistent` | decided | |
| `Narrowing::Fixed { changed }` | `Closed { refined }` | proposed | *closed* is a property here, not a type |
| `Subject` (Lean), the subject of a pass | `RefinementOperator` | decided | three laws owed for each: see the table of laws |
| `SubjectStep` | `RefinementOutcome` | decided | `Unchanged`, `Refined`, `Inconsistent` |
| `joint` (Lean) | `closure` | proposed | the least common fixed point that extends the input |

## The well-founded operator

Sources: Van Gelder, Ross and Schlipf (1991), Definitions 2.4, 3.1 to 3.3, 3.6 and 3.7, for the operator and
its model; Van Gelder (1993), Definitions 5.1 and 5.2, for the alternating fixpoint. The names are those of
the Lean modules `WellFounded`, `WellFoundedModel` and `AlternatingFixpoint`, in the namespace `WellFounded`.
They state the specification of the solver's negative propagation for a program of rules. One row is the
module `PossibleFoundednessOperator`, in the namespace `PossibleFoundedness`: the same construction for
producers whose bodies are formulas. All are **proposed**; none was discussed with the owner. No Rust item
has these names yet.

| Old | New | State | Note |
| --- | --- | --- | --- |
| (none) | `BodyTrue`, `BodyFalse` | proposed | a body is true, or false, in a partial interpretation: the source's words for a literal (Definition 2.4), said of a body. *Blocked* is not used for the second: `FormulaBounds.Blocked` is another notion |
| (none) | `Derived` | proposed | ours: the source names `T_P` by its letter only. `CertainAtoms.Derived` is another declaration, in another namespace |
| (none) | `Unfounded`, `GreatestUnfounded` | proposed | the source's words (Definitions 3.1 and 3.2) |
| (none) | `PossibleConsequence`, `Possible` | proposed | ours: one step of derivation by the rules whose bodies are not false, and its least closed set, which is the complement of the greatest unfounded set. *Closed* stays a property: `Closed (PossibleConsequence P c) Y`, with no name of its own |
| (none) | `W` | proposed | the source's letter (Definition 3.3), as a region |
| (none) | `narrow`, `operator`, `translated` | proposed | ours: `I ⊔ W_P(I)` as a function, as a `RefinementOperator` for the program's answer sets, and for the answer sets of the program's Ferraris translation. `narrow` follows `RefinementOperator.narrow` |
| (none) | `model` | proposed | the source's *well-founded partial model* (Definitions 3.6 and 3.7). *Model* is used because both guarantees are proved: some interpretation that satisfies every rule with a head extends it (`model_partial_model`), and every answer set extends it (`model_contains`). Constraints are not read. It is a `Region`, consistent by `model_consistent`. The source's programs are normal; for a program with `not not` the name denotes the least fixed point of the same operator, which no source read names. No type `PartialModel` is introduced: which guarantee that type certifies stays open |
| (none) | `alternatingFixpoint` | proposed | Van Gelder's word, stated by the least consequence set of the reduct. The definition takes every program; the name is claimed for a program with no atom under `not not`, where the region is the well-founded model (`model_eq_alternating`) |
| (none) | `containment`, `joint_inside_of_closed`, `joint_inside_of_listed`, `joint_inside_model` | proposed | ours: the laws that compare a family's joint fixed point with the operator's. They follow `joint` and change with it |
| (none) | `KnownFalse`, `ClosedIn`, `PossiblyFounded`, `PossibleFoundedness.operator`, `PossibleFoundedness.containment` | proposed | ours, in the module `PossibleFoundednessOperator`: the formulas that the knowledge of a region says fail; a set closed in a region under the producers and atomic choices whose relaxed bodies may be true; the least such set, the *possibly founded atoms*; the refinement operator that makes every other atom false; and its containment law. They follow `PossibleFoundedness` and its `bodyUpper`. No source was read for these words |
| (none) | *unfounded set*, *greatest unfounded set*, *alternating fixpoint* | proposed | the sources' words, in the glossary |
| (none) | *well-founded operator* | proposed | the source names `W_P` by its letter; a source for the name is owed |

## The search and what it seeks

| Old (`walk.rs`, `class.rs`) | New | State | Note |
| --- | --- | --- | --- |
| `Walk` | `Search` | decided | |
| `Visit` | `Candidate` | decided | total, not yet verified |
| `Step::Refuted`, `Leaf`, `Split(a)` | `Inconsistent`, `Total`, `Choose(a)` | decided | |
| `inspect` | `classify` or `next_step` | proposed | |
| `Counting`, `Step::Counted`, `Visit::Counted` | removed | decided | ruling 0020, rule 9 |
| `RegionStatistics` and its fields | `SearchStatistics`; fields follow the rows above | proposed | `splits_since` counts more than choices: see the faults below |
| `with_narrowed_root` | `with_closed_root` | proposed | |
| `Class` | `Family` | decided | a family of interpretations given by a property |
| `AnswerSetsSought` | `AnswerSets` | decided | |
| `Countermodels`, `Countermodel` | `Counterexamples`, `Counterexample` | decided | a candidate is refuted by a counterexample |

## A rule and a program

Sources: Gelfond and Lifschitz (1988, 1991) for normal rules and for literals with strong negation; Lifschitz,
Tang and Turner (1999) for nested expressions.

| Old | New | State | Note |
| --- | --- | --- | --- |
| the taxonomy by `Producer` | `DefiniteClause`, `HornClause`, `NormalRule`, `ChoiceRule`; `Formula` | decided | each comment says what the name denotes |
| a rule with nested expressions | `NestedRule` | decided | |
| (none) | `NonDisjunctive` | decided | the class of programs |
| `positive`; `gate_false`, `gateFalse`, `negative` | `PositiveBody`, `NegativeBody` | decided | the three parts describe a body that is a conjunction of literals; a general nested expression keeps its structure |
| `gate_true`, `gateTrue`, `doubleNegative` | `NestedBody` | decided | ours |
| `-p` as a second atom | `Literal` at level T; the second atom at level I, with a bridge | decided | |
| (none) | `ExtendedLiteral`: a literal, or a literal under `not` | decided | a public source is owed |
| the role of `filter` | `extensional` | decided | a ground condition whose truth is fixed outside the program; the field's shape is open |
| `Neg` (Lean, Ferraris) | `dneg` | proposed | default negation |
| `Body` (Lean) | a name that says "the positive body holds in X" | open | |
| `Stable` (Lean) | `AnswerSet` | proposed | last, on its own branch |
| `FrozenReduct` | `Reduct` (the notion), `FerrarisReduct` (this one) | decided | a trait only when a second reduct exists |
| `FrozenSubject`, `FrozenPositive…`, `FrozenPreparation…` | open | open | the next group to bring to the owner |
| seed, carrier, `Accept`, `NegatesWithin` | *determining set*; *feasible* fixed point of Γ restricted to it | decided | ours; `z` is a fixed point when Γ(`z`) ∩ `S` = `z`, and feasible when Γ(`z`) satisfies every constraint, as `Accept` requires; the identifier for "atoms under default negation" is open |

## Relational operators and reductions

| Old (`operators.rs`, `reduction.rs`) | New | State | Note |
| --- | --- | --- | --- |
| `join` | `equijoin` | decided | |
| `project` | `head_projection` | decided | a generalized projection |
| `least` | `least_fixed_point` | decided | monotonicity is a stated premise and a Lean lemma |
| `union`, `filter` | kept | decided | each contract says rows with duplicates, or sets |
| `bind`, `rows` | open | open | see the faults below: the Rust and the Lean `Bind` are different operations |
| `All`, `Any`, `CheckedSum`, `Minimum`, `Reduction`, `Verdict` | kept | decided for `All`, `Any`; proposed for the rest | |

## What leaves the algebra

`Meter`, `Quota`, `Reservation`, `Refusal`, `Stop`, `LocalQuota`, `Cancellation`, `Pool`, `spawn`, `live`,
`peak`, `pending`, `surrender`. The owner agreed that they do not belong in the algebra and that their names
may differ by backend. Proposed: a small common contract for work and stopping stays where every backend can
state it, and each backend owns its mechanisms and their names. **Open**: where the contract lives.

## The public interface and the command line

A first census of the public names of every crate found these with the most effect on a reader. All are
**proposed**; none was discussed with the owner.

| Old | New | Why |
| --- | --- | --- |
| `zetesis_core::Model` | `Interpretation` | construction establishes no modelhood |
| `SessionModel` (alias) | removed in favor of `AnswerSet` | it names a checked member |
| `Literal::holds` (`zetesis-solve`, query) | `Literal::atom` | it constructs a literal; it asks no question |
| `zetesis_solve::Literal` (query), with `Literal::not` | `ExtendedLiteral`, or a documented query type of its own | `not p` is an extended literal, not a literal |
| `Completion` (`zetesis-solve`) | `SearchTermination` | rule 5 reserves *completion*; only exhaustion establishes coverage |

The census is partial: it marked 163 of about 5,300 Rust entries and 67 of 1,486 Lean declarations. The rest
is owed before the public interface is called aligned.

## Method

1. **Only the word changes.** Rename in place, in one branch per group, with the Lean, the manual and the
   statistics names in the same branch. A printed label or a JSON key is not renamed without the owner's
   recorded approval (ruling 0020, 0.9.0 compatibility). A client outside the group may keep the old name
   through an alias for the length of the work; no alias is released.
2. **The shape changes** (a real type for a literal, the body as three parts, the reduct as a transformation).
   Write the new definition beside the old one at level T, prove the bridge, move users one at a time, remove
   the old one when its last user is gone.
3. The algebra is not forked. Its operations, names and laws with their Lean are settled together, before the
   backends are reworked.
4. Every renamed public item gets its entry in [api-changes.md](api-changes.md).
5. A theorem of the literature enters the list of results only after it was read in its paper (rule 10).

## Order of work

1. The fault in the row binder (below, fault 1): a wrong answer comes before any rename.
2. Removal of the counted visit.
3. The glossary page, with the terms of this page and the reserved words.
4. The algebra's contract: the renames of the first three tables, with the laws owed, the Lean beside them.
5. The rule and the program at level T, with the bridge; the tight chapter restated on the ladder of rule
   forms; Fages's theorem as the first entry of the list of results.
6. The reduct group and the retirement of *frozen*.
7. The census of public names completed; the public interface and the command line aligned.
8. `Stable` to `AnswerSet` in the Lean, last.

Engagement of workers, the well-founded model as a first pass and the bench's later steps run beside this
order; they are not part of it.

## Laws owed

| Operation | Law | Where it is owed |
| --- | --- | --- |
| closure under a fixed family of operators, when its result is consistent | the result extends the input; a second closure changes nothing; of two inputs with one extending the other, the results stand in the same order when both are consistent. A pass after a row was learned or a bound tightened uses another family and may refine further | Lean, and a property test |
| closure, when its result is inconsistent | no member of the family sought extends the input | Lean |
| each `RefinementOperator` | extensive; monotone; it removes no member of the family sought. The first two are what makes the closure the least common fixed point that extends the input | Lean, per operator |
| `assign(a, v)`, `a` in range | on success `a` has value `v` and no other atom changed; inconsistent exactly when `a` already had the opposite value | Lean, and a property test |
| `assign(a, v)`, `a` out of range | an error of use, not an inconsistency | the Rust contract; today both return `false` |
| `least_fixed_point` | for a monotone step, a successful result is fixed by the step and contained in every fixed point; it is the limit of the iteration from the empty set; a refusal gives no result | Lean lemma; the premise in the Rust contract |
| the generating schedule of the binder | it returns the rows of the filter-only schedule, for a template in which every generated slot has a declared finite domain | a property test (fault 1) |
| a bridge | the level I object denotes the level T object, and operations agree | Lean |

## What the step 4 branch leaves

The branch `perf/clingo6-lessons/wp-13-partial-interpretation` renames the decided rows of the first three
tables, with the Lean and the manual, except the following. Each item says where it goes.

- `held()`, `open()` and `decided()` keep their names: a later change, as [api-changes.md](api-changes.md)
  says.
- The operation *narrowing* is not yet called *closure*: that rename is its own work package, after the
  learning lesson. Until then the code and its new documentation say *narrowing* for the operation.
- In the Rust, the singular *Countermodel* of the last row of the third table keeps its name. No item of the
  algebra has it; it is a variant of other enums, such as `Oracle`, `Interruption` and `Served`, and its label
  *countermodel* is printed text (`Oracle::label`), which is not renamed without the owner's recorded
  approval (see Method, item 1).
- The Lean constructors `refuted` of `CoverageTree` and `Pending.Step` keep their name, unlike
  `Step::Inconsistent`: they also close a total candidate that a counterexample refutes.
- The Lean names that say *countermodel*, such as `ReductRegions.countermodels_exact`,
  `ReductRegions.stable_iff_no_countermodel`, `Algebra.countermodelVerdict`,
  `Algebra.countermodel_verdict_independent` and `Algebra.countermodelSubjects`, are renamed later, each
  theorem with its entry in `proofs/renames.json`.
- The Lean laws owed for `assign`, for `choose` across the bridge (through `toRegion` its two refinements are
  `Region.splitFalse` and `Region.splitTrue`) and for a total partial interpretation (through `toRegion` it
  is a `Region.singleton`) come later, with the move of the laws off `Region`. The branch states the bridge
  for the objects only.
- The private enum `Candidate` of `zetesis-themelios/src/formula_hybrid.rs`, whose variant
  `PartialInterpretation` holds a partial interpretation that need not be total, is renamed later: a
  candidate is total.

## Faults found while the names were read

Reading every name against its definition showed places where the code, the Lean and the manual disagree.
Each is to be corrected in the branch that touches it, or on its own. Fault 1 was reproduced with the
program shown. Faults 2 to 9 were found by reading and are confirmed against the code in the branch that
corrects them.

1. **Wrong answer.** Under the generating schedule the binder does not test the declared domain of a slot that
   an arithmetic step generates (a sum, a product and a quotient were reproduced). `p(X,Y,Z) :- X=1..2, Y=1..2, Z=0..2, X+Y=Z.` has the one atom `p(1,1,2)`; the
   solver derived four. The 0.9.0 release has the fault. It is corrected on its own branch, test first.
2. `bind` takes a `support` argument that the CPU implementation ignores; every caller passes an empty set.
   The Lean `Lifted.Bind` depends on the set of atoms; the Rust operation is a fusion of row generation and
   residual filtering. One of the two descriptions must change.
3. The manual's execution chapter describes the removed counted-interval route in the present tense; the
   Lean's `FormulaRegions` introduction describes a clause search that is no longer the candidate producer.
4. The vocabulary page names six identifiers that do not exist in the code.
5. The semantics chapter says learned rows have one family and one source; the code has two families and
   three sources, and that decides where a row may be reused.
6. `LeafRefinement` says a row of the specialized search flows back to the ledger; the code keeps it in a
   local cache.
7. The `zetesis-ferraris` README omits the shifted producers of a disjunctive head.
8. `splits_since` counts a deferral and a refused copy as a split; the search's termination comment claims
   that every pushed entry has one more decided atom, which a deferral does not.
9. The retention window's comment suggests that the newest entry lies outside the window; the code counts it
   inside.

## Stop rules

- A group of names is brought to the owner once. It is reopened only for a new fact.
- A departure from the literature's form that Lean's idiom or the implementation forces is written in the
  glossary with its reason, and left.
- A rename that cannot keep the whole gate green in one branch is split, not forced.
- The census is finished when every public name has a mark, not when every name is changed.

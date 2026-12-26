# Glossary

This page defines the terms of answer set programming that the manual, the Rust code and the Lean library
use. It is the one place where a term is defined. A term is the literature's word in the literature's sense,
and its entry names the source in which that sense was read. Where the literature has no word, the project
introduces one, and its entry says **a term of this project**.

The [vocabulary page](vocabulary.md) is the companion of this one: it starts from a concept and lists its
present representations in the code and the library. Some of those representations still carry older names;
each entry below says so under "In the code". The planned names are in the repository's table of names,
`docs/0.10.0/names.md`.

## Sources

- **GL 1988**: Gelfond and Lifschitz, *The Stable Model Semantics for Logic Programming* (1988).
- **GL 1991**: Gelfond and Lifschitz, *Classical Negation in Logic Programs and Disjunctive Databases* (1991).
- **VGRS 1991**: Van Gelder, Ross and Schlipf, *The Well-Founded Semantics for General Logic Programs* (1991).
- **VG 1993**: Van Gelder, *The Alternating Fixpoint of Logic Programs with Negation* (1993).
- **Fages 1994**: Fages, *Consistency of Clark's Completion and Existence of Stable Models* (1994).
- **LTT 1999**: Lifschitz, Tang and Turner, *Nested Expressions in Logic Programs* (1999).
- **EL 2003**: Erdem and Lifschitz, *Tight Logic Programs* (2003).
- **Ferraris 2005**: Ferraris, *Answer Sets for Propositional Theories* (2005).

Section, definition and theorem numbers are those of the authors' copies that were read.

## Programs and their parts

**Atom.** A predicate symbol applied to terms. A ground atom has no variable.

**Literal.** An atom `A` or its classical negation `¬A`, written `-A` in a program. An expression `not A` is
not a literal (GL 1991, Section 1). *In the code:* a literal `-p` is an atom of its own, the *positive form*
of the literal; see that entry.

**Classical negation.** The negation `¬` of a literal. `¬A` says that `A` is false; it is derived by rules,
like any atom (GL 1991, Section 1). Also called strong negation.

**Default negation.** The connective `not`. `not L` says that there is no evidence for `L`. GL 1991 call it
negation as failure; this manual says default negation, and *dneg* for short.

**Extended literal.** A literal `L`, or a literal under default negation, `not L`. A source for this sense
of the term is still to be cited; until then the definition stands as the project's.

**dneg-literal.** A literal under default negation, `not L`. **A term of this project.**

**Nested literal.** A literal under two default negations, `not not L`. **A term of this project**, for the
simplest nested expression of LTT 1999. Under one interpretation `not not L` and `L` have the same truth
value. They are still not interchangeable in a rule: the program `p ← not not p` has the answer sets ∅ and
{`p`}, and `p ← p` has only ∅ (LTT 1999). Three default negations are equivalent to one (LTT 1999), so no
further form is needed.

**Rule.** An expression `Head ← Body`. A *general* (or *normal*) rule has an atom for head and a body
`A₁, …, Aₘ, not Aₘ₊₁, …, not Aₙ` (GL 1991, Section 1, after Lloyd). An *extended* rule has literals where the
general rule has atoms (GL 1991, form (1)).

**Positive body, negative body, nested body.** For a rule whose body is a conjunction of literals, each
under no, one or two default negations: the literals under none; those under one; those under two. The first
two names are the literature's usual ones; *nested body* is **a term of this project**. *In the code:*
`positive`, `negative` and `doubleNegative` in the Lean library's `Semantics.Rule`; `gate_false` and
`gate_true` in the Rust templates for the second and third.

**Constraint.** A rule with no head, `← Body`. No answer set satisfies its body.

**Extensional predicate.** A predicate whose extension is given to the program as facts and not defined by
its rules (the usage of GL 1991, Section 3).

**Nested expression.** A formula built from literals with conjunction, disjunction and default negation,
allowed in the body and the head of a rule (LTT 1999).

## Interpretations

**Interpretation.** A set of ground atoms: the atoms taken to be true. Every other atom is false.

**Satisfies.** The relation between an interpretation and a literal, a body, a rule, a formula or a program.
This manual uses the word for nothing else.

**Model.** An interpretation that satisfies the program. The word is used only where satisfaction is
established.

**Partial interpretation.** A consistent set of literals over the atoms of a program, each atom either
stated true, stated false, or neither (VGRS 1991, Definition 2.4). The negation here is falsity, not
classical negation. An atom that is neither is *undefined*. *In the code:*
`zetesis_algebra::partial_interpretation::PartialInterpretation`: `value` gives an atom's value, `is_true`,
`is_false` and `is_undefined` test it, and `assign` asserts one. In the Lean library it is
`PartialInterpretation`, and `PartialInterpretation.toRegion` gives the region of the search that denotes it.
Older names and comments call it a *region* and its true, false and undefined atoms *held*, *cut* and
*open*.

**Total.** Said of a partial interpretation that states every atom true or false (VGRS 1991, Definition 2.4).
A total partial interpretation denotes one interpretation, the set of the atoms it states true, and each
interpretation is denoted by one total partial interpretation. *In the code:* `search::Step::Total`, the step
of the search for a total pending partial interpretation, beside `Step::Inconsistent` and `Step::Choose`.

**Extends.** One partial interpretation extends another when it contains it: every atom that the second
states true or false, the first states the same (the order of VGRS 1991, which they call the natural
ordering, inclusion). The name *extends* for this order is **a term of this project**.

**Refinement.** A proper extension. **A term of this project.** *In the code:*
`PartialInterpretation::choose(a)` gives the two refinements in which the undefined atom `a` is false and
true.

**Partial model.** A partial interpretation that can be extended to a total model of the program (VGRS 1991,
Definition 2.6). The solver's partial interpretations carry no such guarantee, and are not called partial
models.

**Unfounded set.** A set `X` of atoms is unfounded with respect to a partial interpretation `I` when each
rule whose head is in `X` has a body literal that is false in `I`, or a positive body atom in `X` (VGRS 1991,
Definition 3.1). No such rule can be the first to derive an atom of `X`. *In the code:* `WellFounded.Unfounded`
in the Lean library.

**Greatest unfounded set.** The union of the sets that are unfounded with respect to `I` (VGRS 1991,
Definition 3.2). It is an unfounded set. *In the code:* `WellFounded.GreatestUnfounded` in the Lean library.
Its complement there is `WellFounded.Possible`, the least set closed under the rules whose bodies are not
false in `I`.

**Well-founded operator.** The transformation `W_P` of VGRS 1991 (Definition 3.3). From a partial
interpretation `I` it concludes true the head of each rule whose body is true in `I`, and false each atom of
the greatest unfounded set with respect to `I`. It is monotone (Lemma 3.3). VGRS 1991 name it by its letter;
a source for the name *well-founded operator* is still to be cited, and until then the name stands as the
project's. *In the code:* `WellFounded.W` in the Lean library. `WellFounded.narrow` joins its conclusions to
`I`, and `WellFounded.operator` is that narrowing as a refinement operator. It is the specification of the
solver's negative propagation; no Rust item is claimed to compute it.

**Well-founded model.** The least fixed point of the operator of VGRS 1991 (Definition 3.3): a partial model
of the program (Theorem 3.6). Every stable model, read as a total partial interpretation, extends it
(Corollary 5.7): an atom that it states true is in every stable model, and one that it states false is in
none. *In the code:* `WellFounded.model` in the Lean library, for the rules of `Semantics.Rule`; it does not
read constraints. `WellFounded.model_contains` proves the second property for it.
`WellFounded.model_partial_model` proves the first for the rules that have a head: some interpretation that
satisfies each of them extends the model. With a constraint a program can have no model, as `a. :- a.` has
none, and its well-founded model is then no partial model of it. The programs of VGRS 1991 are normal. For a
program with a nested literal, `WellFounded.model` is the least fixed point of the same operator, and both
theorems hold for it; no source read here gives it a name.

**Alternating fixpoint.** The least fixed point of the *alternating transformation* of a program. The
transformation takes a set of atoms as false, derives what the rules then give, takes the atoms not derived
as false, and does the same once more (VG 1993, Definitions 4.2 and 5.1). With the atoms derived from it, it
is the *alternating fixpoint partial model* (Definition 5.2), which is identical to the well-founded partial
model (Theorem 7.8). *In the code:* `WellFounded.alternatingFixpoint` in the Lean library, stated by the
smallest set closed under the rules of the reduct that have a head, `Semantics.Gamma`; the paper's
transformation on negative literals is not restated there.
`WellFounded.model_eq_alternating` proves it the well-founded model for a program with no nested literal.
The Lean definition takes every program. With a nested literal it is not claimed to be the alternating
fixpoint: for `a :- not a, not b. b :- not not a, not b.` it makes `a` true and false
(`Examples.WellFounded.three_cycle_alternating_conflict`).

## Answer sets

**Reduct.** For a ground general or extended program Π and a set `S`, the program Π<sup>S</sup> obtained by
deleting each rule that has `not L` in its body with `L` in `S`, and then every `not L` from the bodies that
remain (GL 1988; GL 1991, Section 2). A program with variables stands for its ground instances, and the
reduct is taken of those: this is a definition and prescribes no order of grounding. For a propositional
theory, the reduct of Ferraris 2005 (Section 2.1) replaces each outermost subformula that `S` does not
satisfy by ⊥. *In the code:* `zetesis_ferraris::FrozenReduct` is
the second.

**Answer set.** A set `S` of ground literals is an answer set of an extended program Π when it is the answer
set of the reduct Π<sup>S</sup>, a program without `not` (GL 1991, Section 2, equation (2)). The answer set of
a program without `not` is the smallest set closed under its rules that, if it contains a pair `A`, `¬A`,
contains every literal. By this definition the program `p. ¬p.` has one answer set, the set of all literals.
The solver returns consistent answer sets only, and none for that program; see *positive form*. For a
propositional theory, an answer set is a minimal set that satisfies the theory's reduct relative to it
(Ferraris 2005, Section 2.1). For the rules that its `Semantics.Rule` represents, the Lean library proves the
forms equal; its statements are listed under "The equal forms" in `proofs/guide/reading-order.md` in the
repository.

**Stable model.** An answer set of a general program: a set of atoms (GL 1988). For a program without
classical negation the two terms name the same sets (GL 1991, Section 2).

**Positive form.** For a literal `¬P(…)`, the atom `P′(…)` of a new predicate `P′`; a positive literal is
its own positive form. Π⁺ is the general program obtained by replacing every literal of Π by its positive
form. A consistent set `S` is an answer set of Π exactly when `S`⁺ is an answer set of Π⁺ (GL 1991,
Section 4, Proposition 2). This is how the solver represents classical negation: `-p` is the atom of the
positive form, and a constraint keeps `p` and `-p` apart.

**Candidate.** A total partial interpretation that the search produced and that is not yet verified to be
an answer set. **A term of this project.** *In the code:* `zetesis_algebra::search::Candidate`; the search
for a counterexample hands over its total partial interpretations with the same type.

**Counterexample.** For a candidate `M`, a model of the reduct relative to `M` that is a proper subset of
`M`. A candidate with a counterexample is not an answer set. **A term of this project**; older text says
*countermodel*. *In the code:* `zetesis_algebra::Counterexamples`, the family of a candidate's
counterexamples that its reduct search seeks; `AnswerSets` is the family of answer sets, and both are kinds of
the sealed trait `Family`.

**World view.** In this project, the complete family of a program's answer sets. An enumeration that stopped
early has not established it.

## Completion and tightness

**Completion.** Clark's completion of a program, and nothing else in this manual.

**Tight.** A finite ground program of general rules is tight when its atoms can be ranked so that each
atom in the positive body of a rule ranks below the rule's head. The program `p. p ← p.` is not tight,
although its answer sets are the models of its completion. The answer sets of a tight program are exactly
the models of its completion: Fages 1994 (Theorem 3.2) proves it for the programs he calls
positive-order-consistent, and EL 2003 (Theorem 1) give the form with nested bodies and constraints under
the name *tight*. The library's statement and its limits are listed under "The equal forms" in
`proofs/guide/reading-order.md` in the repository.

## The search

**Closure.** The operation that extends a partial interpretation by what the program forces, up to a fixed
point. Its result is a partial interpretation that extends the input, or *inconsistent* when it has shown
that no answer set extends the input: the program forces an atom to be both true and false, or the body of
a constraint is forced true. *In the code:* narrowing; its inconsistent result is `Narrowing::Inconsistent`.

**Determining set.** A set `S` of atoms of a program such that two answer sets that agree on `S` are equal.
**A term of this project.** For a program whose rules have at most one head atom, the atoms that occur
under one or two default negations form one (`Semantics.stable_iff_exists_seed` in the Lean library, for
its `Semantics.Program`). The disjunctive fact `a | b.` shows that the limit matters: no atom occurs under
default negation, and its two answer sets agree on the empty set.

**Feasible.** Said of a set `z` of atoms, for a program of such rules and a set `S` that contains every atom
under one or two default negations. Let Γ(`z`) be the least set closed under the rules of the reduct
relative to `z`. Then `z` is feasible when Γ(`z`) ∩ `S` = `z` and Γ(`z`) violates no constraint of that
reduct. The feasible sets are exactly the parts in `S` of the answer sets. **A term of this project.** *In
the code:* `Semantics.Accept` in the Lean library.

**Pending.** Said of a partial interpretation that the search produced and did not yet process. **A term of
this project.** *In the code:* `zetesis_algebra::partial_interpretation::Pending`, which also carries the
search's preference for its next choice and the caller's state; in the Lean library, `Pending` pairs a
region with the subtree that covers it.

**Refinement operator.** A map that takes a partial interpretation to one that extends it, or to
*inconsistent*, and removes no member of the family sought: every member that agrees with the input agrees
with the result. The closure applies a family of them up to a common fixed point. **A term of this
project**; older text says *subject*. *In the code:* `Algebra.RefinementOperator` in the Lean library,
which also requires it to be monotone, and the private trait `RefinementOperator` of `zetesis-stable`.

## Words this manual avoids

- *naf-literal*: see dneg-literal.
- *frozen*, for a reduct or a candidate: it names no object of the theory. It remains in identifiers until
  they are renamed.
- *completion*, for anything but Clark's.
- *model*, for an interpretation not shown to satisfy anything.

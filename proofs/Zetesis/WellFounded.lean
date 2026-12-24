import Zetesis.Algebra
import Zetesis.Bounds

/-!
# The well-founded operator

The specification of the solver's negative propagation. Van Gelder, Ross and
Schlipf (VGRS 1991) read a program under a partial interpretation `I` twice:
`T_P(I)` holds the atoms a rule derives, and the greatest unfounded set
`U_P(I)` holds the atoms no rule can come to support. Their operator `W_P`
makes the first true and the second false (Definition 3.3). This module states
those objects for the library's ground rules.

## Objects

A partial interpretation is read as a region
(`PartialInterpretation.toRegion`): `lower` holds the true atoms, and an atom
outside `upper` is false. The operator is stated on regions because it is also
needed where the two bounds of a region disagree. Its image can make one atom
true and false; such a region holds no answer set, and a search reads it as a
conflict.

- `BodyTrue` and `BodyFalse`: every literal of a body is true in `I`; some
  literal of it is false in `I` (Definition 2.4).
- `Derived`: `T_P(I)`, the heads of the rules whose bodies are true in `I`.
- `Unfounded`: an unfounded set with respect to `I` (Definition 3.1). Every
  rule for one of its atoms has a body false in `I` or a positive atom in the
  set.
- `GreatestUnfounded`: `U_P(I)`, the union of the unfounded sets
  (Definition 3.2).
- `PossibleConsequence` and `Possible`: one step of derivation by the rules
  whose bodies are not false in `I`, and the least set closed under that step.
  It is built from nothing: an atom that `I` makes true is not a seed.
- `W`: `W_P(I)` as a region, with `Derived` below and `Possible` above.
- `narrow`: `I ⊔ W_P(I)`, the region with what `W_P` concludes from it.

## Laws

- A set is unfounded exactly when its complement is closed
  (`unfounded_iff_complement_closed`). Hence the greatest unfounded set is
  unfounded and is the complement of the possible atoms
  (`greatest_unfounded_is_unfounded`, `greatest_unfounded_iff_not_possible`).

## The rule form

The rules are `Semantics.Rule`, the form in which the library defines an
answer set by the reduct (`Semantics.Stable`). The laws meet that definition
with no translation, and `NormalFerraris.answer_set_iff` carries the operator
to the answer sets of a theory. A normal rule has a head and no atom under
`not not`; for normal rules every definition here is the one cited. The form
holds three more things:

- `not not a` is read as true in `I` when `a` is true and as false when `a` is
  false. The rule `a ← not not a`, the normalized choice `{a}`, then keeps `a`
  possible and derives it only where it is already true.
- A rule whose `filter` does not hold has no effect, as in
  `Semantics.Consequence`.
- A rule with no head, a constraint, is not read. The operator stays sound for
  the answer sets; what a constraint forces is the work of other operators.

## Scope

The laws hold for every program of this form over any type of atoms. No
finiteness is assumed. With constraints, choice rules, rules with several head
atoms, nested bodies and aggregates, the solver's closure is a different sound
operator, which may be stronger or weaker than this one. Its laws are
elsewhere: `FormulaBounds` (the readings of formulas and the unsupported cut,
`unsupported_cut_with_choices`), `PossibleFoundedness` (a set closed under
every possible producer holds every answer set, for bodies that are arbitrary
formulas), `ExternalSupport` and `DisjunctiveSupport` (support by producers),
`AggregateBodyWitnesses` (aggregate bodies) and `Bounds` (the bounds of the
reduct's least model).

Not proved: that the propagation steps of the Rust solver reach this
operator's closure, and any correspondence between these definitions and the
Rust code.
-/

namespace Zetesis.WellFounded

open Semantics
open FormulaBounds (Inside)
open Algebra hiding Closed

universe u

variable {α : Type u}

/-! ## A body under a partial interpretation -/

/-- The body of `r` is **true in** `c`: each of its literals is true in `c`
(VGRS 1991, Definition 2.4). An atom is true in `c` when `c.lower` holds it and
false when `c.upper` does not. So `not a` is true when `a` is false, and
`not not a` is true when `a` is true. An atom outside `c.upper` is required for
`not a`: that `c.lower` lacks `a` is not enough. -/
def BodyTrue (r : Rule α) (c : Region α) : Prop :=
  (∀ a, a ∈ r.positive → c.lower a) ∧
  (∀ a, a ∈ r.doubleNegative → c.lower a) ∧
  (∀ a, a ∈ r.negative → ¬ c.upper a)

/-- The body of `r` is **false in** `c`: one of its literals is false in `c`
(VGRS 1991, Definition 2.4). `not a` is false when `a` is true, and `not not a`
is false when `a` is false. Such a rule derives nothing in any interpretation
that `c` contains. -/
def BodyFalse (r : Rule α) (c : Region α) : Prop :=
  (∃ a, a ∈ r.positive ∧ ¬ c.upper a) ∨
  (∃ a, a ∈ r.doubleNegative ∧ ¬ c.upper a) ∨
  (∃ a, a ∈ r.negative ∧ c.lower a)

/-! ## Derived atoms, unfounded sets and possible atoms -/

/-- **The derived atoms** `T_P(c)`: the heads of the rules whose bodies are
true in `c` (VGRS 1991, Definition 3.3). The paper names this transformation by
its letter only; *derived* is this module's word. A rule whose filter does not
hold derives nothing. -/
def Derived (P : Program α) (c : Region α) : Atoms α :=
  fun a => ∃ r, r ∈ P ∧ r.head = some a ∧ r.filter ∧ BodyTrue r c

/-- `X` is **an unfounded set** of `P` with respect to `c` (VGRS 1991,
Definition 3.1): each rule for an atom of `X` has a body that is false in `c`,
or has a positive atom in `X`. No rule can then be the first to derive an atom
of `X`, so all of `X` may be made false together. -/
def Unfounded (P : Program α) (c : Region α) (X : Atoms α) : Prop :=
  ∀ r, r ∈ P → r.filter → ∀ a, r.head = some a → X a →
    BodyFalse r c ∨ ∃ b, b ∈ r.positive ∧ X b

/-- **The greatest unfounded set** `U_P(c)`: the union of the sets unfounded
with respect to `c` (VGRS 1991, Definition 3.2). `greatest_unfounded_is_unfounded`
shows that the union is itself unfounded. -/
def GreatestUnfounded (P : Program α) (c : Region α) : Atoms α :=
  fun a => ∃ X, Unfounded P c X ∧ X a

/-- **One step of possible derivation** in `c`: the heads of the rules whose
bodies are not false in `c` and whose positive atoms lie in the given set. The
proof of Theorem 8.1 of VGRS 1991 builds the complement of the greatest
unfounded set with this transformation. A set that the step maps into itself is
*closed* in `c`: `Closed (PossibleConsequence P c) Y`. -/
def PossibleConsequence (P : Program α) (c : Region α) : Transformer α :=
  Bounds.SelectedConsequence P (fun r => ¬ BodyFalse r c)

/-- **The possible atoms** of `c`: the least set closed in `c`. They are the
atoms that the rules not yet false in `c` can derive from nothing, and
`greatest_unfounded_iff_not_possible` makes them the complement of the greatest
unfounded set. The name is this module's.

An atom that `c` makes true is not a seed. It is possible only when a rule
derives it. The operator then finds a true atom that nothing supports, and the
reading stays monotone; a seeded reading would do neither. -/
def Possible (P : Program α) (c : Region α) : Atoms α :=
  Least (PossibleConsequence P c)

/-- **The operator** `W_P(c) = T_P(c) ∪ ¬·U_P(c)` of VGRS 1991
(Definition 3.3), as a region: the derived atoms are true, and the atoms of the
greatest unfounded set are false, so the possible atoms are the upper bound
(`w_false_iff_greatest_unfounded`). The letter is the paper's. -/
def W (P : Program α) (c : Region α) : Region α :=
  ⟨Derived P c, Possible P c⟩

/-- **The well-founded narrowing** `c ⊔ W_P(c)`: `c` together with what `W_P`
concludes from it. -/
def narrow (P : Program α) (c : Region α) : Region α :=
  c.narrow (Derived P c) (Possible P c)

/-- The possible atoms are closed in `c`: a rule whose body is not false in `c`
and whose positive atoms are possible has a possible head. -/
theorem possible_closed (P : Program α) (c : Region α) :
    Closed (PossibleConsequence P c) (Possible P c) :=
  least_closed (Bounds.selected_consequence_mono P _)

/-- The possible atoms are the least set closed in `c`. -/
theorem possible_least {P : Program α} {c : Region α} {Y : Atoms α}
    (closed : Closed (PossibleConsequence P c) Y) : Sub (Possible P c) Y :=
  least_le closed

/-- **A set is unfounded exactly when its complement is closed.**

Proof outline. Let `X` be unfounded and let a step derive `a` from the
complement of `X` by a rule `r`. If `a` were in `X`, then `r` would have a body
false in `c` or a positive atom in `X`; the step excludes both. Conversely, let
the complement be closed and take a rule `r` for an atom `a` of `X`. If the
body of `r` is not false in `c` and no positive atom of `r` is in `X`, the step
derives `a` from the complement, so `a` is outside `X`: a contradiction. -/
theorem unfounded_iff_complement_closed (P : Program α) (c : Region α) (X : Atoms α) :
    Unfounded P c X ↔ Closed (PossibleConsequence P c) (fun a => ¬ X a) := by
  constructor
  · intro unfounded a step member
    obtain ⟨r, inP, head, filter, usable, body⟩ := step
    rcases unfounded r inP filter a head member with bodyFalse | ⟨b, inBody, inX⟩
    · exact usable bodyFalse
    · exact body b inBody inX
  · intro closed r inP filter a head member
    by_cases bodyFalse : BodyFalse r c
    · exact Or.inl bodyFalse
    · by_cases meets : ∃ b, b ∈ r.positive ∧ X b
      · exact Or.inr meets
      · have body : Body r (fun b => ¬ X b) :=
          fun b inBody inX => meets ⟨b, inBody, inX⟩
        have outside : ¬ X a := closed a ⟨r, inP, head, filter, bodyFalse, body⟩
        exact absurd member outside

/-- **A set is closed exactly when its complement is unfounded.** The other
reading of `unfounded_iff_complement_closed`, with the same argument. -/
theorem closed_iff_complement_unfounded (P : Program α) (c : Region α) (Y : Atoms α) :
    Closed (PossibleConsequence P c) Y ↔ Unfounded P c (fun a => ¬ Y a) := by
  constructor
  · intro closed r inP filter a head outside
    by_cases bodyFalse : BodyFalse r c
    · exact Or.inl bodyFalse
    · by_cases leaves : ∃ b, b ∈ r.positive ∧ ¬ Y b
      · exact Or.inr leaves
      · have body : Body r Y := fun b inBody =>
          Classical.byContradiction fun notY => leaves ⟨b, inBody, notY⟩
        have inside : Y a := closed a ⟨r, inP, head, filter, bodyFalse, body⟩
        exact absurd inside outside
  · intro unfounded a step
    obtain ⟨r, inP, head, filter, usable, body⟩ := step
    apply Classical.byContradiction
    intro outside
    rcases unfounded r inP filter a head outside with bodyFalse | ⟨b, inBody, notY⟩
    · exact usable bodyFalse
    · exact notY (body b inBody)

/-- The greatest unfounded set is an unfounded set: a rule for one of its atoms
is a rule for an atom of some unfounded set, which gives the rule a false body
or a positive atom in that set, hence in the union. -/
theorem greatest_unfounded_is_unfounded (P : Program α) (c : Region α) :
    Unfounded P c (GreatestUnfounded P c) := by
  intro r inP filter a head member
  obtain ⟨X, unfounded, inX⟩ := member
  rcases unfounded r inP filter a head inX with bodyFalse | ⟨b, inBody, bInX⟩
  · exact Or.inl bodyFalse
  · exact Or.inr ⟨b, inBody, X, unfounded, bInX⟩

/-- Every unfounded set lies in the greatest one. -/
theorem unfounded_sub_greatest {P : Program α} {c : Region α} {X : Atoms α}
    (unfounded : Unfounded P c X) : Sub X (GreatestUnfounded P c) :=
  fun _ member => ⟨X, unfounded, member⟩

/-- The atoms that are not possible form an unfounded set. -/
theorem not_possible_unfounded (P : Program α) (c : Region α) :
    Unfounded P c (fun a => ¬ Possible P c a) :=
  (closed_iff_complement_unfounded P c (Possible P c)).mp (possible_closed P c)

/-- **The greatest unfounded set is the complement of the possible atoms.**

Proof outline. An atom of an unfounded set `X` is not possible: the complement
of `X` is closed, and the possible atoms are the least closed set. An atom that
is not possible is in the unfounded set of all such atoms. -/
theorem greatest_unfounded_iff_not_possible (P : Program α) (c : Region α) (a : α) :
    GreatestUnfounded P c a ↔ ¬ Possible P c a := by
  constructor
  · intro member possible
    obtain ⟨X, unfounded, inX⟩ := member
    have complementClosed : Closed (PossibleConsequence P c) (fun b => ¬ X b) :=
      (unfounded_iff_complement_closed P c X).mp unfounded
    exact possible_least complementClosed a possible inX
  · intro notPossible
    exact ⟨fun b => ¬ Possible P c b, not_possible_unfounded P c, notPossible⟩

/-- An atom is false in `W_P(c)` exactly when it is in the greatest unfounded
set: the region `W` is the operator of the paper. -/
theorem w_false_iff_greatest_unfounded (P : Program α) (c : Region α) (a : α) :
    ¬ (W P c).upper a ↔ GreatestUnfounded P c a :=
  (greatest_unfounded_iff_not_possible P c a).symm

end Zetesis.WellFounded

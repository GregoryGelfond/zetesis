import Zetesis.FormulaBounds

/-!
# Partial interpretations and the regions of the search

A **partial interpretation** gives each atom one of three values: true, false
or undefined. Van Gelder, Ross and Schlipf (1991, Definition 2.4) define it as a
consistent set of literals; a value for each atom is the same object, since a
consistent set holds at most one of an atom and its negation. That negation is
falsity, not strong negation. A partial interpretation is *total* when it
leaves no atom undefined, and `J` *extends* `I` when `J` gives every atom that
`I` makes true or false the same value. The source orders partial
interpretations by inclusion; the word *extends* is this project's.

The coverage tree of `Search.lean` is stated over `Region`, an interval of
interpretations: those that contain its lower set and lie within its upper set.
A region is *consistent* when its lower set lies within its upper set. This
module states the partial interpretation beside `Region` and joins the two by a
bridge:

- `toRegion` sends a partial interpretation to a consistent region
  (`toRegion_consistent`) whose interpretations are those whose total partial
  interpretations extend it (`toRegion_contains_iff`);
- `ofRegion` sends a consistent region back, and the two maps are inverse
  (`ofRegion_toRegion`, `toRegion_ofRegion`);
- the order is the region order: `J` extends `I` exactly when `toRegion J` is
  inside `toRegion I` (`extends_iff_inside`);
- a region that is not consistent contains no interpretation
  (`Region.contains_none_of_not_consistent`): it is the inconsistent outcome,
  not a partial interpretation.

`Region` remains the type of the search's laws; a law moves to the partial
interpretation when its uses have this bridge. That the Rust
`zetesis_algebra::partial_interpretation::PartialInterpretation` over a finite
carrier denotes a `PartialInterpretation`, and its `value` this `value`, is an
implementation obligation and is not proved here.
-/
namespace Zetesis

universe u

namespace Region

variable {α : Type u}

/-- A region is consistent when its lower set lies within its upper set: no
atom must both hold and not hold. -/
def Consistent (c : Region α) : Prop :=
  Sub c.lower c.upper

/-- A region that contains an interpretation is consistent. -/
theorem consistent_of_contains {c : Region α} {z : Atoms α} (contains : c.Contains z) :
    c.Consistent :=
  sub_trans contains.1 contains.2

/-- A region that is not consistent contains no interpretation: it is the
inconsistent outcome of the search, not a partial interpretation. -/
theorem contains_none_of_not_consistent {c : Region α} (inconsistent : ¬ c.Consistent)
    (z : Atoms α) : ¬ c.Contains z :=
  fun contains => inconsistent (consistent_of_contains contains)

end Region

/-- A partial interpretation of the atoms `α`: each atom is true (`some true`),
false (`some false`) or undefined (`none`). This is Van Gelder, Ross and
Schlipf's consistent set of literals (1991, Definition 2.4), given by the value
of each atom. -/
structure PartialInterpretation (α : Type u) where
  /-- The value of an atom: `some true`, `some false`, or `none` when it is
  undefined. -/
  value : α → Option Bool

namespace PartialInterpretation

variable {α : Type u}

/-- `J` extends `I`: every atom that `I` makes true or false has the same value
in `J`. The source orders partial interpretations by inclusion; the word
*extends* is this project's. -/
def Extends (J I : PartialInterpretation α) : Prop :=
  ∀ a b, I.value a = some b → J.value a = some b

/-- A partial interpretation is total when it leaves no atom undefined (Van
Gelder, Ross and Schlipf 1991, Definition 2.4). -/
def Total (I : PartialInterpretation α) : Prop :=
  ∀ a, I.value a ≠ none

open Classical in
/-- The total partial interpretation of an interpretation `z`: an atom of `z`
is true, and every other atom is false. -/
noncomputable def ofInterpretation (z : Atoms α) : PartialInterpretation α :=
  ⟨fun a => some (decide (z a))⟩

/-- The region of the interpretations that agree with `I`: its lower set is the
atoms `I` makes true, and its upper set the atoms `I` does not make false. -/
def toRegion (I : PartialInterpretation α) : Region α :=
  ⟨fun a => I.value a = some true, fun a => I.value a ≠ some false⟩

open Classical in
/-- The partial interpretation of a region: an atom of its lower set is true,
an atom outside its upper set is false, and every other atom is undefined. A
consistent region is the region of its partial interpretation
(`toRegion_ofRegion`). -/
noncomputable def ofRegion (c : Region α) : PartialInterpretation α :=
  ⟨fun a => if c.lower a then some true else if c.upper a then none else some false⟩

open Classical in
/-- The partial interpretation of an interpretation is total. -/
theorem ofInterpretation_total (z : Atoms α) : (ofInterpretation z).Total := by
  intro a
  show some (decide (z a)) ≠ none
  exact Option.some_ne_none _

/-- The region of a partial interpretation is consistent: an atom it makes true
is not false. -/
theorem toRegion_consistent (I : PartialInterpretation α) : I.toRegion.Consistent := by
  intro a (isTrue : I.value a = some true)
  show I.value a ≠ some false
  rw [isTrue]
  exact fun same => Bool.noConfusion (Option.some.inj same)

open Classical in
/-- An interpretation lies in the region of `I` exactly when its total partial
interpretation extends `I`: the interpretations of the region are the total
extensions of `I`, each read as the set of its true atoms.

Proof outline. The region holds `z` when `z` contains every atom `I` makes true
and no atom `I` makes false. The total partial interpretation of `z` makes an
atom true exactly when `z` contains it, so it extends `I` under the same two
conditions. -/
theorem toRegion_contains_iff (I : PartialInterpretation α) (z : Atoms α) :
    I.toRegion.Contains z ↔ (ofInterpretation z).Extends I := by
  constructor
  · intro contains a b holds
    show some (decide (z a)) = some b
    cases b with
    | true =>
      have member : z a := contains.1 a holds
      rw [decide_eq_true member]
    | false =>
      have nonmember : ¬ z a := fun member => contains.2 a member holds
      rw [decide_eq_false nonmember]
  · intro extending
    have trueAtoms : Sub I.toRegion.lower z := by
      intro a (isTrue : I.value a = some true)
      have agrees : some (decide (z a)) = some true := extending a true isTrue
      exact of_decide_eq_true (Option.some.inj agrees)
    have falseAtoms : Sub z I.toRegion.upper := by
      intro a member (isFalse : I.value a = some false)
      have agrees : some (decide (z a)) = some false := extending a false isFalse
      exact of_decide_eq_false (Option.some.inj agrees) member
    exact ⟨trueAtoms, falseAtoms⟩

/-- Reading back the region of a partial interpretation gives the partial
interpretation. -/
theorem ofRegion_toRegion (I : PartialInterpretation α) : ofRegion I.toRegion = I := by
  have sameValue : ∀ a, (ofRegion I.toRegion).value a = I.value a := by
    intro a
    cases atomValue : I.value a with
    | none => simp [ofRegion, toRegion, atomValue]
    | some b => cases b <;> simp [ofRegion, toRegion, atomValue]
  show PartialInterpretation.mk (ofRegion I.toRegion).value = PartialInterpretation.mk I.value
  exact congrArg PartialInterpretation.mk (funext sameValue)

/-- A consistent region is the region of its partial interpretation, so each
consistent region is the region of exactly one partial interpretation
(with `ofRegion_toRegion`).

Proof outline. An atom of the lower set is true, so it is in both new bounds,
and by consistency in the old upper set. An atom outside the lower set but in
the upper set is undefined, and one outside both is false; each new bound
agrees with the old one on them. -/
theorem toRegion_ofRegion {c : Region α} (consistent : c.Consistent) :
    (ofRegion c).toRegion = c := by
  have sameLower : ∀ a, (ofRegion c).value a = some true ↔ c.lower a := by
    intro a
    by_cases lower : c.lower a
    · simp [ofRegion, lower]
    · by_cases upper : c.upper a <;> simp [ofRegion, lower, upper]
  have sameUpper : ∀ a, (ofRegion c).value a ≠ some false ↔ c.upper a := by
    intro a
    by_cases lower : c.lower a
    · simp [ofRegion, lower, consistent a lower]
    · by_cases upper : c.upper a <;> simp [ofRegion, lower, upper]
  have lowers : (ofRegion c).toRegion.lower = c.lower := atoms_ext sameLower
  have uppers : (ofRegion c).toRegion.upper = c.upper := atoms_ext sameUpper
  show Region.mk (ofRegion c).toRegion.lower (ofRegion c).toRegion.upper =
    Region.mk c.lower c.upper
  rw [lowers, uppers]

/-- `J` extends `I` exactly when the region of `J` is inside the region of `I`:
the order of partial interpretations is the precision order of the search's
regions (`FormulaBounds.Inside`). -/
theorem extends_iff_inside (J I : PartialInterpretation α) :
    J.Extends I ↔ FormulaBounds.Inside J.toRegion I.toRegion := by
  constructor
  · intro extending
    have trueAtoms : ∀ a, I.toRegion.lower a → J.toRegion.lower a :=
      fun a isTrue => extending a true isTrue
    have notFalseAtoms : ∀ a, J.toRegion.upper a → I.toRegion.upper a :=
      fun a notFalse isFalse => notFalse (extending a false isFalse)
    exact ⟨trueAtoms, notFalseAtoms⟩
  · intro inside a b holds
    cases b with
    | true => exact inside.1 a holds
    | false =>
      show J.value a = some false
      exact Decidable.byContradiction fun notFalse => inside.2 a notFalse holds

end PartialInterpretation

end Zetesis

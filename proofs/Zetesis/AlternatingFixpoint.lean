import Zetesis.WellFoundedModel

/-!
# The well-founded model and the reduct bounds

`Bounds` narrows a region by two least consequence sets: `LowerGamma`, of the
rules that pass `Bounds.MustRemain`, and `UpperGamma`, of the rules that pass
`Bounds.MayRemain`. A rule that passes the first test remains in the reduct of
every interpretation of the region. The second test is an upper bound: a rule
that remains in the reduct of some interpretation of the region passes it
(`Bounds.remains_sandwich`), and a rule can pass it and remain in none
(`Examples.WellFounded.contradictory_rule_never_remains`). This module relates
that narrowing to the well-founded operator, and so gives the well-founded
model a second characterization, by the reduct alone. The reduct is read
through its least consequence set, `Gamma P z`: the least set closed under the
rules of the reduct that have a head. Constraints are not read.

- A region closed under the well-founded operator is closed under the two
  reduct bounds, for every program (`reduct_closed_of_closed`). So the
  well-founded model is a fixed point of `Bounds.Narrow P Full`
  (`model_bounds_fixed`). The converse is not claimed of every region: the
  reduct bounds derive from nothing, and the operator also derives from the
  atoms that a region makes true.
- For a program with no atom under `not not`, the well-founded model is the
  least fixed point of `Bounds.Narrow P Full` (`model_least_bounds_fixed`).
  It is `alternatingFixpoint P` (`model_eq_alternating`): its true atoms are
  the least fixed point of `Gamma P` applied twice, and the atoms it admits are
  the least consequence set of the reduct at those true atoms.

This is the alternating fixpoint of Van Gelder (1993). The paper builds its
partial model from the false atoms: the least fixpoint of the alternating
transformation, with the atoms that then follow (Definitions 5.1 and 5.2). It
proves that model identical to the well-founded partial model (Theorem 7.8).
In this module, for a program with no atom under `not not`, the atoms that
`alternatingFixpoint P` admits are the greatest fixed point of `Gamma P`
applied twice (`alternating_upper_fixed`, `alternating_upper_greatest`), and
its true atoms are the reduct's least consequence set at them
(`alternating_lower_eq`). The complement of that greatest fixed point
corresponds to the paper's least fixpoint, which is a set of false atoms. The
correspondence is not formal here: the paper's transformation on sets of
negative literals is not restated.

The second part needs its hypothesis. That a program has no atom under
`not not` suffices for `Gamma P` to be antitone (`gamma_antitone`), and
`Gamma P` applied twice is then monotone and has a least fixed point.
`alternatingFixpoint` is defined for every program, and with `not not` the
second part can fail. For the choice `a ← not not a`, `Gamma P` is not
antitone (`Examples.choice_gamma_not_antimonotone`), and
`alternatingFixpoint P` is not the well-founded model
(`Examples.WellFounded.choice_alternating_differs`). For `a ← not a, not b`
with `b ← not not a, not b`, `Gamma P` applied twice has no fixed point, and
`alternatingFixpoint P` makes `a` true and false
(`Examples.WellFounded.three_cycle_gamma_twice_no_fixed_point`,
`Examples.WellFounded.three_cycle_alternating_conflict`). No correspondence
with the Rust solver is stated.
-/

namespace Zetesis.WellFounded

open Semantics
open FormulaBounds (Inside)
open Algebra hiding Closed

universe u

variable {α : Type u}

/-! ## Closed regions and the reduct bounds -/

/-- A rule whose body is not false in a region passes the test
`Bounds.MayRemain`: no atom under `not not` is false, and no atom under `not`
is true. The test is an upper bound on the rules of the reducts of the
region's interpretations. It reads each atom alone, so it gives no
interpretation in whose reduct the rule remains, and a rule can pass it and
remain in none (`Examples.WellFounded.contradictory_rule_never_remains`). -/
theorem may_remain_of_not_body_false {r : Rule α} {c : Region α}
    (usable : ¬ BodyFalse r c) : Bounds.MayRemain r c :=
  ⟨fun a inBody => Classical.byContradiction fun excluded =>
      usable (Or.inr (Or.inl ⟨a, inBody, excluded⟩)),
   fun a inBody held => usable (Or.inr (Or.inr ⟨a, inBody, held⟩))⟩

/-- **A region closed under the well-founded operator is closed under the two
reduct bounds**: it holds the lower bound and admits no more than the upper
bound.

Proof outline. A rule that must remain and whose positive atoms the region
makes true has a body true in the region, so the region derives its head and,
being closed, holds it: the true atoms are closed under the lower bound's
rules. The possible atoms use fewer rules than the upper bound, and the region
admits only possible atoms. -/
theorem reduct_closed_of_closed (P : Program α) {c : Region α}
    (closed : Inside c (W P c)) :
    Sub (Bounds.LowerGamma P c) c.lower ∧ Sub c.upper (Bounds.UpperGamma P c) := by
  have lowerClosed : Closed (Bounds.LowerConsequence P c) c.lower := by
    intro a step
    obtain ⟨r, inP, head, filter, mustRemain, body⟩ := step
    exact closed.1 a ⟨r, inP, head, filter, ⟨body, mustRemain.1, mustRemain.2⟩⟩
  have fewerRules : TBelow (PossibleConsequence P c) (Bounds.UpperConsequence P c) :=
    Bounds.selected_consequence_refines P fun _ usable => may_remain_of_not_body_false usable
  have possibleWithin : Sub (Possible P c) (Bounds.UpperGamma P c) := least_mono fewerRules
  exact ⟨least_le lowerClosed, sub_trans closed.2 possibleWithin⟩

/-- A region is a fixed point of the narrowing by the reduct bounds, with no
atom excluded, exactly when it holds the lower bound and admits no more than
the upper bound. -/
theorem bounds_narrow_fixed_iff (P : Program α) (c : Region α) :
    Bounds.Narrow P Full c = c ↔
      Sub (Bounds.LowerGamma P c) c.lower ∧ Sub c.upper (Bounds.UpperGamma P c) := by
  constructor
  · intro fixed
    constructor
    · intro a least
      have held : (Bounds.Narrow P Full c).lower a := Or.inr ⟨least, True.intro⟩
      rw [fixed] at held
      exact held
    · intro a held
      have narrowed : (Bounds.Narrow P Full c).upper a := by
        rw [fixed]
        exact held
      exact narrowed.2.1
  · intro closed
    have keeps : Inside (Bounds.Narrow P Full c) c :=
      ⟨fun _ held => Or.inl held, fun _ held => held.1⟩
    have states : Inside c (Bounds.Narrow P Full c) := by
      constructor
      · intro a held
        rcases held with stated | least
        · exact stated
        · exact closed.1 a least.1
      · intro a held
        exact ⟨held, closed.2 a held, True.intro⟩
    exact inside_antisymm keeps states

/-- **The well-founded model is a fixed point of the narrowing by the reduct
bounds**, for every program. -/
theorem model_bounds_fixed (P : Program α) : Bounds.Narrow P Full (model P) = model P :=
  (bounds_narrow_fixed_iff P (model P)).mpr (reduct_closed_of_closed P (model_closed P))

/-! ## Programs with no atom under `not not` -/

/-- A rule with no atom under `not not` remains in the reduct of an
interpretation exactly when no atom under `not` holds there. -/
theorem remains_iff_of_plain {r : Rule α} (plain : r.doubleNegative = []) (z : Atoms α) :
    Remains r z ↔ ∀ a, a ∈ r.negative → ¬ z a := by
  constructor
  · intro remains
    exact remains.2
  · intro negative
    refine ⟨?_, negative⟩
    intro a inBody
    rw [plain] at inBody
    cases inBody

/-- **Without `not not`, the least consequence set of the reduct is antitone**
in the interpretation: a larger interpretation removes more rules from the
reduct. -/
theorem gamma_antitone (P : Program α) (plain : ∀ r, r ∈ P → r.doubleNegative = [])
    {z z' : Atoms α} (sub : Sub z z') : Sub (Gamma P z') (Gamma P z) := by
  have fewerRules : TBelow (Consequence P z') (Consequence P z) := by
    intro X a step
    obtain ⟨r, inP, head, filter, remains, body⟩ := step
    have remainsZ : Remains r z :=
      (remains_iff_of_plain (plain r inP) z).mpr
        fun b inBody held => remains.2 b inBody (sub b held)
    exact ⟨r, inP, head, filter, remainsZ, body⟩
  exact least_mono fewerRules

/-- Without `not not`, the lower reduct bound of a region is the least
consequence set of the reduct at the atoms the region admits. -/
theorem lower_gamma_eq (P : Program α) (plain : ∀ r, r ∈ P → r.doubleNegative = [])
    (c : Region α) : Bounds.LowerGamma P c = Gamma P c.upper := by
  apply least_congr
  intro X a
  constructor
  · intro step
    obtain ⟨r, inP, head, filter, mustRemain, body⟩ := step
    exact ⟨r, inP, head, filter,
      (remains_iff_of_plain (plain r inP) c.upper).mpr mustRemain.2, body⟩
  · intro step
    obtain ⟨r, inP, head, filter, remains, body⟩ := step
    have mustRemain : Bounds.MustRemain r c := by
      refine ⟨?_, remains.2⟩
      intro b inBody
      rw [plain r inP] at inBody
      cases inBody
    exact ⟨r, inP, head, filter, mustRemain, body⟩

/-- Without `not not`, the upper reduct bound of a region is the least
consequence set of the reduct at the atoms the region makes true. -/
theorem upper_gamma_eq (P : Program α) (plain : ∀ r, r ∈ P → r.doubleNegative = [])
    (c : Region α) : Bounds.UpperGamma P c = Gamma P c.lower := by
  apply least_congr
  intro X a
  constructor
  · intro step
    obtain ⟨r, inP, head, filter, mayRemain, body⟩ := step
    exact ⟨r, inP, head, filter,
      (remains_iff_of_plain (plain r inP) c.lower).mpr mayRemain.2, body⟩
  · intro step
    obtain ⟨r, inP, head, filter, remains, body⟩ := step
    have mayRemain : Bounds.MayRemain r c := by
      refine ⟨?_, remains.2⟩
      intro b inBody
      rw [plain r inP] at inBody
      cases inBody
    exact ⟨r, inP, head, filter, mayRemain, body⟩

/-- **Where a region admits the reduct's least consequence set at its true
atoms, that set is possible.**

Proof outline. Let `J` be the atoms of that set that are possible in the
region. `J` is closed under the rules of the reduct that have a head: such a
rule whose positive atoms are in `J` has its head in the least consequence
set; and its body is not false in the region, because the region admits its
positive atoms and makes no atom under `not` true, so its head is possible.
The least consequence set is therefore within `J`. -/
theorem gamma_sub_possible (P : Program α) (plain : ∀ r, r ∈ P → r.doubleNegative = [])
    {c : Region α} (admitted : Sub (Gamma P c.lower) c.upper) :
    Sub (Gamma P c.lower) (Possible P c) := by
  have closed : Closed (Consequence P c.lower) (Inter (Gamma P c.lower) (Possible P c)) := by
    intro a step
    obtain ⟨r, inP, head, filter, remains, body⟩ := step
    have bodyLeast : Body r (Gamma P c.lower) := fun b inBody => (body b inBody).1
    have bodyPossible : Body r (Possible P c) := fun b inBody => (body b inBody).2
    have usable : ¬ BodyFalse r c := by
      intro bodyFalse
      rcases bodyFalse with ⟨b, inBody, excluded⟩ | ⟨b, inBody, _⟩ | ⟨b, inBody, held⟩
      · exact excluded (admitted b (bodyLeast b inBody))
      · rw [plain r inP] at inBody
        cases inBody
      · exact remains.2 b inBody held
    exact ⟨gamma_closed P c.lower a ⟨r, inP, head, filter, remains, bodyLeast⟩,
      possible_closed P c a ⟨r, inP, head, filter, usable, bodyPossible⟩⟩
  intro a member
  exact (gamma_le closed a member).2

/-! ## The alternating fixpoint -/

/-- **The alternating fixpoint** of a program, as a region. Its true atoms are
the atoms that every set closed under `Gamma P` applied twice holds, and the
atoms it admits are the least consequence set of the reduct at those true
atoms.

For a program with no atom under `not not`, `Gamma P` applied twice is
monotone, so the true atoms are its least fixed point (`alternating_lower_eq`).
The region is then the least one closed under the two reduct bounds
(`reduct_closed_inside_alternating`), and it is the well-founded model
(`model_eq_alternating`). The name is that of Van Gelder (1993,
Definition 5.2), whose paper builds its partial model from the false atoms.

The definition takes every program, and only under that hypothesis is the
region claimed to be the alternating fixpoint. For `a ← not a, not b` with
`b ← not not a, not b`, `Gamma P` applied twice has no fixed point, and the
region makes `a` true and false
(`Examples.WellFounded.three_cycle_gamma_twice_no_fixed_point`,
`Examples.WellFounded.three_cycle_alternating_conflict`). -/
def alternatingFixpoint (P : Program α) : Region α :=
  ⟨Least (Compose (Gamma P) (Gamma P)), Gamma P (Least (Compose (Gamma P) (Gamma P)))⟩

/-- Without `not not`, the true atoms of the alternating fixpoint are the
reduct's least consequence set at the atoms it admits. -/
theorem alternating_lower_eq (P : Program α) (plain : ∀ r, r ∈ P → r.doubleNegative = []) :
    Gamma P (alternatingFixpoint P).upper = (alternatingFixpoint P).lower :=
  have monotone : MonotoneT (Compose (Gamma P) (Gamma P)) :=
    fun sub => gamma_antitone P plain (gamma_antitone P plain sub)
  least_fixed monotone

/-- Without `not not`, the atoms that the alternating fixpoint admits are a
fixed point of `Gamma P` applied twice. -/
theorem alternating_upper_fixed (P : Program α)
    (plain : ∀ r, r ∈ P → r.doubleNegative = []) :
    Gamma P (Gamma P (alternatingFixpoint P).upper) = (alternatingFixpoint P).upper := by
  rw [alternating_lower_eq P plain]
  rfl

/-- **Without `not not`, a region closed under the two reduct bounds is inside
the alternating fixpoint.**

Proof outline. The region admits no more than the reduct's least consequence
set at its true atoms, so by antitonicity that set at the admitted atoms
contains `Gamma P` applied twice to the true atoms; the region holds the
former. Its true atoms are thus closed under the double application, and
contain the least fixed point. Antitonicity once more bounds the admitted
atoms. -/
theorem reduct_closed_inside_alternating (P : Program α)
    (plain : ∀ r, r ∈ P → r.doubleNegative = []) {c : Region α}
    (lowerClosed : Sub (Gamma P c.upper) c.lower) (upperClosed : Sub c.upper (Gamma P c.lower)) :
    Inside c (alternatingFixpoint P) := by
  have closedTwice : Closed (Compose (Gamma P) (Gamma P)) c.lower :=
    sub_trans (gamma_antitone P plain upperClosed) lowerClosed
  have leastWithin : Sub (alternatingFixpoint P).lower c.lower := least_le closedTwice
  exact ⟨leastWithin, sub_trans upperClosed (gamma_antitone P plain leastWithin)⟩

/-- **Without `not not`, the atoms that the alternating fixpoint admits are the
greatest fixed point of `Gamma P` applied twice**: they contain every set that
lies within its own double application, and `alternating_upper_fixed` makes
them a fixed point. The alternating transformation of Van Gelder (1993,
Definition 5.1) acts on the false atoms, the complement of this set. -/
theorem alternating_upper_greatest (P : Program α)
    (plain : ∀ r, r ∈ P → r.doubleNegative = []) {N : Atoms α}
    (within : Sub N (Gamma P (Gamma P N))) : Sub N (alternatingFixpoint P).upper :=
  have inside : Inside ⟨Gamma P N, N⟩ (alternatingFixpoint P) :=
    reduct_closed_inside_alternating P plain (c := ⟨Gamma P N, N⟩) (sub_refl _) within
  inside.2

/-- **Without `not not`, the alternating fixpoint is closed under the
well-founded operator.**

Proof outline. A rule whose body is true in it has positive atoms in the least
fixed point and no atom under `not` among the admitted atoms. It remains in
the reduct at the admitted atoms, whose least consequence set is the least
fixed point (`alternating_lower_eq`), so that set holds the head. The admitted
atoms are the reduct's least consequence set at the true atoms, hence possible
(`gamma_sub_possible`). -/
theorem alternating_closed (P : Program α) (plain : ∀ r, r ∈ P → r.doubleNegative = []) :
    Inside (alternatingFixpoint P) (W P (alternatingFixpoint P)) := by
  have twice : Gamma P (alternatingFixpoint P).upper = (alternatingFixpoint P).lower :=
    alternating_lower_eq P plain
  constructor
  · intro a derived
    obtain ⟨r, inP, head, filter, bodyTrue⟩ := derived
    have remains : Remains r (alternatingFixpoint P).upper :=
      (remains_iff_of_plain (plain r inP) _).mpr bodyTrue.2.2
    have body : Body r (Gamma P (alternatingFixpoint P).upper) := by
      rw [twice]
      exact bodyTrue.1
    have least : Gamma P (alternatingFixpoint P).upper a :=
      gamma_closed P _ a ⟨r, inP, head, filter, remains, body⟩
    rw [twice] at least
    exact least
  · exact gamma_sub_possible P plain (c := alternatingFixpoint P) (sub_refl _)

/-- **The well-founded model is the alternating fixpoint**, for a program with
no atom under `not not` (Van Gelder 1993, Theorem 7.8, for normal programs).

Proof outline. The alternating fixpoint is closed under the well-founded
operator, and the model is the least closed region. The model is closed under
the two reduct bounds, which without `not not` are the reduct's least
consequence sets at its two bounds, and the alternating fixpoint is the least
such region. -/
theorem model_eq_alternating (P : Program α) (plain : ∀ r, r ∈ P → r.doubleNegative = []) :
    model P = alternatingFixpoint P := by
  have alternatingInside : Inside (alternatingFixpoint P) (model P) :=
    model_least P (alternating_closed P plain)
  have reductClosed := reduct_closed_of_closed P (model_closed P)
  rw [lower_gamma_eq P plain, upper_gamma_eq P plain] at reductClosed
  have modelInside : Inside (model P) (alternatingFixpoint P) :=
    reduct_closed_inside_alternating P plain reductClosed.1 reductClosed.2
  exact inside_antisymm modelInside alternatingInside

/-- **The well-founded model is the least fixed point of the narrowing by the
reduct bounds**, for a program with no atom under `not not`: every region that
`Bounds.Narrow P Full` leaves unchanged is inside it. With `model_bounds_fixed`
the two narrowings have the same least fixed point. -/
theorem model_least_bounds_fixed (P : Program α)
    (plain : ∀ r, r ∈ P → r.doubleNegative = []) {c : Region α}
    (fixed : Bounds.Narrow P Full c = c) : Inside c (model P) := by
  have reductClosed := (bounds_narrow_fixed_iff P c).mp fixed
  rw [lower_gamma_eq P plain, upper_gamma_eq P plain] at reductClosed
  rw [model_eq_alternating P plain]
  exact reduct_closed_inside_alternating P plain reductClosed.1 reductClosed.2

end Zetesis.WellFounded

import Zetesis.WellFounded
import Zetesis.PartialInterpretation

/-!
# Fixed points of the well-founded operator

`WellFounded` states the operator `W_P` of VGRS 1991 and the refinement
operator `I ⊔ W_P(I)`. This module ties their fixed points to the reduct.

## Total fixed points

A total interpretation `M` is a fixed point of `W_P` exactly when it is the
least consequence set of its own reduct, `Gamma P M = M`
(`singleton_fixed_iff_gamma`). That set is the least one closed under the
rules of the reduct that have a head. For a normal program it is the least
model of the reduct, and the law is Corollary 5.5 of VGRS 1991. With
`Semantics.stable_iff_gamma` this is the reduct definition of an answer set,
up to the constraints, which the operator does not read: `M` is an answer set
exactly when it is a fixed point and satisfies the constraints of its reduct
(`stable_iff_w_fixed`; with no constraint,
`stable_iff_w_fixed_of_no_constraint`, Theorem 5.4 of the paper). A fixed
point can violate a constraint (`Examples.WellFounded.constrained_fixed`,
`Examples.WellFounded.constrained_not_stable`). For a total region, the fixed
points of the narrowing and of `W_P` are the same
(`narrow_singleton_fixed_iff`). So propagation meets the membership check at a
total interpretation: where the narrowing changes nothing, only the
constraints remain to be checked (`stable_iff_narrow_fixed`).
`total_fixed_iff_stable` says the same of a total `PartialInterpretation`.

## The well-founded model

`model P` is the joint fixed point of `operator P` from the undecided region.
It is the least fixed point of `W_P` (`model_fixed`, `model_least`), which is
how VGRS 1991 define the well-founded partial model (Definitions 3.6 and 3.7).

- Every answer set is in it (`model_contains`; Corollary 5.7), and
  `answer_set_extends_model` says so for partial interpretations.
- Under the premise of the containment law, the joint fixed point of a family
  of refinement operators from the undecided region lies inside it
  (`joint_inside_model`). No iteration is given that reaches that fixed point;
  over finitely many atoms every fair iteration does
  (`Algebra.fair_iteration_reaches_joint_of_atoms`).
- It is consistent, for every program and every type of atoms
  (`model_consistent`). The paper proves this by transfinite induction along
  the iterates (Lemma 3.4). Here it follows from leastness alone
  (`consistent_of_least_fixed`): the model with its conflicts set aside is
  closed under the operator, so the model had none.
- Hence every region that the well-founded narrowing alone reaches from the
  undecided region is consistent (`reached_consistent`, `iterate_consistent`),
  and over finitely many atoms its iterates reach the model
  (`iterate_reaches_model`). This is no claim about a search: another
  operator of a family, or another start, can give a conflict
  (`Examples.WellFounded.forbidden_fact_family_conflict`,
  `Examples.WellFounded.seed_conflict`).
- Some total interpretation in it satisfies every rule that has a head
  (`model_partial_model`; Theorem 3.6). The word *model* rests on these two
  guarantees. A program's constraints are not read: with constraints the
  region is the well-founded model of the rules that have heads.
- A total well-founded model leaves at most one answer set. No other
  interpretation is one (`answer_set_eq_of_model_total`; Corollary 5.6), and
  the model's interpretation is one when it satisfies the constraints of its
  reduct (`stable_of_model_total`). Where it violates one, the program has no
  answer set (`Examples.WellFounded.forbidden_fact_no_answer_set`).

The paper's programs are normal. For a program with an atom under `not not`,
`model P` is the least fixed point of the same operator, and each law above
holds for it; no source read for this module gives that region a name.

## Not proved

The least fixed point of `W_P` is taken as the definition of the well-founded
model. `AlternatingFixpoint` proves a second characterization, by the reduct
alone, for programs with no atom under `not not`. The Rust solver's
correspondence to these statements is not proved.
-/

namespace Zetesis.WellFounded

open Semantics
open FormulaBounds (Inside)
open Algebra hiding Closed

universe u

variable {α : Type u}

/-! ## Regions closed under the operator -/

/-- Every region is inside the undecided region. -/
theorem inside_undecided (c : Region α) : Inside c Bounds.undecided :=
  ⟨fun _ never => never.elim, fun _ _ => trivial⟩

/-- **A region is a fixed point of the narrowing exactly when it already states
what `W_P` concludes from it**: it holds the atoms it derives, and every atom it
admits is possible in it. Such a region is *closed* under the operator. It need
not be a fixed point of `W_P`, which may conclude less than the region states. -/
theorem narrow_fixed_iff (P : Program α) (q : Region α) :
    narrow P q = q ↔ Inside q (W P q) := by
  constructor
  · intro fixed
    constructor
    · intro a derived
      have held : (narrow P q).lower a := Or.inr derived
      rw [fixed] at held
      exact held
    · intro a held
      have narrowed : (narrow P q).upper a := by
        rw [fixed]
        exact held
      exact narrowed.2
  · intro closed
    have states : Inside q (narrow P q) := by
      constructor
      · intro a held
        rcases held with stated | derived
        · exact stated
        · exact closed.1 a derived
      · intro a held
        exact ⟨held, closed.2 a held⟩
    exact inside_antisymm (narrow_extensive P q) states

/-- The regions closed for the family of the well-founded operator alone are
the regions closed under the operator. -/
theorem closed_operator_iff (P : Program α) (q : Region α) :
    Algebra.Closed [operator P] q ↔ Inside q (W P q) := by
  constructor
  · intro closed
    exact (narrow_fixed_iff P q).mp (closed (operator P) (List.mem_singleton.mpr rfl))
  · intro closed s listed
    obtain rfl : s = operator P := List.mem_singleton.mp listed
    exact (narrow_fixed_iff P q).mpr closed

/-! ## Total fixed points -/

/-- In a total region a body is true exactly when its rule remains in the
reduct of the region's interpretation and its positive atoms hold there. -/
theorem body_true_singleton (r : Rule α) (M : Atoms α) :
    BodyTrue r (Region.singleton M) ↔ Remains r M ∧ Body r M :=
  ⟨fun bodyTrue => remains_of_body_true (Region.contains_singleton.mpr rfl) bodyTrue,
   fun reading => ⟨reading.2, reading.1.1, reading.1.2⟩⟩

/-- In a total region a body is not false exactly when it is true: every literal
has a truth value. -/
theorem not_body_false_singleton (r : Rule α) (M : Atoms α) :
    ¬ BodyFalse r (Region.singleton M) ↔ Remains r M ∧ Body r M := by
  constructor
  · intro usable
    have doubleNegative : ∀ a, a ∈ r.doubleNegative → M a := fun a inBody =>
      Classical.byContradiction fun absent => usable (Or.inr (Or.inl ⟨a, inBody, absent⟩))
    have negative : ∀ a, a ∈ r.negative → ¬ M a := fun a inBody held =>
      usable (Or.inr (Or.inr ⟨a, inBody, held⟩))
    have positive : Body r M := fun a inBody =>
      Classical.byContradiction fun absent => usable (Or.inl ⟨a, inBody, absent⟩)
    exact ⟨⟨doubleNegative, negative⟩, positive⟩
  · intro reading
    exact not_body_false_of_remains (Region.contains_singleton.mpr rfl) reading.1 reading.2

/-- The possible atoms of a total region lie in the least consequence set of
the reduct of its interpretation: that set is closed in the region, because a
rule whose body is not false there remains in the reduct. -/
theorem possible_singleton_sub_gamma (P : Program α) (M : Atoms α) :
    Sub (Possible P (Region.singleton M)) (Gamma P M) := by
  have closed : Closed (PossibleConsequence P (Region.singleton M)) (Gamma P M) := by
    intro a step
    obtain ⟨r, inP, head, filter, usable, body⟩ := step
    have reading : Remains r M ∧ Body r M := (not_body_false_singleton r M).mp usable
    exact gamma_closed P M a ⟨r, inP, head, filter, reading.1, body⟩
  exact possible_least closed

/-- **A total region is closed under the operator exactly when its
interpretation is the least consequence set of its own reduct.**

Proof outline. Let the region be closed. A rule of the reduct of `M` that has
a head and whose positive atoms hold has a body true in the region, so the
region derives its head and, being closed, holds it: `M` is closed under the
rules of its reduct that have a head, and the least consequence set of the
reduct is within `M`. `M` is within the possible atoms because the region is
closed, and those are within that set (`possible_singleton_sub_gamma`). The
converse is the soundness of `W_P`. -/
theorem singleton_closed_iff_gamma (P : Program α) (M : Atoms α) :
    Inside (Region.singleton M) (W P (Region.singleton M)) ↔ Gamma P M = M := by
  constructor
  · intro closed
    have derivedHeld : Sub (Derived P (Region.singleton M)) M := closed.1
    have allPossible : Sub M (Possible P (Region.singleton M)) := closed.2
    have closedM : Closed (Consequence P M) M := by
      intro a step
      obtain ⟨r, inP, head, filter, remains, body⟩ := step
      have bodyTrue : BodyTrue r (Region.singleton M) :=
        (body_true_singleton r M).mpr ⟨remains, body⟩
      exact derivedHeld a ⟨r, inP, head, filter, bodyTrue⟩
    have leastWithin : Sub (Gamma P M) M := gamma_le closedM
    have withinLeast : Sub M (Gamma P M) :=
      sub_trans allPossible (possible_singleton_sub_gamma P M)
    exact sub_antisymm leastWithin withinLeast
  · intro fixed
    have inside : (Region.singleton M).Contains M := Region.contains_singleton.mpr rfl
    exact ⟨derived_sub_of_gamma_fixed inside fixed, sub_possible_of_gamma_fixed inside fixed⟩

/-- **A total interpretation is a fixed point of `W_P` exactly when it is the
least consequence set of its own reduct**, `Gamma P M = M`: the least set
closed under the rules of the reduct that have a head. For a normal program
that set is the least model of the reduct, and the law is Corollary 5.5 of
VGRS 1991. A constraint is not read: a fixed point can violate one, and is
then no answer set (`Examples.WellFounded.constrained_fixed`,
`Examples.WellFounded.constrained_not_stable`).

Proof outline. A fixed point is closed, so `singleton_closed_iff_gamma` gives
one direction. Conversely let `M` be the least consequence set of its reduct.
The region is closed. Each atom of `M` is the head of a rule of the reduct
whose positive atoms hold in `M`, so the region derives it. Each possible atom
is in the least consequence set of the reduct, which is `M`. -/
theorem singleton_fixed_iff_gamma (P : Program α) (M : Atoms α) :
    W P (Region.singleton M) = Region.singleton M ↔ Gamma P M = M := by
  constructor
  · intro fixed
    have closed : Inside (Region.singleton M) (W P (Region.singleton M)) := by
      rw [fixed]
      exact inside_refl _
    exact (singleton_closed_iff_gamma P M).mp closed
  · intro fixed
    have closed : Inside (Region.singleton M) (W P (Region.singleton M)) :=
      (singleton_closed_iff_gamma P M).mpr fixed
    have allDerived : Sub M (Derived P (Region.singleton M)) := by
      intro a member
      have unfolded : Consequence P M (Gamma P M) = Gamma P M :=
        least_fixed (consequence_mono P M)
      rw [fixed] at unfolded
      have step : Consequence P M M a := by
        rw [unfolded]
        exact member
      obtain ⟨r, inP, head, filter, remains, body⟩ := step
      exact ⟨r, inP, head, filter, (body_true_singleton r M).mpr ⟨remains, body⟩⟩
    have possibleWithin : Sub (Possible P (Region.singleton M)) M := by
      have withinLeast : Sub (Possible P (Region.singleton M)) (Gamma P M) :=
        possible_singleton_sub_gamma P M
      rw [fixed] at withinLeast
      exact withinLeast
    exact inside_antisymm ⟨allDerived, possibleWithin⟩ closed

/-- For a total region, the fixed points of the narrowing are the fixed points
of `W_P`: both are the interpretations that are the least consequence sets of
their own reducts. -/
theorem narrow_singleton_fixed_iff (P : Program α) (M : Atoms α) :
    narrow P (Region.singleton M) = Region.singleton M ↔
      W P (Region.singleton M) = Region.singleton M :=
  ((narrow_fixed_iff P (Region.singleton M)).trans (singleton_closed_iff_gamma P M)).trans
    (singleton_fixed_iff_gamma P M).symm

/-- **An interpretation is an answer set exactly when it is a total fixed point
of `W_P` and satisfies the constraints of its reduct.** The answer set is the
library's reduct definition `Semantics.Stable`; `stable_iff_gamma` reads it as
the least consequence set of the reduct with the constraints, and
`singleton_fixed_iff_gamma` reads that set as the fixed point. The operator
does not read constraints, so their condition stays. -/
theorem stable_iff_w_fixed (P : Program α) (M : Atoms α) :
    Stable P M ↔
      W P (Region.singleton M) = Region.singleton M ∧ ConstraintsOK P M M := by
  constructor
  · intro stable
    have closure : Gamma P M = M ∧ ConstraintsOK P M M := (stable_iff_gamma P M).mp stable
    exact ⟨(singleton_fixed_iff_gamma P M).mpr closure.1, closure.2⟩
  · intro fixed
    exact (stable_iff_gamma P M).mpr ⟨(singleton_fixed_iff_gamma P M).mp fixed.1, fixed.2⟩

/-- **For a program with no constraint, the answer sets are the total fixed
points of `W_P`** (VGRS 1991, Theorem 5.4, for normal programs). -/
theorem stable_iff_w_fixed_of_no_constraint (P : Program α)
    (headed : ∀ r, r ∈ P → r.head ≠ none) (M : Atoms α) :
    Stable P M ↔ W P (Region.singleton M) = Region.singleton M := by
  have constraints : ConstraintsOK P M M :=
    fun r inP noHead => absurd noHead (headed r inP)
  constructor
  · intro stable
    exact ((stable_iff_w_fixed P M).mp stable).1
  · intro fixed
    exact (stable_iff_w_fixed P M).mpr ⟨fixed, constraints⟩

/-- **An interpretation is an answer set exactly when the well-founded
narrowing leaves its total region unchanged and it satisfies the constraints of
its reduct.** At a total region the operator of the search and the membership
check meet: where the narrowing changes nothing, only the constraints remain to
be checked. This is `stable_iff_w_fixed` with `narrow_singleton_fixed_iff`. -/
theorem stable_iff_narrow_fixed (P : Program α) (M : Atoms α) :
    Stable P M ↔
      narrow P (Region.singleton M) = Region.singleton M ∧ ConstraintsOK P M M := by
  constructor
  · intro stable
    have fixed := (stable_iff_w_fixed P M).mp stable
    exact ⟨(narrow_singleton_fixed_iff P M).mpr fixed.1, fixed.2⟩
  · intro fixed
    exact (stable_iff_w_fixed P M).mpr ⟨(narrow_singleton_fixed_iff P M).mp fixed.1, fixed.2⟩

/-- **The true atoms of a total partial interpretation are an answer set
exactly when the well-founded narrowing leaves it unchanged and it satisfies
the constraints of its reduct.** A total partial interpretation is the total
region of its true atoms, so this is `stable_iff_narrow_fixed`. -/
theorem total_fixed_iff_stable (P : Program α) (I : PartialInterpretation α)
    (total : I.Total) :
    Stable P I.toRegion.lower ↔
      narrow P I.toRegion = I.toRegion ∧
        ConstraintsOK P I.toRegion.lower I.toRegion.lower := by
  have decided : ∀ a, I.toRegion.upper a ↔ I.toRegion.lower a := by
    intro a
    show I.value a ≠ some false ↔ I.value a = some true
    cases value : I.value a with
    | none => exact absurd value (total a)
    | some b => cases b <;> simp
  have totalRegion : I.toRegion = Region.singleton I.toRegion.lower :=
    inside_antisymm ⟨fun _ held => held, fun a held => (decided a).mp held⟩
      ⟨fun _ held => held, fun a held => (decided a).mpr held⟩
  have reading := stable_iff_narrow_fixed P I.toRegion.lower
  rw [← totalRegion] at reading
  exact reading

/-! ## The well-founded model -/

/-- **The well-founded model** of a program: the least region closed under the
well-founded operator, taken from the undecided region. It is the least fixed
point of `W_P` (`model_fixed`, `model_least`), the well-founded partial model
of VGRS 1991 (Definitions 3.6 and 3.7). It is a region; `model_consistent` makes
it a partial interpretation. The program's constraints are not read. -/
def model (P : Program α) : Region α :=
  joint [operator P] Bounds.undecided

/-- The well-founded model is closed under the operator. -/
theorem model_closed (P : Program α) : Inside (model P) (W P (model P)) :=
  (closed_operator_iff P (model P)).mp (joint_closed [operator P] Bounds.undecided)

/-- **The well-founded model is the least closed region**: every region closed
under the operator is inside it. In particular every fixed point of `W_P`
states at least what the model states. -/
theorem model_least (P : Program α) {q : Region α} (closed : Inside q (W P q)) :
    Inside q (model P) :=
  joint_least ((closed_operator_iff P q).mpr closed) (inside_undecided q)

/-- **The well-founded model is a fixed point of `W_P`.**

Proof outline. The model is closed: it states what `W_P` concludes from it.
`W_P` is monotone, so the image of the model is closed too. The model is the
least closed region, so the image states what the model states. The two
regions state the same. -/
theorem model_fixed (P : Program α) : W P (model P) = model P := by
  have closed : Inside (model P) (W P (model P)) := model_closed P
  have imageClosed : Inside (W P (model P)) (W P (W P (model P))) := w_monotone P closed
  have imageInside : Inside (W P (model P)) (model P) := model_least P imageClosed
  exact inside_antisymm imageInside closed

/-- **Every answer set is in the well-founded model** (VGRS 1991,
Corollary 5.7): an atom that the model makes true is in every answer set, and
an atom that it makes false is in none. This is `joint_sound` for the
well-founded operator. -/
theorem model_contains (P : Program α) {M : Atoms α} (stable : Stable P M) :
    (model P).Contains M :=
  have undecided : (Bounds.undecided : Region α).Contains M :=
    ⟨fun _ never => never.elim, fun _ _ => trivial⟩
  joint_sound [operator P] undecided stable

/-- **Under the premise of the containment law, a family's joint fixed point
from the undecided region lies inside the well-founded model**: it states at
least what the model states. This is `containment` at the undecided region.
Its premise is that every region that the family leaves unchanged, consistent
or not, is a fixed point of the well-founded narrowing, `narrow P`. That is
what the propagation steps of a solver would have to be shown to meet. It is
not shown here for the Rust solver.

The conclusion compares two regions. It gives no iteration that reaches the
joint fixed point, which is defined as the meet of the regions closed under
the family and not by iteration. Over finitely many atoms every fair iteration
reaches it (`Algebra.fair_iteration_reaches_joint_of_atoms`). -/
theorem joint_inside_model (P : Program α) {C : Family α}
    {family : List (RefinementOperator C)}
    (fixed : ∀ q, Algebra.Closed family q → narrow P q = q) :
    Inside (joint family Bounds.undecided) (model P) :=
  containment P fixed Bounds.undecided

/-- **The least fixed point of `W_P` is consistent**: it makes no atom both
true and false. VGRS 1991 prove this along the iterates, by transfinite
induction (Lemma 3.4). This proof uses leastness only, so it holds for every
program and every type of atoms.

Proof outline. Let `q` be the least fixed point, and let `h` be `q` with its
conflicts set aside: an atom is true in `h` when `q` makes it true and not
false, and false in `h` when `q` makes it false and not true. `q` is inside
`h`.

1. Every atom true in `q` is possible in `h`. Take the region `p` whose true
   atoms are those true in `q` and possible in `h`, with the false atoms of
   `q`. `p` is closed: a rule whose body is true in `p` has a body true in `q`,
   so `q` holds its head; its body is not false in `h` and its positive atoms
   are possible in `h`, so its head is possible in `h`. And `p` admits what `q`
   admits, which is possible in `q`, hence in `p`, which states less. `q` is
   the least closed region, so its true atoms are true in `p`.
2. `h` is closed. A rule whose body is true in `h` has a body true in `q`, so
   `q` holds its head; and its body is not false in `q`, with positive atoms
   possible in `q`, so its head is possible in `q` and `q` does not make it
   false. An atom that `h` does not make false is true in `q` or not false in
   `q`; step 1 covers the first case and antitonicity the second.
3. `q` is the least closed region, so its true atoms are true in `h`: none of
   them is false in `q`. -/
theorem consistent_of_least_fixed {P : Program α} {q : Region α} (fixed : W P q = q)
    (least : ∀ p : Region α, Inside p (W P p) → Inside p q) : q.Consistent := by
  have trueOfDerived : ∀ a, Derived P q a → q.lower a := by
    intro a derived
    have image : (W P q).lower a := derived
    rw [fixed] at image
    exact image
  have possibleOfUpper : ∀ a, q.upper a → Possible P q a := by
    intro a held
    have image : (W P q).upper a := by
      rw [fixed]
      exact held
    exact image
  have upperOfPossible : ∀ a, Possible P q a → q.upper a := by
    intro a possible
    have image : (W P q).upper a := possible
    rw [fixed] at image
    exact image
  let h : Region α := ⟨Inter q.lower q.upper, Union q.lower q.upper⟩
  have insideH : Inside q h := ⟨fun _ both => both.1, fun _ held => Or.inr held⟩
  have truePossibleInH : Sub q.lower (Possible P h) := by
    let p : Region α := ⟨Inter q.lower (Possible P h), q.upper⟩
    have insideP : Inside q p := ⟨fun _ both => both.1, fun _ held => held⟩
    have closedP : Inside p (W P p) := by
      constructor
      · intro a derived
        have heldInQ : q.lower a := trueOfDerived a (derived_mono P insideP a derived)
        obtain ⟨r, inP, head, filter, bodyTrue⟩ := derived
        have usable : ¬ BodyFalse r h := by
          intro bodyFalse
          rcases bodyFalse with ⟨b, inBody, excluded⟩ | ⟨b, inBody, excluded⟩ | ⟨b, inBody, held⟩
          · exact excluded (Or.inl (bodyTrue.1 b inBody).1)
          · exact excluded (Or.inl (bodyTrue.2.1 b inBody).1)
          · exact bodyTrue.2.2 b inBody held.2
        have body : Body r (Possible P h) := fun b inBody => (bodyTrue.1 b inBody).2
        exact ⟨heldInQ, possible_closed P h a ⟨r, inP, head, filter, usable, body⟩⟩
      · intro a held
        exact possible_antitone P insideP a (possibleOfUpper a held)
    intro a held
    exact ((least p closedP).1 a held).2
  have closedH : Inside h (W P h) := by
    constructor
    · intro a derived
      have heldInQ : q.lower a := trueOfDerived a (derived_mono P insideH a derived)
      obtain ⟨r, inP, head, filter, bodyTrue⟩ := derived
      have usable : ¬ BodyFalse r q := by
        intro bodyFalse
        rcases bodyFalse with ⟨b, inBody, excluded⟩ | ⟨b, inBody, excluded⟩ | ⟨b, inBody, held⟩
        · exact excluded (bodyTrue.1 b inBody).2
        · exact excluded (bodyTrue.2.1 b inBody).2
        · exact bodyTrue.2.2 b inBody (Or.inl held)
      have body : Body r (Possible P q) :=
        fun b inBody => possibleOfUpper b (bodyTrue.1 b inBody).2
      have possible : Possible P q a :=
        possible_closed P q a ⟨r, inP, head, filter, usable, body⟩
      exact ⟨heldInQ, upperOfPossible a possible⟩
    · intro a held
      rcases held with heldInQ | notFalseInQ
      · exact truePossibleInH a heldInQ
      · exact possible_antitone P insideH a (possibleOfUpper a notFalseInQ)
  intro a held
  exact ((least h closedH).1 a held).2

/-- **The well-founded model is consistent**, for every program: it is the
least fixed point of `W_P` (`consistent_of_least_fixed`). -/
theorem model_consistent (P : Program α) : (model P).Consistent :=
  consistent_of_least_fixed (model_fixed P) fun _ closed => model_least P closed

/-- A region that states no more than the well-founded model is consistent. -/
theorem consistent_of_model_inside (P : Program α) {r : Region α}
    (inside : Inside (model P) r) : r.Consistent :=
  fun a held => inside.2 a (model_consistent P a (inside.1 a held))

/-- **Every region that the well-founded narrowing alone reaches from the
undecided region is consistent.** An iteration never passes a closed region
(`Reaches.below_closed`), so the model is inside each region reached, and the
model is consistent.

The family here holds this one operator, and the start is the undecided
region. The theorem says nothing of a family with other operators, or of
another start. For `a. :- a.` each region that this operator reaches is
consistent, and the program has no answer set
(`Examples.WellFounded.forbidden_fact_no_answer_set`). In one family with the
algebra's operators for the program's formulas, the joint fixed point from the
undecided region is not consistent
(`Examples.WellFounded.forbidden_fact_family_conflict`): a conflict with no
choice made. From another start the operator itself can give a conflict: for
`b :- a.` it does so from the region that makes `a` true
(`Examples.WellFounded.seed_conflict`). -/
theorem reached_consistent (P : Program α) {r : Region α}
    (reach : Reaches [operator P] Bounds.undecided r) : r.Consistent :=
  consistent_of_model_inside P
    (reach.below_closed (joint_closed [operator P] Bounds.undecided)
      (inside_undecided (model P)))

/-- **The iterates of the operator from the undecided region are consistent.** -/
theorem iterate_consistent (P : Program α) (n : Nat) :
    (iterate (fun _ => operator P) Bounds.undecided n).Consistent :=
  reached_consistent P
    (iterate_reaches (fun _ => List.mem_singleton.mpr rfl) Bounds.undecided n)

/-- **Over finitely many atoms the iterates reach the well-founded model.**
This is `fair_iteration_reaches_joint_of_atoms` for the schedule that applies
the one operator at every step. -/
theorem iterate_reaches_model (P : Program α) (atoms : List α) (every : ∀ a, a ∈ atoms) :
    ∃ K, ∀ k, K ≤ k → iterate (fun _ => operator P) Bounds.undecided k = model P :=
  have fair : Fair [operator P] (fun _ => operator P) :=
    ⟨fun _ => List.mem_singleton.mpr rfl,
     fun _ listed n => ⟨n, Nat.le_refl n, (List.mem_singleton.mp listed).symm⟩⟩
  fair_iteration_reaches_joint_of_atoms atoms every fair Bounds.undecided

/-- **Some total interpretation in the well-founded model satisfies every rule
that has a head.** For a normal program this is Theorem 3.6 of VGRS 1991 with
Definition 2.6: the well-founded partial model is a partial model. A
constraint is not read, so the claim is for the rules that have a head only.

Proof outline. The interpretation is the set of atoms that the model does not
make false. A rule whose body holds there has a body that is not false in the
model and positive atoms possible in it, so its head is possible in the model,
hence not false. -/
theorem model_partial_model (P : Program α) :
    ∃ M, (model P).Contains M ∧ Closed (Consequence P M) M := by
  have contained : (model P).Contains (model P).upper :=
    ⟨model_consistent P, sub_refl (model P).upper⟩
  have closed : Closed (Consequence P (model P).upper) (model P).upper := by
    intro a step
    obtain ⟨r, inP, head, filter, remains, body⟩ := step
    have usable : ¬ BodyFalse r (model P) :=
      not_body_false_of_remains contained remains body
    have bodyPossible : Body r (Possible P (model P)) :=
      fun b inBody => (model_closed P).2 b (body b inBody)
    have image : (W P (model P)).upper a :=
      possible_closed P (model P) a ⟨r, inP, head, filter, usable, bodyPossible⟩
    rw [model_fixed P] at image
    exact image
  exact ⟨(model P).upper, contained, closed⟩

/-- **When the well-founded model is total, no other interpretation is an
answer set** (VGRS 1991, Corollary 5.6). The program then has at most one
answer set; `stable_of_model_total` says when it has one. -/
theorem answer_set_eq_of_model_total (P : Program α) {M N : Atoms α}
    (total : model P = Region.singleton M) (stable : Stable P N) : N = M := by
  have contained : (model P).Contains N := model_contains P stable
  rw [total] at contained
  exact Region.contains_singleton.mp contained

/-- **A total well-founded model that satisfies the constraints of its reduct
is an answer set**: it is a total fixed point of `W_P`. By
`answer_set_eq_of_model_total` it is the only one. The premise on the
constraints cannot be dropped: a total model that violates one leaves the
program with no answer set
(`Examples.WellFounded.forbidden_fact_no_answer_set`). -/
theorem stable_of_model_total (P : Program α) {M : Atoms α}
    (total : model P = Region.singleton M) (constraints : ConstraintsOK P M M) :
    Stable P M := by
  have fixed : W P (Region.singleton M) = Region.singleton M := by
    rw [← total]
    exact model_fixed P
  exact (stable_iff_w_fixed P M).mpr ⟨fixed, constraints⟩

/-- **Every answer set, read as a total partial interpretation, extends the
well-founded model**, read as the partial interpretation of its region. The
model's region is consistent, so it is the region of that partial
interpretation, and `toRegion_contains_iff` turns containment into
extension. -/
theorem answer_set_extends_model (P : Program α) {M : Atoms α} (stable : Stable P M) :
    (PartialInterpretation.ofInterpretation M).Extends
      (PartialInterpretation.ofRegion (model P)) := by
  have sameRegion : (PartialInterpretation.ofRegion (model P)).toRegion = model P :=
    PartialInterpretation.toRegion_ofRegion (model_consistent P)
  have contained : (PartialInterpretation.ofRegion (model P)).toRegion.Contains M := by
    rw [sameRegion]
    exact model_contains P stable
  exact (PartialInterpretation.toRegion_contains_iff _ M).mp contained

end Zetesis.WellFounded

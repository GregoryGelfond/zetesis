import Zetesis.AlternatingFixpoint
import Zetesis.PossibleFoundednessOperator
import Zetesis.Examples
import Zetesis.Examples.Choices

/-!
# The well-founded operator on small programs

Proved propositions on programs of one to three rules and on theories of one
and two formulas. Each one shows that a definition or a law of `WellFounded`,
`WellFoundedModel`, `AlternatingFixpoint` and `PossibleFoundednessOperator`
says something: it would fail for a weaker statement or for another
definition.

- `b :- a.` with `a` made true. No rule derives `a`, so `a` is not possible and
  the operator finds the conflict. A reading that took the true atoms as seeds
  would keep `a` possible, and it would not be monotone. In one family with
  the algebra's operators for the program's formulas, the joint fixed point
  from the same region is not consistent either.
- `b. a :- b.` with `a` made true. `W_P` derives `b` only and does not make
  `a` true: alone it is not extensive. The narrowing keeps `a` and adds `b`.
- `a :- not b. b :- not a.` The well-founded model decides nothing: the model
  is partial. `{a}` is a total fixed point, and the interpretation with both
  atoms is not one.
- `a :- b. b :- a.` The two atoms form an unfounded set. The well-founded model
  makes both false; it is total, and the empty interpretation is the one answer
  set.
- `a :- not b. b :- not a. :- b.` `{b}` is a total fixed point and not an
  answer set: the operator does not read the constraint.
- `a. :- a.` The well-founded model is total, with `a` true, and the program
  has no answer set: a total model gives at most one. In one family with the
  algebra's operators for the program's formulas, the joint fixed point from
  the undecided region is not consistent: a conflict with no choice made,
  which the well-founded operator alone does not give.
- `a ← not not a`, the normalized choice `{a}`. The atom stays possible and is
  not derived: the model decides nothing. For this program the alternating
  fixpoint is another region: with `not not` it need not be the well-founded
  model.
- `a :- not a, not b. b :- not not a, not b.` `Gamma` takes the empty
  interpretation to `{a}`, `{a}` to `{b}`, and `{b}` and `{a, b}` to the
  empty interpretation, so applied twice it has no fixed point. The definition
  of the alternating fixpoint then gives a region that makes `a` true and
  false.
- `a.` The model makes the fact true, and consistency then keeps it not false.
- `b :- not a, not not a.` in the undecided region. Its body is not false, so
  the rule passes the test `Bounds.MayRemain`, and it remains in the reduct of
  no interpretation: the test is an upper bound and gives no witness.
- `a → b`, `b → a` as a theory of formulas, with its two producers. No atom is
  possibly founded in any region, so from the undecided region the operator
  of the possibly founded atoms makes both false, alone and in one family
  with the readings.
- `a` as a theory of one formula. With its fact as the producer, the atom is
  possibly founded wherever the region admits it. With no producer listed it
  is not possibly founded in the undecided region, though `{a}` is an answer
  set: the law that keeps the answer sets needs the producers to cover the
  theory's roots.
- `b ∨ ¬b`, `¬b → a` as a theory: the choice `{b}` and the rule `a :- not b.`
  The listed atomic choice founds `b` wherever the region admits `b`, and
  with no choice listed `b` is not possibly founded in any region. With `b`
  made true the region marks the body `¬b` false, and `a` is not possibly
  founded; in the undecided region the body is not marked, and `a` is. So
  from the region that makes `b` true the operator makes `a` false.

These are examples of the mathematical operator. They state nothing about the
Rust solver.
-/

namespace Zetesis.Examples.WellFounded

open Semantics
open FormulaBounds (Inside)
open Algebra (inside_antisymm)
open Zetesis.WellFounded
open Choices (Atom)

/-- No body is false in the undecided region: it makes no atom true and no atom
false. -/
theorem not_body_false_undecided {α : Type} (r : Rule α) :
    ¬ BodyFalse r Bounds.undecided := by
  intro bodyFalse
  rcases bodyFalse with ⟨_, _, excluded⟩ | ⟨_, _, excluded⟩ | ⟨_, _, held⟩
  · exact excluded trivial
  · exact excluded trivial
  · exact held

/-! ## A true atom is not a seed -/

/-- The program `b :- a.` -/
def seedProgram : Program Atom :=
  [⟨some .b, [.a], [], [], True⟩]

/-- The region that makes `a` true and decides nothing else. -/
def aTrue : Region Atom :=
  ⟨fun atom => atom = .a, fun _ => True⟩

/-- The empty set is closed for `b :- a.` in every region: the rule derives
nothing from it. -/
theorem seed_empty_closed (c : Region Atom) :
    Closed (PossibleConsequence seedProgram c) Empty := by
  intro atom step
  obtain ⟨r, inP, head, filter, usable, body⟩ := step
  obtain rfl : r = ⟨some .b, [.a], [], [], True⟩ := List.mem_singleton.mp inP
  exact body .a (List.mem_singleton.mpr rfl)

/-- **A true atom is not a seed.** With `a` made true, no atom of `b :- a.` is
possible, `a` included: no rule derives `a`. -/
theorem seed_nothing_possible (atom : Atom) : ¬ Possible seedProgram aTrue atom :=
  possible_least (seed_empty_closed aTrue) atom

/-- **With `a` made true, the narrowing of the region is not consistent**: the
operator finds the true atom that nothing supports. A region that is not
consistent holds no interpretation (`Region.contains_none_of_not_consistent`),
and so no answer set.

Proof outline. The narrowing keeps `a` true, and it admits only possible
atoms; `a` is not possible (`seed_nothing_possible`). -/
theorem seed_conflict : ¬ (narrow seedProgram aTrue).Consistent := by
  intro consistent
  have stated : (narrow seedProgram aTrue).lower .a := Or.inl rfl
  have admitted : aTrue.upper .a ∧ Possible seedProgram aTrue .a := consistent .a stated
  exact seed_nothing_possible .a admitted.2

/-- The rule itself still derives: with `a` true, `b` is a derived atom. -/
theorem seed_derives_b : Derived seedProgram aTrue .b :=
  ⟨⟨some .b, [.a], [], [], True⟩, List.mem_singleton.mpr rfl, rfl, trivial,
    by simp [BodyTrue, aTrue]⟩

/-- The seeded reading of the possible atoms, which the library does not use:
the least closed set that also holds the atoms the region makes true. -/
def seededPossible (c : Region Atom) : Atoms Atom :=
  Least (fun Y => Union c.lower (PossibleConsequence seedProgram c Y))

/-- **The seeded reading is not monotone.** In the undecided region it leaves no
atom of `b :- a.` possible. With `a` made true it holds `a` possible again: the
more precise region concludes less. -/
theorem seeded_not_antitone :
    ¬ ∀ c' c : Region Atom, Inside c' c → Sub (seededPossible c') (seededPossible c) := by
  intro antitone
  have seeded : seededPossible aTrue .a := fun _ closed => closed .a (Or.inl rfl)
  have emptyClosed :
      Closed (fun Y => Union (Bounds.undecided : Region Atom).lower
        (PossibleConsequence seedProgram Bounds.undecided Y)) Empty := by
    intro atom step
    rcases step with never | derived
    · exact never
    · exact seed_empty_closed Bounds.undecided atom derived
  have possibleUndecided : seededPossible Bounds.undecided .a :=
    antitone aTrue Bounds.undecided (inside_undecided aTrue) .a seeded
  exact possibleUndecided Empty emptyClosed

/-- **In one family with the algebra's two operators, the joint fixed point
from `a` made true is not consistent.** The family is the algebra's two
operators for the Ferraris translation of `b :- a.` and the well-founded
operator for the same answer sets. It lists that operator, so by the
containment law its joint fixed point is inside the operator's own joint fixed
point (`joint_inside_of_listed`), and that one is inside the narrowing. The
narrowing is not consistent (`seed_conflict`), so no region inside it is. -/
theorem seed_family_conflict (R : Ferraris.Theory Atom) :
    ¬ (Algebra.joint
        [Algebra.original (NormalFerraris.translate seedProgram) R,
          Algebra.restriction (NormalFerraris.translate seedProgram) R,
          translated seedProgram R] aTrue).Consistent := by
  intro consistent
  have insideOperator :=
    joint_inside_of_listed seedProgram
      (family := [Algebra.original (NormalFerraris.translate seedProgram) R,
        Algebra.restriction (NormalFerraris.translate seedProgram) R,
        translated seedProgram R])
      (s := translated seedProgram R)
      (List.mem_cons_of_mem _ (List.mem_cons_of_mem _ (List.mem_singleton.mpr rfl))) rfl aTrue
  have closed :
      narrow seedProgram (Algebra.joint [operator seedProgram] aTrue) =
        Algebra.joint [operator seedProgram] aTrue :=
    Algebra.joint_closed [operator seedProgram] aTrue (operator seedProgram)
      (List.mem_singleton.mpr rfl)
  have insideNarrow :
      Inside (Algebra.joint [operator seedProgram] aTrue) (narrow seedProgram aTrue) := by
    rw [← closed]
    exact narrow_monotone seedProgram (Algebra.joint_extensive [operator seedProgram] aTrue)
  have inside := Algebra.inside_trans insideOperator insideNarrow
  have narrowConsistent : (narrow seedProgram aTrue).Consistent :=
    fun atom held => inside.2 atom (consistent atom (inside.1 atom held))
  exact seed_conflict narrowConsistent

/-! ## The narrowing keeps what a region states -/

/-- The program `b. a :- b.` -/
def chainProgram : Program Atom :=
  [⟨some .b, [], [], [], True⟩, ⟨some .a, [.b], [], [], True⟩]

/-- **`W_P` alone is not extensive.** With `a` made true and `b` undecided,
`W_P` derives `b` only: the body of `a :- b.` is not yet true in the region.
Its image does not make `a` true, so it does not keep what the region
states. -/
theorem chain_w_not_extensive : ¬ Inside (W chainProgram aTrue) aTrue := by
  intro inside
  have derived : Derived chainProgram aTrue .a := inside.1 .a rfl
  obtain ⟨r, inP, head, filter, bodyTrue⟩ := derived
  rcases List.mem_cons.mp inP with rfl | inRest
  · cases head
  · obtain rfl : r = ⟨some .a, [.b], [], [], True⟩ := List.mem_singleton.mp inRest
    have heldB : aTrue.lower .b := bodyTrue.1 .b (List.mem_singleton.mpr rfl)
    cases heldB

/-- The narrowing joins what `W_P` concludes to the region: it keeps `a`, as
`narrow_extensive` requires, and adds `b`. -/
theorem chain_narrow_both_true (atom : Atom) : (narrow chainProgram aTrue).lower atom := by
  cases atom
  · exact Or.inl rfl
  · exact Or.inr ⟨⟨some .b, [], [], [], True⟩, List.mem_cons.mpr (Or.inl rfl), rfl, trivial,
      by simp [BodyTrue]⟩

/-! ## A partial well-founded model -/

/-- **The well-founded model of `a :- not b. b :- not a.` decides nothing.**
The undecided region is closed: neither body is true in it, and each rule keeps
its head possible. The program has the answer sets `{a}` and `{b}`, so no atom
is in both or in neither. -/
theorem choices_model_undecided : model Choices.program = Bounds.undecided := by
  have closed : Inside Bounds.undecided (W Choices.program Bounds.undecided) := by
    constructor
    · intro atom derived
      obtain ⟨r, inP, head, filter, bodyTrue⟩ := derived
      rcases List.mem_cons.mp inP with rfl | inRest
      · exact False.elim (bodyTrue.2.2 .b (List.mem_singleton.mpr rfl) trivial)
      · obtain rfl : r = ⟨some .b, [], [], [.a], True⟩ := List.mem_singleton.mp inRest
        exact False.elim (bodyTrue.2.2 .a (List.mem_singleton.mpr rfl) trivial)
    · intro atom _
      cases atom
      · exact possible_closed Choices.program Bounds.undecided .a
          ⟨⟨some .a, [], [], [.b], True⟩, List.mem_cons.mpr (Or.inl rfl), rfl, trivial,
            not_body_false_undecided _, by simp [Body]⟩
      · exact possible_closed Choices.program Bounds.undecided .b
          ⟨⟨some .b, [], [], [.a], True⟩,
            List.mem_cons.mpr (Or.inr (List.mem_singleton.mpr rfl)), rfl, trivial,
            not_body_false_undecided _, by simp [Body]⟩
  exact inside_antisymm (inside_undecided _) (model_least Choices.program closed)

/-- `{a}` is a total fixed point of `W_P`: it is the least consequence set of
its own reduct, which `Choices.candidate_closure` computes. -/
theorem choices_candidate_fixed :
    W Choices.program (Region.singleton Choices.candidate) =
      Region.singleton Choices.candidate :=
  (singleton_fixed_iff_gamma Choices.program Choices.candidate).mpr Choices.candidate_closure

/-- The interpretation with both atoms is not a fixed point of `W_P`: its
reduct has no rule left, so the least consequence set of the reduct is
empty. -/
theorem choices_full_not_fixed :
    W Choices.program (Region.singleton Full) ≠ Region.singleton Full := by
  intro fixed
  have gammaFixed : Gamma Choices.program Full = Full :=
    (singleton_fixed_iff_gamma Choices.program Full).mp fixed
  have emptyClosed : Closed (Consequence Choices.program Full) Empty := by
    intro atom step
    obtain ⟨r, inP, head, filter, remains, body⟩ := step
    rcases List.mem_cons.mp inP with rfl | inRest
    · exact remains.2 .b (List.mem_singleton.mpr rfl) trivial
    · obtain rfl : r = ⟨some .b, [], [], [.a], True⟩ := List.mem_singleton.mp inRest
      exact remains.2 .a (List.mem_singleton.mpr rfl) trivial
  have inLeast : Gamma Choices.program Full .a := by
    rw [gammaFixed]
    exact True.intro
  exact gamma_le emptyClosed .a inLeast

/-! ## A positive loop -/

/-- The program `a :- b. b :- a.` -/
def loopProgram : Program Atom :=
  [⟨some .a, [.b], [], [], True⟩, ⟨some .b, [.a], [], [], True⟩]

/-- **The two atoms of the loop form an unfounded set**, with respect to every
region: each rule has its positive atom in the set. -/
theorem loop_unfounded (c : Region Atom) : Unfounded loopProgram c Full := by
  intro r inP filter atom head member
  rcases List.mem_cons.mp inP with rfl | inRest
  · exact Or.inr ⟨.b, List.mem_singleton.mpr rfl, trivial⟩
  · obtain rfl : r = ⟨some .b, [.a], [], [], True⟩ := List.mem_singleton.mp inRest
    exact Or.inr ⟨.a, List.mem_singleton.mpr rfl, trivial⟩

/-- Hence no atom of the loop is possible in any region: the possible atoms are
the complement of the greatest unfounded set. -/
theorem loop_nothing_possible (c : Region Atom) (atom : Atom) :
    ¬ Possible loopProgram c atom :=
  (greatest_unfounded_iff_not_possible loopProgram c atom).mp
    ⟨Full, loop_unfounded c, trivial⟩

/-- **The well-founded model of the loop makes both atoms false.** It is
total. -/
theorem loop_model : model loopProgram = Region.singleton Empty := by
  have closed : Inside (Region.singleton Empty) (W loopProgram (Region.singleton Empty)) := by
    constructor
    · intro atom derived
      obtain ⟨r, inP, head, filter, bodyTrue⟩ := derived
      rcases List.mem_cons.mp inP with rfl | inRest
      · exact False.elim (bodyTrue.1 .b (List.mem_singleton.mpr rfl))
      · obtain rfl : r = ⟨some .b, [.a], [], [], True⟩ := List.mem_singleton.mp inRest
        exact False.elim (bodyTrue.1 .a (List.mem_singleton.mpr rfl))
    · intro atom never
      exact False.elim never
  have nothingAdmitted : ∀ atom, (model loopProgram).upper atom → False := by
    intro atom admitted
    have image : (W loopProgram (model loopProgram)).upper atom := by
      rw [model_fixed loopProgram]
      exact admitted
    exact loop_nothing_possible (model loopProgram) atom image
  exact inside_antisymm ⟨fun _ never => False.elim never, nothingAdmitted⟩
    (model_least loopProgram closed)

/-- The empty interpretation is an answer set of the loop: the well-founded
model is total, and the program has no constraint. -/
theorem loop_answer_set : Stable loopProgram Empty := by
  have constraints : ConstraintsOK loopProgram Empty Empty := by
    intro r inP noHead
    rcases List.mem_cons.mp inP with rfl | inRest
    · simp at noHead
    · obtain rfl : r = ⟨some .b, [.a], [], [], True⟩ := List.mem_singleton.mp inRest
      simp at noHead
  exact stable_of_model_total loopProgram loop_model constraints

/-- It is the only answer set of the loop. -/
theorem loop_answer_set_unique {N : Atoms Atom} (stable : Stable loopProgram N) :
    N = Empty :=
  answer_set_eq_of_model_total loopProgram loop_model stable

/-! ## A constraint is not read -/

/-- The program `a :- not b. b :- not a. :- b.` -/
def constrainedProgram : Program Atom :=
  [⟨some .a, [], [], [.b], True⟩, ⟨some .b, [], [], [.a], True⟩, ⟨none, [.b], [], [], True⟩]

/-- The interpretation `{b}`. -/
def onlyB : Atoms Atom := fun atom => atom = .b

/-- `{b}` is a total fixed point of `W_P` for the program with the constraint:
it is the least consequence set of its own reduct. The constraint is not
read. -/
theorem constrained_fixed :
    W constrainedProgram (Region.singleton onlyB) = Region.singleton onlyB := by
  have consequence (X : Atoms Atom) (atom : Atom) :
      Consequence constrainedProgram onlyB X atom ↔ onlyB atom := by
    cases atom <;> simp [Consequence, constrainedProgram, Remains, Body, onlyB]
  have closed : Closed (Consequence constrainedProgram onlyB) onlyB :=
    fun atom derived => (consequence onlyB atom).mp derived
  have generated : Sub onlyB (Gamma constrainedProgram onlyB) :=
    fun atom present => gamma_closed constrainedProgram onlyB atom
      ((consequence (Gamma constrainedProgram onlyB) atom).mpr present)
  exact (singleton_fixed_iff_gamma constrainedProgram onlyB).mpr
    (sub_antisymm (gamma_le closed) generated)

/-- **`{b}` is not an answer set**: the constraint remains in its reduct, and
its body holds. So the condition on the constraints in `stable_iff_w_fixed`
cannot be dropped. -/
theorem constrained_not_stable : ¬ Stable constrainedProgram onlyB := by
  intro stable
  have constraints : ConstraintsOK constrainedProgram onlyB onlyB := stable.1.2
  have remains : Remains (⟨none, [.b], [], [], True⟩ : Rule Atom) onlyB := by
    simp [Remains]
  have body : Body (⟨none, [.b], [], [], True⟩ : Rule Atom) onlyB := by
    simp [Body, onlyB]
  exact constraints ⟨none, [.b], [], [], True⟩ (by simp [constrainedProgram]) rfl trivial
    remains body

/-- The program `a. :- a.` -/
def forbiddenFactProgram : Program Unit :=
  [FactRule, ⟨none, [()], [], [], True⟩]

/-- **The well-founded model of `a. :- a.` is total, with `a` true.** The
fact's body is true in every region, so the model derives `a`, and the model
is consistent. The constraint is not read. -/
theorem forbidden_fact_model : model forbiddenFactProgram = Region.singleton Full := by
  have held : ∀ atom, (model forbiddenFactProgram).lower atom := fun atom =>
    (model_closed forbiddenFactProgram).1 atom
      ⟨FactRule, List.mem_cons.mpr (Or.inl rfl), rfl, trivial, by simp [BodyTrue, FactRule]⟩
  exact inside_antisymm ⟨fun atom _ => held atom, fun _ _ => True.intro⟩
    ⟨fun _ _ => True.intro, fun atom _ => model_consistent forbiddenFactProgram atom (held atom)⟩

/-- **A total well-founded model and no answer set.** The total model leaves
`{a}` as the only candidate, and `{a}` violates the constraint. So a total
model gives at most one answer set, and `stable_of_model_total` needs its
premise on the constraints. -/
theorem forbidden_fact_no_answer_set (N : Atoms Unit) : ¬ Stable forbiddenFactProgram N := by
  intro stable
  have same : N = Full :=
    answer_set_eq_of_model_total forbiddenFactProgram forbidden_fact_model stable
  have constraints : ConstraintsOK forbiddenFactProgram N N := stable.1.2
  rw [same] at constraints
  exact constraints ⟨none, [()], [], [], True⟩
    (List.mem_cons.mpr (Or.inr (List.mem_singleton.mpr rfl))) rfl trivial
    (by simp [Remains]) (by simp [Body, Full])

/-- **The formulas of `a. :- a.` are contradicted under every region**: falsum
is known both to hold and to fail. The formulas are `⊤ → a` and `a → ⊥`. Truth
is known to hold, so the first gives that `a` holds. The second then gives that
falsum holds, and falsum is known to fail. -/
theorem forbidden_fact_contradicted (c : Region Unit) :
    Algebra.Contradicted (NormalFerraris.translate forbiddenFactProgram) c := by
  have fact : NormalFerraris.rule FactRule ∈ NormalFerraris.translate forbiddenFactProgram :=
    (NormalFerraris.mem_translate _ _).mpr
      ⟨FactRule, List.mem_cons.mpr (Or.inl rfl), trivial, rfl⟩
  have constraint :
      NormalFerraris.rule (⟨none, [()], [], [], True⟩ : Rule Unit) ∈
        NormalFerraris.translate forbiddenFactProgram :=
    (NormalFerraris.mem_translate _ _).mpr
      ⟨_, List.mem_cons.mpr (Or.inr (List.mem_singleton.mpr rfl)), trivial, rfl⟩
  have held :
      FormulaBounds.Known (NormalFerraris.translate forbiddenFactProgram) c (.atom ()) true :=
    .imp_consequent (.root fact) (.imp_up_left .bot)
  exact ⟨.bot, .imp_consequent (.root constraint) held, .bot⟩

/-- **A conflict from the undecided region, with no choice made.** Take the
algebra's two operators for the Ferraris translation of `a. :- a.` and the
well-founded operator for the same answer sets. Their joint fixed point from
the undecided region is not consistent. It is a fixed point of the algebra's
original operator, the readings of the formulas, and those make every atom true
and false where the formulas are contradicted. The well-founded operator alone
reaches only consistent regions from the undecided region
(`reached_consistent`): this conflict is the readings', which read the
constraint. -/
theorem forbidden_fact_family_conflict (R : Ferraris.Theory Unit) :
    ¬ (Algebra.joint
        [Algebra.original (NormalFerraris.translate forbiddenFactProgram) R,
          Algebra.restriction (NormalFerraris.translate forbiddenFactProgram) R,
          translated forbiddenFactProgram R] Bounds.undecided).Consistent := by
  intro consistent
  have unchanged :=
    Algebra.joint_closed
      [Algebra.original (NormalFerraris.translate forbiddenFactProgram) R,
        Algebra.restriction (NormalFerraris.translate forbiddenFactProgram) R,
        translated forbiddenFactProgram R] Bounds.undecided
      (Algebra.original (NormalFerraris.translate forbiddenFactProgram) R)
      (List.mem_cons.mpr (Or.inl rfl))
  rw [← unchanged] at consistent
  have admitted := consistent () (Or.inr (Or.inr (forbidden_fact_contradicted _)))
  exact admitted.2.2 (forbidden_fact_contradicted _)

/-! ## A choice and a fact -/

/-- **The well-founded model of the choice `{a}`, the rule `a ← not not a`,
decides nothing.** The rule keeps its head possible, and derives it only where
the head is already true. -/
theorem choice_model_undecided : model ChoiceProgram = Bounds.undecided := by
  have closed : Inside Bounds.undecided (W ChoiceProgram Bounds.undecided) := by
    constructor
    · intro atom derived
      obtain ⟨r, inP, head, filter, bodyTrue⟩ := derived
      obtain rfl : r = ChoiceRule := List.mem_singleton.mp inP
      exact False.elim (bodyTrue.2.1 () (List.mem_singleton.mpr rfl))
    · intro atom _
      exact possible_closed ChoiceProgram Bounds.undecided atom
        ⟨ChoiceRule, List.mem_singleton.mpr rfl, rfl, trivial,
          not_body_false_undecided _, by simp [Body, ChoiceRule]⟩
  exact inside_antisymm (inside_undecided _) (model_least ChoiceProgram closed)

/-- **The well-founded model of the fact `a.` makes `a` true.** The fact's body
is true in every region, so the model derives `a`; the model is consistent, so
it does not make `a` false. -/
theorem fact_model : model [FactRule] = Region.singleton Full := by
  have derived : ∀ atom, (model [FactRule]).lower atom := by
    intro atom
    have image : (W [FactRule] (model [FactRule])).lower atom :=
      ⟨FactRule, List.mem_singleton.mpr rfl, rfl, trivial, by simp [BodyTrue, FactRule]⟩
    rw [model_fixed [FactRule]] at image
    exact image
  have admitted : ∀ atom, (model [FactRule]).upper atom :=
    fun atom => model_consistent [FactRule] atom (derived atom)
  exact inside_antisymm ⟨fun atom _ => derived atom, fun _ _ => True.intro⟩
    ⟨fun _ _ => True.intro, fun atom _ => admitted atom⟩

/-! ## The alternating fixpoint -/

/-- The alternating fixpoint of `a :- not b. b :- not a.` decides nothing: the
program has no atom under `not not`, so it is the well-founded model. -/
theorem choices_alternating_undecided :
    alternatingFixpoint Choices.program = Bounds.undecided := by
  have plain : ∀ r, r ∈ Choices.program → r.doubleNegative = [] := by
    intro r inP
    rcases List.mem_cons.mp inP with rfl | inRest
    · rfl
    · obtain rfl : r = ⟨some .b, [], [], [.a], True⟩ := List.mem_singleton.mp inRest
      rfl
  rw [← model_eq_alternating Choices.program plain]
  exact choices_model_undecided

/-- **For the choice `a ← not not a` the alternating fixpoint is not the
well-founded model.** This is one program with an atom under `not not`. It
shows that the premise of `model_eq_alternating` cannot be dropped.

Proof outline. The reduct's least consequence set is the interpretation itself
(`choice_gamma`), so the empty interpretation is closed under `Gamma` applied
twice, and the alternating fixpoint makes `a` false. The well-founded model
leaves `a` undecided (`choice_model_undecided`). -/
theorem choice_alternating_differs :
    model ChoiceProgram ≠ alternatingFixpoint ChoiceProgram := by
  intro same
  have emptyClosed :
      Closed (Compose (Gamma ChoiceProgram) (Gamma ChoiceProgram)) Empty := by
    intro atom twice
    have once : Gamma ChoiceProgram (Gamma ChoiceProgram Empty) atom := twice
    rw [choice_gamma, choice_gamma] at once
    exact once
  have admitted : (alternatingFixpoint ChoiceProgram).upper () := by
    rw [← same, choice_model_undecided]
    exact True.intro
  have least :
      Gamma ChoiceProgram (Least (Compose (Gamma ChoiceProgram) (Gamma ChoiceProgram))) () :=
    admitted
  rw [choice_gamma] at least
  exact least_le emptyClosed () least

/-- The program `a :- not a, not b. b :- not not a, not b.` -/
def threeCycleProgram : Program Atom :=
  [⟨some .a, [], [], [.a, .b], True⟩, ⟨some .b, [], [.a], [.b], True⟩]

/-- `Gamma` of the program, atom by atom. The reduct keeps the first rule where
the interpretation holds neither atom, and the second where it holds `a` and
not `b`; each is then a fact. So `Gamma` takes the empty interpretation to
`{a}`, `{a}` to `{b}`, and `{b}` and `{a, b}` to the empty interpretation. -/
theorem three_cycle_gamma (z : Atoms Atom) :
    (Gamma threeCycleProgram z .a ↔ ¬ z .a ∧ ¬ z .b) ∧
      (Gamma threeCycleProgram z .b ↔ z .a ∧ ¬ z .b) := by
  let heads : Atoms Atom := fun atom =>
    match atom with
    | .a => ¬ z .a ∧ ¬ z .b
    | .b => z .a ∧ ¬ z .b
  have consequence (X : Atoms Atom) (atom : Atom) :
      Consequence threeCycleProgram z X atom ↔ heads atom := by
    cases atom <;> simp [Consequence, threeCycleProgram, Remains, Body, heads]
  have closed : Closed (Consequence threeCycleProgram z) heads :=
    fun atom derived => (consequence heads atom).mp derived
  have generated : Sub heads (Gamma threeCycleProgram z) :=
    fun atom present => gamma_closed threeCycleProgram z atom
      ((consequence (Gamma threeCycleProgram z) atom).mpr present)
  exact ⟨⟨gamma_le closed .a, generated .a⟩, ⟨gamma_le closed .b, generated .b⟩⟩

/-- **With `not not`, `Gamma` applied twice can have no fixed point.** So
`alternating_lower_eq` and `alternating_upper_fixed` need their premise: each
concludes that a set is such a fixed point.

Proof outline. Let `X` be a fixed point. `X` lacks `b`: otherwise `Gamma X`
holds `a`, which needs `b` outside `X`. `X` lacks `a`: otherwise `Gamma X`
holds `b`, and `Gamma` of such a set does not hold `a`. So `Gamma X` holds `a`
and not `b`, and `Gamma` of it holds `b`: `X` holds `b` after all. -/
theorem three_cycle_gamma_twice_no_fixed_point (X : Atoms Atom) :
    Gamma threeCycleProgram (Gamma threeCycleProgram X) ≠ X := by
  intro fixed
  have once := three_cycle_gamma X
  have twice := three_cycle_gamma (Gamma threeCycleProgram X)
  rw [fixed] at twice
  have notB : ¬ X .b := fun held => (once.1.mp (twice.2.mp held).1).2 held
  have notA : ¬ X .a := fun held => (twice.1.mp held).2 (once.2.mpr ⟨held, notB⟩)
  have derivedA : Gamma threeCycleProgram X .a := once.1.mpr ⟨notA, notB⟩
  have notDerivedB : ¬ Gamma threeCycleProgram X .b :=
    fun derived => notA (once.2.mp derived).1
  exact notB (twice.2.mpr ⟨derivedA, notDerivedB⟩)

/-- **For a program with an atom under `not not`, the definition of the
alternating fixpoint can give a region that is not consistent.** For this
program the region makes `a` true and false. The well-founded model is
consistent (`model_consistent`), so `model_eq_alternating` needs its premise,
that the program has no atom under `not not`.

Proof outline. The region makes `a` true: let `X` be closed under `Gamma`
applied twice and suppose it lacks `a`. Then `Gamma X` lacks `b`. If `X` holds
`b`, `Gamma X` is empty and `Gamma` of it holds `a`. If `X` lacks `b`,
`Gamma X` holds `a`, and `Gamma` of it holds `b`. `X` is closed, so it holds
that atom: a contradiction in each case. The region admits `Gamma` of its true
atoms, and `Gamma` holds `a` only for an interpretation without `a`. -/
theorem three_cycle_alternating_conflict :
    (alternatingFixpoint threeCycleProgram).lower .a ∧
      ¬ (alternatingFixpoint threeCycleProgram).upper .a := by
  have held : (alternatingFixpoint threeCycleProgram).lower .a := by
    intro X closed
    have once := three_cycle_gamma X
    have twice := three_cycle_gamma (Gamma threeCycleProgram X)
    apply Classical.byContradiction
    intro notA
    have notDerivedB : ¬ Gamma threeCycleProgram X .b :=
      fun derived => notA (once.2.mp derived).1
    by_cases heldB : X .b
    · have notDerivedA : ¬ Gamma threeCycleProgram X .a :=
        fun derived => (once.1.mp derived).2 heldB
      exact notA (closed .a (twice.1.mpr ⟨notDerivedA, notDerivedB⟩))
    · have derivedA : Gamma threeCycleProgram X .a := once.1.mpr ⟨notA, heldB⟩
      exact heldB (closed .b (twice.2.mpr ⟨derivedA, notDerivedB⟩))
  refine ⟨held, fun admitted => ?_⟩
  have derived : Gamma threeCycleProgram (alternatingFixpoint threeCycleProgram).lower .a :=
    admitted
  exact ((three_cycle_gamma _).1.mp derived).1 held

/-! ## A rule that may remain and never does -/

/-- The rule `b :- not a, not not a.` -/
def contradictoryRule : Rule Atom :=
  ⟨some .b, [], [.a], [.a], True⟩

/-- In the undecided region the rule passes the test `Bounds.MayRemain`: its
body is not false there, since `a` is neither true nor false. -/
theorem contradictory_rule_may_remain : Bounds.MayRemain contradictoryRule Bounds.undecided :=
  may_remain_of_not_body_false (not_body_false_undecided contradictoryRule)

/-- **The test gives no witness.** The rule remains in the reduct of no
interpretation: that needs `a` in the interpretation and outside it. So
`Bounds.MayRemain` is an upper bound on the rules of the reducts, and no
more. -/
theorem contradictory_rule_never_remains (z : Atoms Atom) : ¬ Remains contradictoryRule z :=
  fun remains =>
    remains.2 .a (List.mem_singleton.mpr rfl) (remains.1 .a (List.mem_singleton.mpr rfl))

/-! ## Producers whose bodies are formulas -/

/-- The theory `a → b`, `b → a`: the positive loop, as formulas. -/
def loopTheory : Ferraris.Theory Atom :=
  [.imp (.atom .a) (.atom .b), .imp (.atom .b) (.atom .a)]

/-- The two producers of the loop's theory. -/
def loopProducers : List (DisjunctiveSupport.Producer Atom) :=
  [.rule (.atom .a) (.atom .b), .rule (.atom .b) (.atom .a)]

/-- The two producers cover the roots of the loop's theory. -/
theorem loop_theory_covered :
    DisjunctiveSupport.CoveredWithChoices loopTheory loopProducers [] := by
  intro F listed
  rcases List.mem_cons.mp listed with rfl | rest
  · exact Or.inl ⟨.rule (.atom .a) (.atom .b), List.mem_cons.mpr (Or.inl rfl), rfl⟩
  · obtain rfl : F = .imp (.atom .b) (.atom .a) := List.mem_singleton.mp rest
    exact Or.inl ⟨.rule (.atom .b) (.atom .a),
      List.mem_cons.mpr (Or.inr (List.mem_singleton.mpr rfl)), rfl⟩

/-- **No atom of the loop's theory is possibly founded**, in any region: the
empty set is closed, because each producer needs the other's head. This holds
also in a region that makes an atom true: a true atom is not a seed. -/
theorem loop_theory_nothing_founded (c : Region Atom) (atom : Atom) :
    ¬ PossibleFoundedness.PossiblyFounded loopTheory loopProducers [] c atom := by
  intro founded
  have emptyClosed : PossibleFoundedness.ClosedIn loopTheory loopProducers [] c Empty := by
    constructor
    · intro r listed enabled head inHead admitted
      rcases List.mem_cons.mp listed with rfl | rest
      · have body :
            ¬ PossibleFoundedness.KnownFalse loopTheory c (.atom .a) ∧ Empty Atom.a := enabled
        exact body.2
      · obtain rfl : r = .rule (.atom .b) (.atom .a) := List.mem_singleton.mp rest
        have body :
            ¬ PossibleFoundedness.KnownFalse loopTheory c (.atom .b) ∧ Empty Atom.b := enabled
        exact body.2
    · intro ch listed
      cases listed
  exact founded Empty emptyClosed

/-- The operator of the possibly founded atoms for the loop's theory, under
any restrictions `R`. -/
def loopOperator (R : Ferraris.Theory Atom) :
    Algebra.RefinementOperator (Algebra.AnswerSets loopTheory R) :=
  PossibleFoundedness.operator loopTheory R loopProducers [] loop_theory_covered

/-- The operator makes both atoms of the loop's theory false, from the
undecided region. -/
theorem loop_theory_cut (R : Ferraris.Theory Atom) (atom : Atom) :
    ¬ ((loopOperator R).narrow Bounds.undecided).upper atom :=
  fun admitted => loop_theory_nothing_founded Bounds.undecided atom admitted.2

/-- **In one family with the readings, the joint fixed point from the
undecided region makes both atoms of the loop's theory false.** The joint
fixed point is a fixed point of the operator, and no atom is possibly founded
in any region. -/
theorem loop_theory_family_cut (R : Ferraris.Theory Atom) (atom : Atom) :
    ¬ (Algebra.joint [Algebra.original loopTheory R, loopOperator R]
        Bounds.undecided).upper atom := by
  intro admitted
  have unchanged :
      (loopOperator R).narrow
          (Algebra.joint [Algebra.original loopTheory R, loopOperator R] Bounds.undecided) =
        Algebra.joint [Algebra.original loopTheory R, loopOperator R] Bounds.undecided :=
    Algebra.joint_closed _ _ (loopOperator R)
      (List.mem_cons.mpr (Or.inr (List.mem_singleton.mpr rfl)))
  rw [← unchanged] at admitted
  exact loop_theory_nothing_founded _ atom admitted.2

/-- **A fact's head is possibly founded** wherever the region admits it: the
set is not empty in general. -/
theorem fact_theory_founded (c : Region Atom) (admitted : c.upper .a) :
    PossibleFoundedness.PossiblyFounded [.atom .a] [.fact (.atom .a)] [] c .a :=
  fun _ closed =>
    closed.1 (.fact (.atom .a)) (List.mem_singleton.mpr rfl) True.intro .a rfl admitted

/-- The interpretation `{a}`. -/
def onlyA : Atoms Atom := fun atom => atom = .a

/-- `{a}` is an answer set of the theory `a`: it satisfies the formula, and a
set that satisfies the reduct holds `a`. -/
theorem fact_theory_answer_set : Ferraris.Stable onlyA [.atom .a] := by
  constructor
  · intro F listed
    obtain rfl : F = .atom .a := List.mem_singleton.mp listed
    exact rfl
  · rintro ⟨J, ⟨_, notSub⟩, models⟩
    have holds : Ferraris.Satisfies J (Ferraris.Reduct onlyA (.atom .a)) :=
      models _ (List.mem_singleton.mpr rfl)
    have inJ : J .a := ((Ferraris.atom_reduct onlyA J .a).mp holds).2
    exact notSub (fun atom isA => isA ▸ inJ)

/-- **The producers must cover the theory's roots.** With no producer listed
for the theory `a`, no atom is possibly founded in the undecided region. So
the answer set `{a}` (`fact_theory_answer_set`), which that region holds, does
not lie within the region's possibly founded atoms:
`stable_sub_possibly_founded` would be false without its premise on the
producers. -/
theorem fact_theory_uncovered :
    ¬ Sub onlyA (PossibleFoundedness.PossiblyFounded [.atom .a] [] [] Bounds.undecided) := by
  intro within
  have emptyClosed :
      PossibleFoundedness.ClosedIn [.atom Atom.a] [] [] Bounds.undecided Empty :=
    ⟨fun _ listed => (nomatch listed), fun _ listed => (nomatch listed)⟩
  exact within .a rfl Empty emptyClosed

/-! ## A false mark and an atomic choice -/

/-- The theory `b ∨ ¬b`, `¬b → a`: the choice `{b}` and the rule `a :- not b.`,
as formulas. `a` holds unless `b` does. -/
def exceptionTheory : Ferraris.Theory Atom :=
  [.disj (.atom .b) (Ferraris.Neg (.atom .b)), .imp (Ferraris.Neg (.atom .b)) (.atom .a)]

/-- The producer of the theory: its rule, with the body `¬b`. -/
def exceptionProducers : List (DisjunctiveSupport.Producer Atom) :=
  [.rule (Ferraris.Neg (.atom .b)) (.atom .a)]

/-- The atomic choice of the theory: `b ∨ ¬b`. -/
def exceptionChoices : List (DisjunctiveSupport.ChoiceProducer Atom) :=
  [.fact .b]

/-- The region that makes `b` true and decides nothing else. -/
def bTrue : Region Atom :=
  ⟨fun atom => atom = .b, fun _ => True⟩

/-- The producer and the atomic choice cover the two roots of the theory. -/
theorem exception_theory_covered :
    DisjunctiveSupport.CoveredWithChoices exceptionTheory exceptionProducers exceptionChoices := by
  intro F listed
  rcases List.mem_cons.mp listed with rfl | rest
  · exact Or.inr (Or.inl ⟨.fact .b, List.mem_singleton.mpr rfl, rfl⟩)
  · obtain rfl : F = .imp (Ferraris.Neg (.atom .b)) (.atom .a) := List.mem_singleton.mp rest
    exact Or.inl ⟨.rule (Ferraris.Neg (.atom .b)) (.atom .a), List.mem_singleton.mpr rfl, rfl⟩

/-- **A listed atomic choice founds its atom** wherever the region admits it:
the choice has no body, so every closed set holds `b`. -/
theorem exception_theory_choice_founded (c : Region Atom) (admitted : c.upper .b) :
    PossibleFoundedness.PossiblyFounded exceptionTheory exceptionProducers exceptionChoices c .b :=
  fun _ closed => closed.2 (.fact .b) (List.mem_singleton.mpr rfl) True.intro admitted

/-- **With no atomic choice listed, `b` is not possibly founded**, in any
region: `{a}` is closed under the producer alone. So
`exception_theory_choice_founded` rests on the listed choice. -/
theorem exception_theory_choice_needed (c : Region Atom) :
    ¬ PossibleFoundedness.PossiblyFounded exceptionTheory exceptionProducers [] c .b := by
  intro founded
  have closed : PossibleFoundedness.ClosedIn exceptionTheory exceptionProducers [] c onlyA := by
    constructor
    · intro r listed _ atom inHead _
      obtain rfl : r = .rule (Ferraris.Neg (.atom .b)) (.atom .a) :=
        List.mem_singleton.mp listed
      exact inHead
    · intro ch listed
      cases listed
  have isA : Atom.b = Atom.a := founded onlyA closed
  cases isA

/-- **In the undecided region `a` is possibly founded.** The region does not
mark the body `¬b` false, so the producer is enabled and every closed set
holds `a`.

Proof outline. `{a}` is a classical model of the theory, it lies in the
undecided region, and it satisfies `¬b`. What the region knows to fail fails in
every such model (`known_sound`), so `¬b` is not known to fail. -/
theorem exception_theory_head_founded :
    PossibleFoundedness.PossiblyFounded exceptionTheory exceptionProducers exceptionChoices
      Bounds.undecided .a := by
  have models : Ferraris.Models onlyA exceptionTheory := by
    intro F listed
    rcases List.mem_cons.mp listed with rfl | rest
    · exact Or.inr (fun isA => nomatch isA)
    · obtain rfl : F = .imp (Ferraris.Neg (.atom .b)) (.atom .a) := List.mem_singleton.mp rest
      exact fun _ => rfl
  have contained : (Bounds.undecided : Region Atom).Contains onlyA :=
    ⟨fun _ never => never.elim, fun _ _ => trivial⟩
  have unmarked :
      ¬ PossibleFoundedness.KnownFalse exceptionTheory Bounds.undecided
        (Ferraris.Neg (.atom .b)) := fun marked =>
    (FormulaBounds.known_sound exceptionTheory Bounds.undecided contained models marked).2 rfl
      (fun isA => nomatch isA)
  intro P closed
  exact closed.1 (.rule (Ferraris.Neg (.atom .b)) (.atom .a)) (List.mem_singleton.mpr rfl)
    unmarked .a rfl trivial

/-- **With `b` made true, `a` is not possibly founded: a false mark decides
it.** The region knows `b` to hold and falsum to fail, so it marks the body
`¬b` false. The producer is then not enabled, and `{b}` is closed. In the
undecided region, which admits the same atoms and does not mark the body, `a`
is possibly founded (`exception_theory_head_founded`). -/
theorem exception_theory_head_marked :
    ¬ PossibleFoundedness.PossiblyFounded exceptionTheory exceptionProducers exceptionChoices
      bTrue .a := by
  intro founded
  have marked :
      PossibleFoundedness.KnownFalse exceptionTheory bTrue (Ferraris.Neg (.atom .b)) :=
    FormulaBounds.Known.imp_up (.held rfl) .bot
  have closed :
      PossibleFoundedness.ClosedIn exceptionTheory exceptionProducers exceptionChoices bTrue
        onlyB := by
    constructor
    · intro r listed enabled
      obtain rfl : r = .rule (Ferraris.Neg (.atom .b)) (.atom .a) :=
        List.mem_singleton.mp listed
      exact absurd marked enabled
    · intro ch listed _ _
      obtain rfl : ch = .fact .b := List.mem_singleton.mp listed
      rfl
  have isB : Atom.a = Atom.b := founded onlyB closed
  cases isB

/-- The operator of the possibly founded atoms for the theory, under any
restrictions `R`. -/
def exceptionOperator (R : Ferraris.Theory Atom) :
    Algebra.RefinementOperator (Algebra.AnswerSets exceptionTheory R) :=
  PossibleFoundedness.operator exceptionTheory R exceptionProducers exceptionChoices
    exception_theory_covered

/-- With `b` made true, the operator makes `a` false: `a` is not possibly
founded there (`exception_theory_head_marked`). -/
theorem exception_theory_cut (R : Ferraris.Theory Atom) :
    ¬ ((exceptionOperator R).narrow bTrue).upper .a :=
  fun admitted => exception_theory_head_marked admitted.2

end Zetesis.Examples.WellFounded

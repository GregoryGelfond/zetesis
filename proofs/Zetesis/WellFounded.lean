import Zetesis.Algebra
import Zetesis.Bounds
import Zetesis.NormalFerraris

/-!
# The well-founded operator

The specification of the solver's negative propagation. Van Gelder, Ross and
Schlipf (VGRS 1991) read a program under a partial interpretation `I` twice:
`T_P(I)` holds the atoms a rule derives, and the greatest unfounded set
`U_P(I)` holds the atoms no rule can come to support. Their operator `W_P`
makes the first true and the second false (Definition 3.3). This module states
those objects for the library's ground rules and proves that `I ⊔ W_P(I)` is a
refinement operator of the solver's algebra: it loses no answer set.
`WellFoundedModel` treats the fixed points, and `AlternatingFixpoint` the
relation to the reduct bounds of `Bounds`.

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
- `narrow` and `operator`: `I ⊔ W_P(I)`, as a function and as a refinement
  operator for the answer sets. `translated` is the same operator for the
  answer sets of the program's Ferraris translation.

## Laws

- A set is unfounded exactly when its complement is closed
  (`unfounded_iff_complement_closed`). Hence the greatest unfounded set is
  unfounded and is the complement of the possible atoms
  (`greatest_unfounded_is_unfounded`, `greatest_unfounded_iff_not_possible`).
- Extensive: the narrowing `I ⊔ W_P(I)` keeps what the region states
  (`narrow_extensive`). `W_P` alone does not: it does not make true an atom
  that the region makes true and no rule yet derives
  (`Examples.WellFounded.chain_w_not_extensive`).
- Monotone: a more precise region derives more atoms and leaves fewer possible
  (`w_monotone`, `narrow_monotone`). Neither bound of the region needs to lie
  within the other.
- Sound: an answer set in a region is in its image (`w_sound`,
  `narrow_sound`). The argument for the possible atoms is that of
  `PossibleFoundedness.stable_sub_possible`: the answer set, cut down to the
  possible atoms, is still closed under the rules of its own reduct that have
  a head.
- Containment: let every region that a family of refinement operators leaves
  unchanged, consistent or not, be a fixed point of the narrowing. Then, from
  every region, the family's joint fixed point lies inside the narrowing's
  (`containment`). A family that lists an operator with this narrowing meets
  the premise, and so has the conclusion (`joint_inside_of_listed`).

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
  Where a law reads a reduct, it reads the reduct's least consequence set,
  `Semantics.Gamma`: the least set closed under the rules of the reduct that
  have a head. For a program with no constraint that set is the least model of
  the reduct. With a constraint the reduct may have no model.

## Scope

The laws hold for every program of this form over any type of atoms. The atom
type need not be finite; a program is a finite list of ground rules with
finite bodies. With constraints, choice rules, rules with several head atoms,
nested bodies and aggregates, the solver's closure is a different sound
operator, which may be stronger or weaker than this one. Its laws are
elsewhere: `FormulaBounds` (the readings of formulas and the unsupported cut,
`unsupported_cut_with_choices`), `PossibleFoundedness` (a set closed under
every possible producer holds every answer set, for bodies that are arbitrary
formulas), `PossibleFoundednessOperator` (the least such set in a region, and
the refinement operator that makes every other atom false), `ExternalSupport`
and `DisjunctiveSupport` (support by producers), `AggregateBodyWitnesses`
(aggregate bodies) and `Bounds` (the bounds of the reduct's least consequence
set).

Not proved: the premise of `containment` for the Rust solver, that every
region closed under its propagation steps, consistent or not, is a fixed point
of the narrowing; and any correspondence between these definitions and the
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

/-! ## The three laws -/

/-- A body true in a region is true in every more precise region. -/
theorem body_true_of_inside {r : Rule α} {c' c : Region α} (inside : Inside c' c)
    (bodyTrue : BodyTrue r c) : BodyTrue r c' :=
  ⟨fun a inBody => inside.1 a (bodyTrue.1 a inBody),
   fun a inBody => inside.1 a (bodyTrue.2.1 a inBody),
   fun a inBody possible => bodyTrue.2.2 a inBody (inside.2 a possible)⟩

/-- A body false in a region is false in every more precise region. -/
theorem body_false_of_inside {r : Rule α} {c' c : Region α} (inside : Inside c' c)
    (bodyFalse : BodyFalse r c) : BodyFalse r c' := by
  rcases bodyFalse with ⟨a, inBody, excluded⟩ | ⟨a, inBody, excluded⟩ | ⟨a, inBody, held⟩
  · exact Or.inl ⟨a, inBody, fun possible => excluded (inside.2 a possible)⟩
  · exact Or.inr (Or.inl ⟨a, inBody, fun possible => excluded (inside.2 a possible)⟩)
  · exact Or.inr (Or.inr ⟨a, inBody, inside.1 a held⟩)

/-- A more precise region derives at least the same atoms. -/
theorem derived_mono (P : Program α) {c' c : Region α} (inside : Inside c' c) :
    Sub (Derived P c) (Derived P c') := by
  intro a derived
  obtain ⟨r, inP, head, filter, bodyTrue⟩ := derived
  exact ⟨r, inP, head, filter, body_true_of_inside inside bodyTrue⟩

/-- A more precise region leaves at most the same atoms possible: it makes more
bodies false, so its step derives less, and so does the least closed set. -/
theorem possible_antitone (P : Program α) {c' c : Region α} (inside : Inside c' c) :
    Sub (Possible P c') (Possible P c) := by
  have fewerRules : TBelow (PossibleConsequence P c') (PossibleConsequence P c) :=
    Bounds.selected_consequence_refines P
      fun _ usable bodyFalse => usable (body_false_of_inside inside bodyFalse)
  exact least_mono fewerRules

/-- **`W_P` is monotone** (VGRS 1991, Lemma 3.3): a more precise region has a
more precise image. The bounds of the regions need not be consistent. -/
theorem w_monotone (P : Program α) : Monotone (W P) :=
  fun inside => ⟨derived_mono P inside, possible_antitone P inside⟩

/-- **Law 1, extensive.** The narrowing keeps every atom that the region makes
true and every atom that it makes false. -/
theorem narrow_extensive (P : Program α) (c : Region α) : Inside (narrow P c) c :=
  ⟨fun _ held => Or.inl held, fun _ possible => possible.1⟩

/-- **Law 2, monotone.** A more precise region has a more precise narrowing.
It holds from every region, whether or not its lower bound lies within its
upper bound. -/
theorem narrow_monotone (P : Program α) : Monotone (narrow P) := by
  intro c c' inside
  constructor
  · intro a held
    rcases held with stated | derived
    · exact Or.inl (inside.1 a stated)
    · exact Or.inr (derived_mono P inside a derived)
  · intro a held
    exact ⟨inside.2 a held.1, possible_antitone P inside a held.2⟩

/-- A body true in a region remains in the reduct of each interpretation the
region contains, and its positive atoms hold there. -/
theorem remains_of_body_true {r : Rule α} {c : Region α} {M : Atoms α}
    (inside : c.Contains M) (bodyTrue : BodyTrue r c) : Remains r M ∧ Body r M :=
  ⟨⟨fun a inBody => inside.1 a (bodyTrue.2.1 a inBody),
    fun a inBody held => bodyTrue.2.2 a inBody (inside.2 a held)⟩,
   fun a inBody => inside.1 a (bodyTrue.1 a inBody)⟩

/-- A rule that remains in the reduct of an interpretation and whose positive
atoms hold there has a body that is false in no region containing the
interpretation. -/
theorem not_body_false_of_remains {r : Rule α} {c : Region α} {M : Atoms α}
    (inside : c.Contains M) (remains : Remains r M) (body : Body r M) :
    ¬ BodyFalse r c := by
  intro bodyFalse
  rcases bodyFalse with ⟨a, inBody, excluded⟩ | ⟨a, inBody, excluded⟩ | ⟨a, inBody, held⟩
  · exact excluded (inside.2 a (body a inBody))
  · exact excluded (inside.2 a (remains.1 a inBody))
  · exact remains.2 a inBody (inside.1 a held)

/-- An interpretation that is the least consequence set of its own reduct is
closed under the rules of its own reduct that have a head: it holds the head
of each such rule whose filter holds and whose positive atoms it holds. -/
theorem closed_of_gamma_fixed {P : Program α} {M : Atoms α} (fixed : Gamma P M = M) :
    Closed (Consequence P M) M := by
  have closed : Closed (Consequence P M) (Gamma P M) := gamma_closed P M
  rw [fixed] at closed
  exact closed

/-- The derived atoms of a region hold in each interpretation of the region
that is the least consequence set of its own reduct: a body true in the region
remains in the reduct and holds, so the reduct derives the head. -/
theorem derived_sub_of_gamma_fixed {P : Program α} {c : Region α} {M : Atoms α}
    (inside : c.Contains M) (fixed : Gamma P M = M) : Sub (Derived P c) M := by
  intro a derived
  obtain ⟨r, inP, head, filter, bodyTrue⟩ := derived
  have reading : Remains r M ∧ Body r M := remains_of_body_true inside bodyTrue
  exact closed_of_gamma_fixed fixed a ⟨r, inP, head, filter, reading.1, reading.2⟩

/-- **An interpretation that is the least consequence set of its own reduct
lies in the possible atoms of every region containing it.**

Proof outline. Let `J` be the atoms of `M` that are possible in `c`. `J` is
closed under the rules of the reduct of `M` that have a head: such a rule
whose positive atoms are in `J` has a body that is not false in `c`, so its
head is possible, and its head is in `M` because `M` is closed under those
rules. The least consequence set of the reduct is therefore within `J`, and
that set is `M`. This is the argument of
`PossibleFoundedness.stable_sub_possible`, read for this rule form. -/
theorem sub_possible_of_gamma_fixed {P : Program α} {c : Region α} {M : Atoms α}
    (inside : c.Contains M) (fixed : Gamma P M = M) : Sub M (Possible P c) := by
  have closedM : Closed (Consequence P M) M := closed_of_gamma_fixed fixed
  have closedJ : Closed (Consequence P M) (Inter M (Possible P c)) := by
    intro a step
    obtain ⟨r, inP, head, filter, remains, body⟩ := step
    have bodyM : Body r M := fun b inBody => (body b inBody).1
    have bodyPossible : Body r (Possible P c) := fun b inBody => (body b inBody).2
    have usable : ¬ BodyFalse r c := not_body_false_of_remains inside remains bodyM
    exact ⟨closedM a ⟨r, inP, head, filter, remains, bodyM⟩,
      possible_closed P c a ⟨r, inP, head, filter, usable, bodyPossible⟩⟩
  have leastWithin : Sub (Gamma P M) (Inter M (Possible P c)) := gamma_le closedJ
  intro a member
  have inLeast : Gamma P M a := by
    rw [fixed]
    exact member
  exact (leastWithin a inLeast).2

/-- **`W_P` is sound for the answer sets.** An answer set in a region is in the
region's image: it holds the derived atoms and lies within the possible ones.
An answer set is the least consequence set of its own reduct
(`stable_iff_gamma`), and the two inclusions are `derived_sub_of_gamma_fixed`
and `sub_possible_of_gamma_fixed`. The constraints of the program are not
used. -/
theorem w_sound {P : Program α} {c : Region α} {M : Atoms α}
    (inside : c.Contains M) (stable : Stable P M) : (W P c).Contains M :=
  have fixed : Gamma P M = M := ((stable_iff_gamma P M).mp stable).1
  ⟨derived_sub_of_gamma_fixed inside fixed, sub_possible_of_gamma_fixed inside fixed⟩

/-- **Law 3, sound.** An answer set in a region is in the region's narrowing:
no answer set is lost. -/
theorem narrow_sound {P : Program α} {c : Region α} {M : Atoms α}
    (inside : c.Contains M) (stable : Stable P M) : (narrow P c).Contains M :=
  have image : (W P c).Contains M := w_sound inside stable
  Region.contains_narrow.mpr ⟨inside, image.1, image.2⟩

/-! ## The refinement operator -/

/-- **The well-founded operator** of a program, as a refinement operator for
the program's answer sets: the narrowing `narrow P` with its three laws. So
the algebra's laws of the joint fixed point apply to it, `joint_sound` and
`joint_least` among them. The name of the operator is this project's. The
paper writes `W_P` for the transformation `W`, which is not extensive; the
narrowing joins its conclusions to the region. -/
def operator (P : Program α) : RefinementOperator (Stable P) where
  narrow := narrow P
  extensive := narrow_extensive P
  monotone := narrow_monotone P
  sound := narrow_sound

/-- The well-founded operator for the answer sets of the program's Ferraris
translation under any second theory `R`. `NormalFerraris.answer_set_iff` makes
those answer sets answer sets of the program, so the operator can stand in one
family with the algebra's operators for a theory. -/
def translated (P : Program α) (R : Ferraris.Theory α) :
    RefinementOperator (AnswerSets (NormalFerraris.translate P) R) :=
  (operator P).toNarrower fun z member => (NormalFerraris.answer_set_iff P z).mpr member.1

/-- A family whose closed regions are closed for another family has a joint
fixed point inside the other's, from every region. The joint fixed point of the
first family is closed for the second and lies inside the region. The two
families may be for different classes of interpretations. -/
theorem joint_inside_of_closed {C D : Family α} {family : List (RefinementOperator C)}
    {other : List (RefinementOperator D)}
    (closed : ∀ q, Algebra.Closed family q → Algebra.Closed other q) (r : Region α) :
    Inside (joint family r) (joint other r) :=
  joint_least (closed (joint family r) (joint_closed family r)) (joint_extensive family r)

/-- **The containment law.** Let every region that a family of refinement
operators leaves unchanged be a fixed point of the well-founded narrowing,
`narrow P`. Then, from every region, the family's joint fixed point lies inside
the joint fixed point of the narrowing alone: the family concludes at least as
much. The family may be for any class of interpretations.

The premise quantifies over every region, consistent or not. The proof uses
it at the family's joint fixed point, which need not be consistent
(`Examples.WellFounded.seed_family_conflict`). -/
theorem containment (P : Program α) {C : Family α} {family : List (RefinementOperator C)}
    (fixed : ∀ q, Algebra.Closed family q → narrow P q = q) (r : Region α) :
    Inside (joint family r) (joint [operator P] r) := by
  have closed : ∀ q, Algebra.Closed family q → Algebra.Closed [operator P] q := by
    intro q closedQ s listed
    obtain rfl : s = operator P := List.mem_singleton.mp listed
    exact fixed q closedQ
  exact joint_inside_of_closed closed r

/-- A family that lists a refinement operator with the well-founded narrowing
meets the premise of `containment`, so from every region its joint fixed point
lies inside the narrowing's. `operator P` and `translated P R` are such
operators. Where the family is for the program's answer sets, this is
`Algebra.joint_more_subjects`. -/
theorem joint_inside_of_listed (P : Program α) {C : Family α}
    {family : List (RefinementOperator C)} {s : RefinementOperator C}
    (listed : s ∈ family) (same : s.narrow = narrow P) (r : Region α) :
    Inside (joint family r) (joint [operator P] r) := by
  have fixed : ∀ q, Algebra.Closed family q → narrow P q = q := by
    intro q closed
    have unchanged : s.narrow q = q := closed s listed
    rw [same] at unchanged
    exact unchanged
  exact containment P fixed r

end Zetesis.WellFounded

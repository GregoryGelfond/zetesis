import Zetesis.Algebra
import Zetesis.PossibleFoundedness

/-!
# The possibly founded atoms as a refinement operator

`PossibleFoundedness` proves that an answer set lies within every set of atoms
that is closed under the producers whose relaxed bodies may be true. It leaves
the set to its caller. This module takes the least such set in a region, the
*possibly founded atoms*, and makes every other atom false. For a theory whose
roots are producers, atomic choices and negated formulas, that is a refinement
operator for the answer sets. `WellFounded` builds the negative half of the
well-founded operator in the same way for a program of rules: the least closed
set, and false outside it. Here the bodies are formulas.

## Objects

- `KnownFalse`: the formulas that the theory's knowledge under a region says
  fail (`FormulaBounds.Known`). They are the marks of the body relaxation
  `bodyUpper`.
- `ClosedIn`: a set of atoms is closed in a region when it holds each head that
  the region admits of each producer and of each atomic choice whose relaxed
  body is possible in the set.
- `PossiblyFounded`: the atoms in every set closed in the region. An atom that
  the region makes true is not a seed.
- `operator`: the refinement operator that makes false each atom that is not
  possibly founded.

## Laws

- The possibly founded atoms are closed in the region, and they are the least
  such set (`possibly_founded_closed`, `possibly_founded_least`). The closed
  sets are closed under intersection because the relaxation is monotone in its
  atoms (`body_upper_mono`).
- A more precise region has fewer possibly founded atoms
  (`possibly_founded_antitone`): it knows more formulas false and admits fewer
  heads.
- Every answer set in a region lies within the region's possibly founded atoms
  (`stable_sub_possibly_founded`). This is `stable_sub_possible`, with
  `body_upper_sound` for the relaxation and `known_sound` for its marks.
- Containment: let every region that a family of refinement operators leaves
  unchanged, consistent or not, be a fixed point of `operator`. Then, from
  every region, the family's joint fixed point lies inside that operator's
  (`containment`). For a family for the same answer sets that lists the
  operator, this is `Algebra.joint_more_subjects`.

## Scope

The theory's roots must be covered by the given producers and atomic choices,
up to negated formulas and falsum (`CoveredWithChoices`). A head of several
atoms keeps each of its atoms possible: no head atom is excluded because
another one holds. An implication inside a body is possible unless it is known
false, so no atom is taken from under a negation. Aggregates are outside
`Formula`. The operator makes no atom true; `Algebra.original` holds the
upward readings.

Not proved: the relation of this operator to `WellFounded.operator` on the
translation of a program of rules; that the founded pass of the Rust solver
computes these atoms; and any correspondence with the Rust code.
-/

namespace Zetesis.PossibleFoundedness

universe u

variable {α : Type u}

open Ferraris DisjunctiveSupport
open FormulaBounds (Inside Known known_mono known_sound)
open Algebra (AnswerSets Family RefinementOperator joint joint_closed joint_extensive joint_least)

/-- The formulas that the theory's knowledge under the region says fail. -/
def KnownFalse (T : Theory α) (c : Region α) : Formula α → Prop :=
  fun F => Known T c F false

/-- `P` is **closed in** the region `c`: it holds each head that `c` admits of
each producer and of each atomic choice whose relaxed body is possible in
`P`. The relaxation reads `P` for the atoms of a body and the knowledge of `c`
for its marks. -/
def ClosedIn (T : Theory α) (rules : List (Producer α)) (choices : List (ChoiceProducer α))
    (c : Region α) (P : Atoms α) : Prop :=
  ProducersClosed P c.upper (bodyUpper P (KnownFalse T c)) rules ∧
  ChoicesClosed P c.upper (bodyUpper P (KnownFalse T c)) choices

/-- **The possibly founded atoms** of a region: the atoms that every set closed
in the region holds. `possibly_founded_closed` makes them the least closed set.
They are built from nothing: an atom that the region makes true is possibly
founded only when a producer or a choice gives it. The name is this
project's. -/
def PossiblyFounded (T : Theory α) (rules : List (Producer α))
    (choices : List (ChoiceProducer α)) (c : Region α) : Atoms α :=
  fun a => ∀ P, ClosedIn T rules choices c P → P a

/-- A producer that is enabled for a set of atoms and a set of marks is enabled
for every larger set of atoms and every smaller set of marks. -/
theorem producer_enabled_mono {smaller larger : Atoms α}
    {marks moreMarks : Formula α → Prop} (atoms : Sub smaller larger)
    (fewer : ∀ F, marks F → moreMarks F) (r : Producer α)
    (enabled : producerEnabled (bodyUpper smaller moreMarks) r) :
    producerEnabled (bodyUpper larger marks) r := by
  cases r with
  | fact H => exact True.intro
  | rule B H => exact body_upper_mono atoms fewer B enabled

/-- An atomic choice that is enabled for a set of atoms and a set of marks is
enabled for every larger set of atoms and every smaller set of marks. -/
theorem choice_enabled_mono {smaller larger : Atoms α}
    {marks moreMarks : Formula α → Prop} (atoms : Sub smaller larger)
    (fewer : ∀ F, marks F → moreMarks F) (ch : ChoiceProducer α)
    (enabled : choiceEnabled (bodyUpper smaller moreMarks) ch) :
    choiceEnabled (bodyUpper larger marks) ch := by
  cases ch with
  | fact a => exact True.intro
  | reversedFact a => exact True.intro
  | rule B a => exact body_upper_mono atoms fewer B enabled
  | reversedRule B a => exact body_upper_mono atoms fewer B enabled

/-- The possibly founded atoms lie within every set closed in the region. -/
theorem possibly_founded_least {T : Theory α} {rules : List (Producer α)}
    {choices : List (ChoiceProducer α)} {c : Region α} {P : Atoms α}
    (closed : ClosedIn T rules choices c P) : Sub (PossiblyFounded T rules choices c) P :=
  fun _ founded => founded P closed

/-- **The possibly founded atoms are closed in the region.**

Proof outline. Let a producer be enabled for the possibly founded atoms, and
let `P` be closed. The possibly founded atoms lie within `P`, so the producer
is enabled for `P` (`body_upper_mono`), and `P` holds each head that the region
admits. This holds for every closed `P`, so those heads are possibly founded.
A choice is the same. -/
theorem possibly_founded_closed (T : Theory α) (rules : List (Producer α))
    (choices : List (ChoiceProducer α)) (c : Region α) :
    ClosedIn T rules choices c (PossiblyFounded T rules choices c) := by
  constructor
  · intro r listed enabled a inHead admitted P closed
    have enabledP : producerEnabled (bodyUpper P (KnownFalse T c)) r :=
      producer_enabled_mono (possibly_founded_least closed) (fun _ mark => mark) r enabled
    exact closed.1 r listed enabledP a inHead admitted
  · intro ch listed enabled admitted P closed
    have enabledP : choiceEnabled (bodyUpper P (KnownFalse T c)) ch :=
      choice_enabled_mono (possibly_founded_least closed) (fun _ mark => mark) ch enabled
    exact closed.2 ch listed enabledP admitted

/-- **A more precise region has fewer possibly founded atoms.**

Proof outline. The possibly founded atoms of the less precise region `c` are
closed in the more precise region `c'`: a producer enabled with the knowledge
of `c'` is enabled with the knowledge of `c`, which marks fewer formulas
(`known_mono`), and a head that `c'` admits is admitted by `c`. The possibly
founded atoms of `c'` are the least set closed in `c'`. -/
theorem possibly_founded_antitone (T : Theory α) (rules : List (Producer α))
    (choices : List (ChoiceProducer α)) {c' c : Region α} (inside : Inside c' c) :
    Sub (PossiblyFounded T rules choices c') (PossiblyFounded T rules choices c) := by
  have closedInC := possibly_founded_closed T rules choices c
  have fewer : ∀ F, KnownFalse T c F → KnownFalse T c' F :=
    fun _ known => known_mono T inside known
  have closed : ClosedIn T rules choices c' (PossiblyFounded T rules choices c) := by
    constructor
    · intro r listed enabled a inHead admitted
      exact closedInC.1 r listed (producer_enabled_mono (sub_refl _) fewer r enabled) a inHead
        (inside.2 a admitted)
    · intro ch listed enabled admitted
      exact closedInC.2 ch listed (choice_enabled_mono (sub_refl _) fewer ch enabled)
        (inside.2 ch.head admitted)
  exact possibly_founded_least closed

/-- **Every answer set in a region lies within the region's possibly founded
atoms.** The premise is that the producers and the atomic choices cover the
theory's roots.

Proof outline. An answer set is a classical model, so each formula that the
knowledge of the region marks false fails in it (`known_sound`), and the
relaxation with those marks rejects no body whose reduct holds
(`body_upper_sound`). The possibly founded atoms are closed, and the answer
set lies within the atoms that the region admits. `stable_sub_possible` gives
the inclusion. -/
theorem stable_sub_possibly_founded (T : Theory α) (rules : List (Producer α))
    (choices : List (ChoiceProducer α)) (covered : CoveredWithChoices T rules choices)
    {c : Region α} {M : Atoms α} (inside : c.Contains M) (answer : Stable M T) :
    Sub M (PossiblyFounded T rules choices c) := by
  have valid : ∀ F, KnownFalse T c F → ¬ Satisfies M F :=
    fun _ known => (known_sound T c inside answer.1 known).2 rfl
  have sound : UpperSound M (PossiblyFounded T rules choices c)
      (bodyUpper (PossiblyFounded T rules choices c) (KnownFalse T c)) :=
    body_upper_sound M (PossiblyFounded T rules choices c) (KnownFalse T c) valid
  have closed := possibly_founded_closed T rules choices c
  exact stable_sub_possible M (PossiblyFounded T rules choices c) c.upper
    (bodyUpper (PossiblyFounded T rules choices c) (KnownFalse T c)) T rules choices covered
    sound inside.2 closed.1 closed.2 answer

/-- **The refinement operator of the possibly founded atoms**, for the answer
sets of `T` that satisfy the restrictions `R`: it makes false each atom that is
not possibly founded, and makes no atom true. It is extensive because the
admitted atoms only shrink, monotone by `possibly_founded_antitone` and sound
by `stable_sub_possibly_founded`. So the algebra's laws of the joint fixed
point apply to it, in one family with `Algebra.original`. -/
def operator (T R : Theory α) (rules : List (Producer α)) (choices : List (ChoiceProducer α))
    (covered : CoveredWithChoices T rules choices) : RefinementOperator (AnswerSets T R) where
  narrow c := ⟨c.lower, Inter c.upper (PossiblyFounded T rules choices c)⟩
  extensive _ := ⟨fun _ held => held, fun _ admitted => admitted.1⟩
  monotone := by
    intro c c' inside
    exact ⟨inside.1, fun a admitted =>
      ⟨inside.2 a admitted.1, possibly_founded_antitone T rules choices inside a admitted.2⟩⟩
  sound := by
    intro c z inside sought
    exact ⟨inside.1, fun a present =>
      ⟨inside.2 a present,
        stable_sub_possibly_founded T rules choices covered inside sought.1 a present⟩⟩

/-- **The containment law**, for bodies that are formulas. Let every region
that a family of refinement operators leaves unchanged, consistent or not, be
a fixed point of the operator of the possibly founded atoms. Then, from every
region, the family's joint fixed point lies inside the joint fixed point of
that operator alone: the family makes at least the same atoms false. The
family may be for any class of interpretations.

Proof outline. The family's joint fixed point is one of its common fixed
points, so the operator leaves it unchanged, and it lies inside the region. The
operator's joint fixed point is the least such region (`joint_least`). -/
theorem containment (T R : Theory α) (rules : List (Producer α))
    (choices : List (ChoiceProducer α)) (covered : CoveredWithChoices T rules choices)
    {C : Family α} {family : List (RefinementOperator C)}
    (fixed : ∀ q, Algebra.Closed family q →
      (operator T R rules choices covered).narrow q = q)
    (r : Region α) :
    Inside (joint family r) (joint [operator T R rules choices covered] r) := by
  have closed :
      Algebra.Closed [operator T R rules choices covered] (joint family r) := by
    intro s listed
    obtain rfl : s = operator T R rules choices covered := List.mem_singleton.mp listed
    exact fixed (joint family r) (joint_closed family r)
  exact joint_least closed (joint_extensive family r)

end Zetesis.PossibleFoundedness

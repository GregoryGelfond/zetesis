import Zetesis.ReasonSoundness
import Zetesis.AssociativeWitnesses

/-!
# Original-theory Boolean reasons

These laws lift concrete classical rules into the existing assumption-cone
contract. `N` is the exact original-theory condition. Only signed input atoms
are assumptions; node truth and mutable counters are never new assumptions.
Rust event/owner correspondence is separate from these semantic laws.
-/
namespace Zetesis.UsedBooleanReasons

open Ferraris LearnedRegions RefuterReasons
universe u
variable {α : Type u}

/-- Every literal of the old complete cone occurs in the new complete cone. -/
def ConeIncludes (old new : List (Literal α)) : Prop :=
  ∀ literal, literal ∈ old → literal ∈ new

/-- Extra assumptions preserve a reason; incomplete union is not this premise. -/
theorem widen_reason {N fact : Atoms α → Prop} {old new : List (Literal α)}
    (sound : FactEntailed N old fact) (covered : ConeIncludes old new) :
    FactEntailed N new fact := by
  intro z theory assumptions
  exact sound z theory (fun literal member => assumptions literal (covered literal member))

/-- A semantic implication is established for every model of the exact theory. -/
def TheoryImplies (N before after : Atoms α → Prop) : Prop :=
  ∀ z, N z → before z → after z

/-- Reuse one complete reason through a proved semantic implication. -/
theorem transfer_reason {N before after : Atoms α → Prop} {cone : List (Literal α)}
    (sound : FactEntailed N cone before) (meaning : TheoryImplies N before after) :
    FactEntailed N cone after := by
  intro z theory assumptions
  exact meaning z theory (sound z theory assumptions)

/-- Both operand cones are retained when a rule requires two antecedents. -/
theorem pair_reason {N left right : Atoms α → Prop} {a b : List (Literal α)}
    (leftSound : FactEntailed N a left) (rightSound : FactEntailed N b right) :
    FactEntailed N (a ++ b) (fun z => left z ∧ right z) := by
  intro z theory assumptions
  exact ⟨leftSound z theory (fun literal member =>
    assumptions literal (List.mem_append.mpr (.inl member))),
    rightSound z theory (fun literal member =>
      assumptions literal (List.mem_append.mpr (.inr member)))⟩

/-- The node and atom occurrence have exactly the same original meaning. -/
def SameMeaning (N left right : Atoms α → Prop) : Prop :=
  ∀ z, N z → (left z ↔ right z)

/-- Positive occurrence transfer, also used by authenticated equal witness sets. -/
theorem equivalent_true_reason {N left right : Atoms α → Prop}
    {cone : List (Literal α)} (same : SameMeaning N left right)
    (sound : FactEntailed N cone left) : FactEntailed N cone right :=
  transfer_reason sound (fun z theory => (same z theory).mp)

/-- Negative occurrence transfer needs equivalence, not only one implication. -/
theorem equivalent_false_reason {N left right : Atoms α → Prop}
    {cone : List (Literal α)} (same : SameMeaning N left right)
    (sound : FactEntailed N cone (fun z => ¬ left z)) :
    FactEntailed N cone (fun z => ¬ right z) := by
  refine transfer_reason sound ?_
  intro z theory absent held
  exact absent ((same z theory).mpr held)

/-- A false antecedent alone makes its implication true. -/
theorem implication_of_false_left {N a b : Atoms α → Prop} {cone : List (Literal α)}
    (absent : FactEntailed N cone (fun z => ¬ a z)) :
    FactEntailed N cone (fun z => a z → b z) := by
  refine transfer_reason absent ?_
  intro z _ no yes
  exact False.elim (no yes)

/-- A true consequent alone makes its implication true. -/
theorem implication_of_true_right {N a b : Atoms α → Prop} {cone : List (Literal α)}
    (held : FactEntailed N cone b) : FactEntailed N cone (fun z => a z → b z) := by
  refine transfer_reason held ?_
  intro z _ yes _
  exact yes

/-- Refuting an implication requires both a true antecedent and false consequent. -/
theorem implication_false_reason {N a b : Atoms α → Prop}
    {left right : List (Literal α)} (held : FactEntailed N left a)
    (absent : FactEntailed N right (fun z => ¬ b z)) :
    FactEntailed N (left ++ right) (fun z => ¬ (a z → b z)) := by
  refine transfer_reason (pair_reason held absent) ?_
  intro z _ facts implication
  exact facts.2 (implication facts.1)

/-- Forward forcing requires the true implication and its true antecedent. -/
theorem implication_forward {N a b : Atoms α → Prop} {parent input : List (Literal α)}
    (implication : FactEntailed N parent (fun z => a z → b z))
    (held : FactEntailed N input a) : FactEntailed N (parent ++ input) b := by
  refine transfer_reason (pair_reason implication held) ?_
  intro z _ facts
  exact facts.1 facts.2

/-- Backward forcing requires the true implication and its false consequent. -/
theorem implication_backward {N a b : Atoms α → Prop} {parent input : List (Literal α)}
    (implication : FactEntailed N parent (fun z => a z → b z))
    (absent : FactEntailed N input (fun z => ¬ b z)) :
    FactEntailed N (parent ++ input) (fun z => ¬ a z) := by
  refine transfer_reason (pair_reason implication absent) ?_
  intro z _ facts held
  exact facts.2 (facts.1 held)

/-- A false implication forces its antecedent, from its own cone alone. -/
theorem false_implication_left {N a b : Atoms α → Prop} {cone : List (Literal α)}
    (absent : FactEntailed N cone (fun z => ¬ (a z → b z))) :
    FactEntailed N cone a := by
  classical
  refine transfer_reason absent ?_
  intro z _ no
  by_cases held : a z
  · exact held
  · exact False.elim (no (fun present => False.elim (held present)))

/-- A false implication forbids its consequent, from its own cone alone. -/
theorem false_implication_right {N a b : Atoms α → Prop} {cone : List (Literal α)}
    (absent : FactEntailed N cone (fun z => ¬ (a z → b z))) :
    FactEntailed N cone (fun z => ¬ b z) := by
  refine transfer_reason absent ?_
  intro z _ no held
  exact no (fun _ => held)

/-- The exact listed leaves express the root's disjunctive meaning. This covers
ordinary and authenticated expanded/ordinal chains, never an incomplete walk. -/
def DisjunctionMeaning (N root : Atoms α → Prop) (meaning : Nat → Atoms α → Prop)
    (leaves : List Nat) : Prop :=
  ∀ z, N z → (root z ↔ ∃ leaf ∈ leaves, meaning leaf z)

/-- The exact listed leaves express the root's conjunctive meaning. -/
def ConjunctionMeaning (N root : Atoms α → Prop) (meaning : Nat → Atoms α → Prop)
    (leaves : List Nat) : Prop :=
  ∀ z, N z → (root z ↔ ∀ leaf ∈ leaves, meaning leaf z)

/-- One absorbing witness suffices for a disjunction. -/
theorem disjunction_witness {N root : Atoms α → Prop} {meaning : Nat → Atoms α → Prop}
    {leaves : List Nat} {leaf : Nat} {cone : List (Literal α)}
    (chain : DisjunctionMeaning N root meaning leaves) (member : leaf ∈ leaves)
    (held : FactEntailed N cone (meaning leaf)) : FactEntailed N cone root := by
  refine transfer_reason held ?_
  intro z theory witness
  exact (chain z theory).mpr ⟨leaf, member, witness⟩

/-- A complete all-neutral cone forbids a disjunction. A counter alone cannot
supply this premise, including when notifications remain queued. -/
theorem disjunction_all_false {N root : Atoms α → Prop} {meaning : Nat → Atoms α → Prop}
    {leaves : List Nat} {cone : List (Literal α)}
    (chain : DisjunctionMeaning N root meaning leaves)
    (absent : FactEntailed N cone (fun z => ∀ leaf ∈ leaves, ¬ meaning leaf z)) :
    FactEntailed N cone (fun z => ¬ root z) := by
  refine transfer_reason absent ?_
  intro z theory all held
  obtain ⟨leaf, member, witness⟩ := (chain z theory).mp held
  exact all leaf member witness

/-- A false disjunction forces each member false from the root cone alone. -/
theorem disjunction_down {N root : Atoms α → Prop} {meaning : Nat → Atoms α → Prop}
    {leaves : List Nat} {leaf : Nat} {cone : List (Literal α)}
    (chain : DisjunctionMeaning N root meaning leaves) (member : leaf ∈ leaves)
    (absent : FactEntailed N cone (fun z => ¬ root z)) :
    FactEntailed N cone (fun z => ¬ meaning leaf z) := by
  refine transfer_reason absent ?_
  intro z theory no held
  exact no ((chain z theory).mpr ⟨leaf, member, held⟩)

/-- Unit propagation uses the required root and every excluding sibling. The
same node ID at repeated positions does not create an independent assumption. -/
theorem disjunction_unit {N root : Atoms α → Prop} {meaning : Nat → Atoms α → Prop}
    {leaves : List Nat} {target : Nat} {parent siblings : List (Literal α)}
    (chain : DisjunctionMeaning N root meaning leaves)
    (held : FactEntailed N parent root)
    (excluded : FactEntailed N siblings
      (fun z => ∀ leaf ∈ leaves, leaf ≠ target → ¬ meaning leaf z)) :
    FactEntailed N (parent ++ siblings) (meaning target) := by
  refine transfer_reason (pair_reason held excluded) ?_
  intro z theory facts
  obtain ⟨leaf, member, witness⟩ := (chain z theory).mp facts.1
  by_cases same : leaf = target
  · simpa only [same] using witness
  · exact False.elim (facts.2 leaf member same witness)

/-- All held leaves force a conjunction. -/
theorem conjunction_all_true {N root : Atoms α → Prop} {meaning : Nat → Atoms α → Prop}
    {leaves : List Nat} {cone : List (Literal α)}
    (chain : ConjunctionMeaning N root meaning leaves)
    (held : FactEntailed N cone (fun z => ∀ leaf ∈ leaves, meaning leaf z)) :
    FactEntailed N cone root :=
  transfer_reason held (fun z theory => (chain z theory).mpr)

/-- One false witness forbids a conjunction. -/
theorem conjunction_witness {N root : Atoms α → Prop} {meaning : Nat → Atoms α → Prop}
    {leaves : List Nat} {leaf : Nat} {cone : List (Literal α)}
    (chain : ConjunctionMeaning N root meaning leaves) (member : leaf ∈ leaves)
    (absent : FactEntailed N cone (fun z => ¬ meaning leaf z)) :
    FactEntailed N cone (fun z => ¬ root z) := by
  refine transfer_reason absent ?_
  intro z theory no held
  exact no ((chain z theory).mp held leaf member)

/-- A held conjunction forces each member from the root cone alone. -/
theorem conjunction_down {N root : Atoms α → Prop} {meaning : Nat → Atoms α → Prop}
    {leaves : List Nat} {leaf : Nat} {cone : List (Literal α)}
    (chain : ConjunctionMeaning N root meaning leaves) (member : leaf ∈ leaves)
    (held : FactEntailed N cone root) : FactEntailed N cone (meaning leaf) :=
  transfer_reason held (fun z theory rootTrue => (chain z theory).mp rootTrue leaf member)

/-- The dual unit rule retains root failure and every held sibling. -/
theorem conjunction_unit {N root : Atoms α → Prop} {meaning : Nat → Atoms α → Prop}
    {leaves : List Nat} {target : Nat} {parent siblings : List (Literal α)}
    (chain : ConjunctionMeaning N root meaning leaves)
    (absent : FactEntailed N parent (fun z => ¬ root z))
    (held : FactEntailed N siblings
      (fun z => ∀ leaf ∈ leaves, leaf ≠ target → meaning leaf z)) :
    FactEntailed N (parent ++ siblings) (fun z => ¬ meaning target z) := by
  refine transfer_reason (pair_reason absent held) ?_
  intro z theory facts targetTrue
  apply facts.1 ((chain z theory).mpr ?_)
  intro leaf member
  by_cases same : leaf = target
  · simpa only [same] using targetTrue
  · exact facts.2 leaf member same

/-- An original constraint root is an axiom only of its exact theory. -/
theorem original_root (theory : Theory α) (root : Formula α) (member : root ∈ theory) :
    FactEntailed (fun z => Models z theory) [] (fun z => Satisfies z root) := by
  apply root_reason
  intro z model
  exact model root member

/-- Falsum is false without input assumptions, independent of any root set. -/
theorem falsum_reason (N : Atoms α → Prop) :
    FactEntailed N [] (fun z => ¬ Satisfies z Formula.bot) := by
  apply root_reason
  intro z _ impossible
  exact impossible

/-- Authenticated leaf inclusion, not a hash, count, or a partial cone walk. -/
def LeafInclusion (small large : List Nat) : Prop :=
  ∀ leaf, leaf ∈ small → leaf ∈ large

/-- The truth direction used by nested ordinal witness columns. The reverse
false direction follows by contraposition, retaining the source cone alone. -/
theorem disjunction_included {N smallRoot largeRoot : Atoms α → Prop}
    {meaning : Nat → Atoms α → Prop} {small large : List Nat}
    (smallMeaning : DisjunctionMeaning N smallRoot meaning small)
    (largeMeaning : DisjunctionMeaning N largeRoot meaning large)
    (included : LeafInclusion small large) : TheoryImplies N smallRoot largeRoot := by
  intro z theory held
  obtain ⟨leaf, member, witness⟩ := (smallMeaning z theory).mp held
  exact (largeMeaning z theory).mpr ⟨leaf, included leaf member, witness⟩

/-- Sound contraposition transfers negative facts along authenticated implications. -/
theorem contrapositive_reason {N small large : Atoms α → Prop}
    {cone : List (Literal α)} (included : TheoryImplies N small large)
    (absent : FactEntailed N cone (fun z => ¬ large z)) :
    FactEntailed N cone (fun z => ¬ small z) := by
  refine transfer_reason absent ?_
  intro z theory no held
  exact no (included z theory held)

/-- Exact equal witness sets establish both truth directions. Multiplicity is
irrelevant for disjunction semantics, but membership must be fully checked. -/
theorem equal_disjunctions {N leftRoot rightRoot : Atoms α → Prop}
    {meaning : Nat → Atoms α → Prop} {left right : List Nat}
    (leftMeaning : DisjunctionMeaning N leftRoot meaning left)
    (rightMeaning : DisjunctionMeaning N rightRoot meaning right)
    (forward : LeafInclusion left right) (backward : LeafInclusion right left) :
    SameMeaning N leftRoot rightRoot := by
  intro z theory
  exact ⟨disjunction_included leftMeaning rightMeaning forward z theory,
    disjunction_included rightMeaning leftMeaning backward z theory⟩

end Zetesis.UsedBooleanReasons

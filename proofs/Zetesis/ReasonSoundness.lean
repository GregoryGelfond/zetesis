import Zetesis.LeafRefinement

/-!
# Sound assumption cones for original-theory refutation

The named premises are obligations of each Rust hook. The laws connect complete
fact reasons to the existing refutation and ledger-row contracts; they do not
certify concrete log storage, closure traversal or threshold implementation.
-/

namespace Zetesis.RefuterReasons

open LearnedRegions

universe u v
variable {α : Type u}

/-- A fact is entailed by the theory condition N and a finite assumption cone. -/
def FactEntailed (N : Atoms α → Prop) (core : List (Literal α))
    (fact : Atoms α → Prop) : Prop :=
  ∀ z, N z → (∀ l ∈ core, Holds z l) → fact z

/-- Original region decisions enter the log as assumptions, not axioms. -/
theorem assumption_reason (N : Atoms α → Prop) (l : Literal α) :
    FactEntailed N [l] (fun z => Holds z l) := by
  intro z _ all
  exact all l (List.mem_singleton_self l)

/-- Roots may be axioms only when they follow from this log's exact N. -/
theorem root_reason {N fact : Atoms α → Prop}
    (rootNecessary : ∀ z, N z → fact z) : FactEntailed N [] fact := by
  intro z hN _
  exact rootNecessary z hN

/-- Every antecedent's complete assumption cone must be covered. A missing
hook cannot supply antecedentSound, and an interrupted union cannot supply
covered. Neither is represented by an empty/axiomatic cone. -/
theorem rule_reason {ι : Type v} {N conclusion : Atoms α → Prop}
    (antecedent : ι → Atoms α → Prop) (cone : ι → List (Literal α))
    (output : List (Literal α))
    (antecedentSound : ∀ i, FactEntailed N (cone i) (antecedent i))
    (covered : ∀ i l, l ∈ cone i → l ∈ output)
    (ruleSound : ∀ z, N z → (∀ i, antecedent i z) → conclusion z) :
    FactEntailed N output conclusion := by
  intro z hN all
  apply ruleSound z hN
  intro i
  exact antecedentSound i z hN (fun l listed => all l (covered i l listed))

/-- Concrete Boolean hook: a held implication and held antecedent entail its
consequent. Both complete cones are necessary, even when propagation cached a
counter or one of the two facts was learned in an earlier queue event. -/
theorem implication_forward_reason {N : Atoms α → Prop}
    {a b : Ferraris.Formula α} {ca cb : List (Literal α)}
    (implication : FactEntailed N ca (fun z => Ferraris.Satisfies z (.imp a b)))
    (antecedent : FactEntailed N cb (fun z => Ferraris.Satisfies z a)) :
    FactEntailed N (ca ++ cb) (fun z => Ferraris.Satisfies z b) := by
  intro z hN all
  have imp : Ferraris.Satisfies z a → Ferraris.Satisfies z b := implication z hN (fun l listed => all l (List.mem_append.mpr (.inl listed)))
  have holds : Ferraris.Satisfies z a := antecedent z hN (fun l listed => all l (List.mem_append.mpr (.inr listed)))
  exact imp holds

/-- A contradiction needs both opposed derivations, not merely the new one. -/
theorem opposed_reasons {N fact : Atoms α → Prop} {yes no : List (Literal α)}
    (positive : FactEntailed N yes fact)
    (negative : FactEntailed N no (fun z => ¬ fact z)) :
    FactEntailed N (yes ++ no) (fun _ => False) := by
  intro z hN all
  have pos : fact z := positive z hN (fun l listed => all l (List.mem_append.mpr (.inl listed)))
  have neg : ¬ fact z := negative z hN (fun l listed => all l (List.mem_append.mpr (.inr listed)))
  exact neg pos

/-- A complete contradictory derivation establishes precisely the existing
leaf/ledger core premise. The unlogged probe alone does not establish this. -/
theorem contradiction_core {N : Atoms α → Prop} {core : List (Literal α)}
    (completeContradiction : FactEntailed N core (fun _ => False)) :
    LeafRefinement.CoreEntailed N core := by
  intro z hN all
  exact completeContradiction z hN all

/-- The core is usable only for a region that decides its assumptions. -/
theorem used_refutes {valid N : Atoms α → Prop} {core : List (Literal α)}
    (necessary : LeafRefinement.Necessary valid N)
    (completeContradiction : FactEntailed N core (fun _ => False))
    {region : Region α} (decided : ∀ l ∈ core, Decides region l) :
    ∀ z, region.Contains z → ¬ valid z :=
  LeafRefinement.learned_refutes necessary
    (contradiction_core completeContradiction) decided

/-- Existing row owner and representation, with class necessity explicit.
No new ledger or membership certificate follows from this proposition. -/
theorem used_row {valid N : Atoms α → Prop} {l : Literal α}
    {rest : List (Literal α)} (necessary : LeafRefinement.Necessary valid N)
    (completeContradiction : FactEntailed N (l :: rest) (fun _ => False)) :
    RowOf valid rest [negate l] :=
  LeafRefinement.core_row_valid necessary
    (contradiction_core completeContradiction)

end Zetesis.RefuterReasons

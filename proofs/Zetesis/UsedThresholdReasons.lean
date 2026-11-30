import Zetesis.UsedBooleanReasons
import Zetesis.ThresholdResidues
import Zetesis.ThresholdCapacity

/-!
# Complete mask and arithmetic cones

The existing threshold laws prove the numerical rules. This module shows which
complete assumption cones those rules consume. A row-local mask must retain all
true and false facts it uses; unknown bits impose no assumption. Mutable lower
and upper requirement cones are independent inputs, copied before replacement.
Machine sums and row representation remain separate obligations.
-/
namespace Zetesis.UsedThresholdReasons
open Ferraris LearnedRegions RefuterReasons UsedBooleanReasons
open ThresholdReduct ThresholdPropagation ThresholdResidues
universe u v
variable {α : Type u} {β : Type v}

/-- All positive lower and negative upper facts refer to this complete output
cone. For a row-local mask, other indices can use lower=false and upper=true. -/
def MaskReasons (N : Atoms α → Prop) (cone : List (Literal α))
    (actual : Atoms α → β → Bool) (lower upper : β → Bool) : Prop :=
  (∀ index, lower index = true →
    FactEntailed N cone (fun z => actual z index = true)) ∧
  (∀ index, upper index = false →
    FactEntailed N cone (fun z => actual z index = false))

/-- Complete positive/negative mask reasons establish the exact compatibility
premise of the existing arithmetic laws. Unknown conditions stay unrestricted. -/
theorem mask_compatible {N : Atoms α → Prop} {cone : List (Literal α)}
    {actual : Atoms α → β → Bool} {lower upper : β → Bool}
    (reasons : MaskReasons N cone actual lower upper) :
    FactEntailed N cone (fun z => Compatible lower upper (actual z)) := by
  intro z theory assumptions
  constructor
  · intro index held
    exact reasons.1 index held z theory assumptions
  · intro index held
    cases truth : upper index with
    | true => rfl
    | false =>
      have absent : actual z index = false := reasons.2 index truth z theory assumptions
      simp only [absent, Bool.false_eq_true] at held

/-- Processed sums may lag current bits. Conservative weaker readings remain
sound and need no premise treating pending notifications as already processed. -/
theorem processed_bounds {N : Atoms α → Prop} {cone : List (Literal α)}
    {actual : Atoms α → β → Bool} {lower upper : β → Bool}
    (inputs : List (Nat × β)) (known possible : Nat)
    (reasons : MaskReasons N cone actual lower upper)
    (knownBelow : known ≤ maskedSum lower inputs)
    (possibleAbove : maskedSum upper inputs ≤ possible) :
    FactEntailed N cone (fun z => known ≤ maskedSum (actual z) inputs ∧
      maskedSum (actual z) inputs ≤ possible) := by
  refine transfer_reason (mask_compatible reasons) ?_
  intro z _ compatible
  have bounds : maskedSum lower inputs ≤ maskedSum (actual z) inputs ∧
      maskedSum (actual z) inputs ≤ maskedSum upper inputs :=
    sum_bounds lower upper (actual z) inputs compatible
  exact ⟨Nat.le_trans knownBelow bounds.1, Nat.le_trans bounds.2 possibleAbove⟩

/-- Required lower bound and complete mask cone force a grouped condition true. -/
theorem forced_true [DecidableEq β] {N : Atoms α → Prop}
    {maskCone requirement : List (Literal α)} {actual : Atoms α → β → Bool}
    (lower upper : β → Bool) (inputs : List (Nat × β)) (bound : Nat) (condition : β)
    (masks : MaskReasons N maskCone actual lower upper)
    (required : FactEntailed N requirement (fun z => bound ≤ maskedSum (actual z) inputs))
    (essential : maskedSum (assign upper condition false) inputs < bound) :
    FactEntailed N (maskCone ++ requirement) (fun z => actual z condition = true) := by
  refine transfer_reason (pair_reason (mask_compatible masks) required) ?_
  intro z _ facts
  exact condition_required_true lower upper (actual z) inputs bound condition
    facts.1 facts.2 essential

/-- Forbidden upper bound and complete mask cone force a grouped condition false. -/
theorem forced_false [DecidableEq β] {N : Atoms α → Prop}
    {maskCone requirement : List (Literal α)} {actual : Atoms α → β → Bool}
    (lower upper : β → Bool) (inputs : List (Nat × β)) (bound : Nat) (condition : β)
    (masks : MaskReasons N maskCone actual lower upper)
    (forbidden : FactEntailed N requirement (fun z => maskedSum (actual z) inputs < bound))
    (decisive : bound ≤ maskedSum (assign lower condition true) inputs) :
    FactEntailed N (maskCone ++ requirement) (fun z => actual z condition = false) := by
  refine transfer_reason (pair_reason (mask_compatible masks) forbidden) ?_
  intro z _ facts
  exact condition_required_false lower upper (actual z) inputs bound condition
    facts.1 facts.2 decisive

/-- Residual contradiction consumes BOTH requirements and the complete mask
snapshot. Divisibility is over every remaining coefficient, including repeats. -/
theorem residue_conflict {N : Atoms α → Prop} {maskCone requirement : List (Literal α)}
    {actual : Atoms α → β → Bool} (lower upper : β → Bool) (inputs : List (Nat × β))
    (divisor low high : Nat) (masks : MaskReasons N maskCone actual lower upper)
    (within : FactEntailed N requirement (fun z => low ≤ maskedSum (actual z) inputs ∧
      maskedSum (actual z) inputs < high))
    (divides : ∀ entry ∈ remaining lower upper inputs, divisor ∣ entry.1)
    (excluded : ∀ remainder : Nat, ¬ (low ≤ maskedSum lower inputs + divisor * remainder ∧
      maskedSum lower inputs + divisor * remainder < high)) :
    FactEntailed N (maskCone ++ requirement) (fun _ => False) := by
  refine transfer_reason (pair_reason (mask_compatible masks) within) ?_
  intro z _ facts
  exact interval_refuted lower upper (actual z) inputs divisor low high
    facts.1 divides excluded facts.2

/-- Residual false-branch exclusion forces true with the same complete masks
and interval requirements. No independent-conditions satisfiability is inferred. -/
theorem residue_true [DecidableEq β] {N : Atoms α → Prop}
    {maskCone requirement : List (Literal α)} {actual : Atoms α → β → Bool}
    (lower upper : β → Bool) (inputs : List (Nat × β))
    (condition : β) (divisor low high : Nat)
    (masks : MaskReasons N maskCone actual lower upper)
    (within : FactEntailed N requirement (fun z => low ≤ maskedSum (actual z) inputs ∧
      maskedSum (actual z) inputs < high))
    (divides : ∀ entry ∈ remaining lower (assign upper condition false) inputs, divisor ∣ entry.1)
    (excluded : ∀ remainder : Nat, ¬ (low ≤ maskedSum lower inputs + divisor * remainder ∧
      maskedSum lower inputs + divisor * remainder < high ∧
      maskedSum lower inputs + divisor * remainder ≤
        maskedSum (assign upper condition false) inputs)) :
    FactEntailed N (maskCone ++ requirement) (fun z => actual z condition = true) := by
  refine transfer_reason (pair_reason (mask_compatible masks) within) ?_
  intro z _ facts
  exact condition_required_true_by_residue lower upper (actual z) inputs condition
    divisor low high facts.1 facts.2 divides excluded

/-- Residual true-branch exclusion forces false, retaining both interval bounds. -/
theorem residue_false [DecidableEq β] {N : Atoms α → Prop}
    {maskCone requirement : List (Literal α)} {actual : Atoms α → β → Bool}
    (lower upper : β → Bool) (inputs : List (Nat × β))
    (condition : β) (divisor low high : Nat)
    (masks : MaskReasons N maskCone actual lower upper)
    (within : FactEntailed N requirement (fun z => low ≤ maskedSum (actual z) inputs ∧
      maskedSum (actual z) inputs < high))
    (divides : ∀ entry ∈ remaining (assign lower condition true) upper inputs, divisor ∣ entry.1)
    (excluded : ∀ remainder : Nat, ¬ (low ≤
        maskedSum (assign lower condition true) inputs + divisor * remainder ∧
      maskedSum (assign lower condition true) inputs + divisor * remainder < high ∧
      maskedSum (assign lower condition true) inputs + divisor * remainder ≤ maskedSum upper inputs)) :
    FactEntailed N (maskCone ++ requirement) (fun z => actual z condition = false) := by
  refine transfer_reason (pair_reason (mask_compatible masks) within) ?_
  intro z _ facts
  exact condition_required_false_by_residue lower upper (actual z) inputs condition
    divisor low high facts.1 facts.2 divides excluded

end Zetesis.UsedThresholdReasons

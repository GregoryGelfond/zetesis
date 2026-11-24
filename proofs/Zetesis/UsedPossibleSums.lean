import Zetesis.UsedBooleanReasons
import Zetesis.AggregateAssignment

/-!
# Reasons from the existing bounded possible-sum law

Reuse the repository's finite nonnegative include/exclude coverage, including
per-step clipping. Correlated actual conditions select only some independent
choices, so absence refutes but presence never certifies a model. The exact
known-plus-undecided selection correspondence belongs to the complete mask cone.
Rust bit operations and completed interval coverage remain implementation
obligations.
-/
namespace Zetesis.UsedPossibleSums
open Ferraris LearnedRegions RefuterReasons UsedBooleanReasons AggregateAssignment
universe u
variable {α : Type u}

/-- Every admitted contribution is nonnegative; required by clipped coverage. -/
def NonnegativeWeights (weights : List Int) : Prop :=
  ∀ weight ∈ weights, 0 ≤ weight

/-- The complete original row sum is the known base plus exactly the selected
undecided contributions. The mask cone must justify known/false classifications;
this is not permission to discard an unknown source contribution. -/
def SelectionDecomposition (N : Atoms α → Prop) (cone : List (Literal α))
    (sum : Atoms α → Int) (weights : List Int) (selected : Atoms α → Nat → Bool)
    (known : Int) : Prop :=
  FactEntailed N cone (fun z => sum z = known + selectedSum weights (selected z))

/-- A completed bounded independent-sum set misses the entire required interval. -/
def ExcludedInterval (weights : List Int) (known lower upper : Int) : Prop :=
  ∀ value ∈ boundedSums (upper - known - 1) weights,
    ¬ (lower ≤ known + value ∧ known + value < upper)

/-- Both transported interval requirements and complete mask decomposition
refute a model only after bounded set absence is established. The finite coverage
argument is the existing AggregateAssignment theorem, not a new decoder or an
assumed whole-row contradiction. Allocation/refusal or an early possible hit
cannot supply ExcludedInterval and must decline this reason. -/
theorem possible_sums_conflict {N : Atoms α → Prop}
    {maskCone requirement : List (Literal α)} {sum : Atoms α → Int}
    (weights : List Int) (selected : Atoms α → Nat → Bool) (known lower upper : Int)
    (nonnegative : NonnegativeWeights weights)
    (decomposition : SelectionDecomposition N maskCone sum weights selected known)
    (within : FactEntailed N requirement (fun z => lower ≤ sum z ∧ sum z < upper))
    (excluded : ExcludedInterval weights known lower upper) :
    FactEntailed N (maskCone ++ requirement) (fun _ => False) := by
  refine transfer_reason (pair_reason decomposition within) ?_
  intro z _ facts
  have impossible : ¬ (lower ≤ known + selectedSum weights (selected z) ∧
      known + selectedSum weights (selected z) < upper) :=
    bounded_sum_interval_refuted weights (selected z) known lower upper nonnegative excluded
  exact impossible (by simpa only [← facts.1] using facts.2)

end Zetesis.UsedPossibleSums

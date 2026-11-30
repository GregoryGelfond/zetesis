import Std.Tactic
import Init.Data.Nat.Lemmas

/-!
# Binary capacity and doubling depth

The ceiling base-two logarithm is expressed using the pinned library's floor
logarithm. These laws establish its capacity interpretation and the exact split
between four binary-insertion levels, six in-block merge levels, and all later
levels. No Rust leading-zero primitive is asserted equivalent by this module.
-/

namespace Zetesis.NativeSortDepth

/-- Least binary exponent covering a finite population; zero and one need no
comparison layer. This definition is over natural numbers. -/
def ceilLog (count : Nat) : Nat :=
  if count ≤ 1 then 0 else (count - 1).log2 + 1

/-- The defining capacity interpretation, including empty and singleton input.
For larger counts, the pinned `Nat.log2_lt` law supplies both directions. -/
theorem ceilLog_le_iff (count depth : Nat) :
    ceilLog count ≤ depth ↔ count ≤ 2 ^ depth := by
  by_cases small : count ≤ 1
  · have capacity : 1 ≤ 2 ^ depth := Nat.one_le_pow depth 2 (by decide)
    simp only [ceilLog, if_pos small]
    omega
  · have positive : count - 1 ≠ 0 := by omega
    have floorLaw : (count - 1).log2 < depth ↔ count - 1 < 2 ^ depth :=
      Nat.log2_lt positive
    simp only [ceilLog, if_neg small]
    omega

/-- The chosen depth always supplies enough binary capacity. -/
theorem population_fits (count : Nat) : count ≤ 2 ^ ceilLog count :=
  (ceilLog_le_iff count (ceilLog count)).mp (Nat.le_refl _)

/-- An input subpopulation cannot require a larger covering exponent. -/
theorem ceilLog_monotone (smaller larger : Nat) (included : smaller ≤ larger) :
    ceilLog smaller ≤ ceilLog larger := by
  apply (ceilLog_le_iff smaller (ceilLog larger)).mpr
  exact Nat.le_trans included (population_fits larger)

/-- A doubling merge pass is active precisely below the covering exponent. -/
theorem active_width_iff (count exponent : Nat) :
    2 ^ exponent < count ↔ exponent < ceilLog count := by
  have covered : ceilLog count ≤ exponent ↔ count ≤ 2 ^ exponent :=
    ceilLog_le_iff count exponent
  omega

/-- The insertion run has exactly four binary capacity levels. -/
theorem run_depth : ceilLog 16 = 4 := by decide

/-- The fixed parallel block has exactly ten binary capacity levels. -/
theorem block_depth : ceilLog 1024 = 10 := by decide

/-- Insertion, in-block merge and cross-block merge depths partition every
covering exponent, including values below four and between four and ten. -/
theorem depth_partition (depth : Nat) :
    min 4 depth + min 6 (depth - 4) + (depth - 10) = depth := by
  omega

/-- Any run fitting both sixteen entries and the whole input fits the smaller
of their binary capacities. This gives the sharp small-input base case. -/
theorem run_capacity (run count : Nat) (withinRun : run ≤ 16)
    (withinInput : run ≤ count) : run ≤ 2 ^ min 4 (ceilLog count) := by
  by_cases fourFits : 4 ≤ ceilLog count
  · simpa only [Nat.min_eq_left fourFits] using withinRun
  · have smaller : ceilLog count ≤ 4 := by omega
    rw [Nat.min_eq_right smaller]
    exact Nat.le_trans withinInput (population_fits count)

end Zetesis.NativeSortDepth

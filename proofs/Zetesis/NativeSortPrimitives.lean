import Zetesis.LogDepth
import Zetesis.StorageOwners

/-!
# Comparison counts for binary insertion and two-run merging

A Boolean records one comparator result: in binary insertion `true` moves the
high endpoint to the middle; in merging it selects the left input. A finite
trace may end early, representing a typed control refusal before another
comparison. Both primitives stop at their actual structural empty boundary.

The proofs allow every sequence of comparator results. They therefore do not
need total-order or input-sortedness premises to bound the number of returned
comparisons. Such semantic premises are still needed to establish sorting.
The models count returning comparisons, exclude panic/unwind, and do not claim
that a user comparator itself has bounded latency.
-/

namespace Zetesis.NativeSortPrimitives

open NativeSortDepth

/-- Comparisons in one insertion search. Each result changes the remaining
interval exactly as `low/high/middle` does; an empty trace stops immediately. -/
def binary (length : Nat) : List Bool → Nat
  | [] => 0
  | branch :: rest =>
    if length = 0 then 0 else
      1 + binary (if branch then length / 2 else length - length / 2 - 1) rest

/-- A binary search interval has fewer positions than this binary capacity. -/
def IntervalFits (length depth : Nat) : Prop := length < 2 ^ depth

/-- Both possible next intervals fit the preceding capacity level. This is
interval arithmetic, not an assumed bound on the whole search. -/
theorem binary_halves (length depth : Nat)
    (fits : IntervalFits length (depth + 1)) :
    IntervalFits (length / 2) depth ∧
      IntervalFits (length - length / 2 - 1) depth := by
  have capacity : length < 2 ^ depth * 2 := by
    simpa only [IntervalFits, Nat.pow_succ] using fits
  constructor <;> unfold IntervalFits <;> omega

/-- Every successful or interrupted binary-search trace uses at most `depth`
comparisons when its initial interval fits that capacity. Induct on depth;
a returning comparison halves the interval before the next comparison. -/
theorem binary_bound (depth length : Nat) (choices : List Bool)
    (fits : IntervalFits length depth) : binary length choices ≤ depth := by
  induction depth generalizing length choices with
  | zero =>
    have empty : length = 0 := by simpa [IntervalFits] using fits
    cases choices <;> simp [binary, empty]
  | succ depth induction =>
    cases choices with
    | nil => simp [binary]
    | cons branch rest =>
      by_cases empty : length = 0
      · simp [binary, empty]
      · have halves : IntervalFits (length / 2) depth ∧
            IntervalFits (length - length / 2 - 1) depth :=
          binary_halves length depth fits
        cases branch with
        | false =>
          have remaining : binary (length - length / 2 - 1) rest ≤ depth :=
            induction _ rest halves.2
          simpa [binary, empty, Nat.add_comm] using Nat.add_le_add_left remaining 1
        | true =>
          have remaining : binary (length / 2) rest ≤ depth :=
            induction _ rest halves.1
          simpa [binary, empty, Nat.add_comm] using Nat.add_le_add_left remaining 1

/-- Binary insertion attempts each preceding prefix of a run in source order.
Each prefix has its own finite trace, allowing cancellation partway through a
run or before any later insertion. -/
def insertion (size : Nat) (choices : Nat → List Bool) : Nat :=
  ((List.range size).map (fun preceding => binary preceding (choices preceding))).sum

/-- A run fitting one binary capacity uses at most one such depth per entry.
The result includes partial runs and interrupted individual insertion searches. -/
theorem insertion_bound (size depth : Nat) (choices : Nat → List Bool)
    (fits : size ≤ 2 ^ depth) : insertion size choices ≤ size * depth := by
  have each : ∀ comparisons ∈
      (List.range size).map (fun preceding => binary preceding (choices preceding)),
      comparisons ≤ depth := by
    intro comparisons member
    rcases List.mem_map.mp member with ⟨preceding, inRange, same⟩
    have precedingSmall : preceding < size := List.mem_range.mp inRange
    have interval : IntervalFits preceding depth := Nat.lt_of_lt_of_le precedingSmall fits
    rw [← same]
    exact binary_bound depth preceding (choices preceding) interval
  have total :
      ((List.range size).map (fun preceding => binary preceding (choices preceding))).sum ≤
      ((List.range size).map (fun preceding => binary preceding (choices preceding))).length *
        depth := StorageOwners.sum_within_reservations _ depth each
  simpa [insertion] using total

/-- Comparisons in a two-run merge. A returned comparison consumes exactly one
input occurrence; exhausted input sides and ended control traces compare no more. -/
def merge (left right : Nat) : List Bool → Nat
  | [] => 0
  | branch :: rest =>
    if left = 0 ∨ right = 0 then 0 else
      1 + if branch then merge (left - 1) right rest else merge left (right - 1) rest

/-- The merge cannot return more comparisons than there are input occurrences.
Induct on the returned-result trace; each branch decreases the remaining sum. -/
theorem merge_bound (left right : Nat) (choices : List Bool) :
    merge left right choices ≤ left + right := by
  induction choices generalizing left right with
  | nil => simp [merge]
  | cons branch rest induction =>
    by_cases exhausted : left = 0 ∨ right = 0
    · simp [merge, exhausted]
    · have leftPositive : 0 < left := by omega
      have rightPositive : 0 < right := by omega
      cases branch with
      | false =>
        have remaining : merge left (right - 1) rest ≤ left + (right - 1) :=
          induction left (right - 1)
        simp only [merge, if_neg exhausted, Bool.false_eq_true, ↓reduceIte]
        omega
      | true =>
        have remaining : merge (left - 1) right rest ≤ (left - 1) + right :=
          induction (left - 1) right
        simp only [merge, if_neg exhausted, ↓reduceIte]
        omega

end Zetesis.NativeSortPrimitives

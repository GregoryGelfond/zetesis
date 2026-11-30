import Zetesis.NativeSortPrimitives

/-!
# Disjoint fixed-width sort chunks

This is a natural-number model of contiguous `chunks`/`chunks_mut`: each step
removes the smaller of the fixed width and remaining population. The structural
fuel is initially the population, so every positive-width chunk consumes at
least one fuel unit. The proved sum and member bounds include partial final
chunks, zero input and widths larger than the input.

Costs retain their task ordinal. The summation law derives a whole-population
bound from the already proved per-chunk primitive bound; it does not assume a
whole-layer comparison ceiling.
-/

namespace Zetesis.NativeSortChunks

open NativeSortPrimitives

/-- Fuel-bounded construction of contiguous chunk sizes. -/
def sizesFuel (width : Nat) : Nat → Nat → List Nat
  | 0, _ => []
  | fuel + 1, remaining =>
    if remaining = 0 then [] else
      min width remaining :: sizesFuel width fuel (remaining - min width remaining)

/-- Chunk sizes for one complete population. -/
def sizes (width count : Nat) : List Nat := sizesFuel width count count

/-- A chunk width represents at least one input occurrence. -/
def PositiveWidth (width : Nat) : Prop := 0 < width

/-- The structural fuel covers all remaining input occurrences. -/
def EnoughFuel (remaining fuel : Nat) : Prop := remaining ≤ fuel

/-- Positive-width chunking preserves the complete population sum. -/
theorem sizesFuel_sum (width fuel remaining : Nat)
    (positive : PositiveWidth width) (enough : EnoughFuel remaining fuel) :
    (sizesFuel width fuel remaining).sum = remaining := by
  induction fuel generalizing remaining with
  | zero =>
    have empty : remaining = 0 := by unfold EnoughFuel at enough; omega
    simp [sizesFuel, empty]
  | succ fuel induction =>
    by_cases empty : remaining = 0
    · simp [sizesFuel, empty]
    · have widthPositive : 0 < width := positive
      have chunkPositive : 0 < min width remaining := by omega
      have chunkFits : min width remaining ≤ remaining := Nat.min_le_right _ _
      have restFits : EnoughFuel (remaining - min width remaining) fuel := by
        unfold EnoughFuel at enough ⊢
        omega
      have rest : (sizesFuel width fuel (remaining - min width remaining)).sum =
          remaining - min width remaining := induction _ restFits
      simp only [sizesFuel, if_neg empty, List.sum_cons, rest]
      omega

/-- A complete partition has exactly the original population, without rounding
up its partial final chunk to the fixed width. -/
theorem sizes_sum (width count : Nat) (positive : PositiveWidth width) :
    (sizes width count).sum = count :=
  sizesFuel_sum width count count positive (Nat.le_refl _)

/-- Every constructed chunk fits both its fixed width and the original remaining
population. This remains true even if fuel were too small to finish. -/
theorem sizesFuel_member (width fuel remaining size : Nat)
    (member : size ∈ sizesFuel width fuel remaining) :
    size ≤ width ∧ size ≤ remaining := by
  induction fuel generalizing remaining with
  | zero => simp [sizesFuel] at member
  | succ fuel induction =>
    by_cases empty : remaining = 0
    · simp [sizesFuel, empty] at member
    · simp only [sizesFuel, if_neg empty, List.mem_cons] at member
      rcases member with same | later
      · subst size
        exact ⟨Nat.min_le_left _ _, Nat.min_le_right _ _⟩
      · have tail : size ≤ width ∧ size ≤ remaining - min width remaining :=
          induction _ later
        exact ⟨tail.1, Nat.le_trans tail.2 (Nat.sub_le _ _)⟩

/-- Every complete-partition chunk fits its width and its whole input. -/
theorem sizes_member (width count size : Nat) (member : size ∈ sizes width count) :
    size ≤ width ∧ size ≤ count := sizesFuel_member width count count size member

/-- Sum task costs in their fixed ordinal order. The physical worker count does
not enter this schedule or the task indices. -/
def indexedSum (cost : Nat → Nat → Nat) : Nat → List Nat → Nat
  | _, [] => 0
  | ordinal, size :: rest => cost ordinal size + indexedSum cost (ordinal + 1) rest

/-- A per-occurrence factor bounds the sum of disjoint task costs. The proof
adds the head task bound to the independently established tail bound. -/
theorem indexedSum_bound (cost : Nat → Nat → Nat) (factor ordinal : Nat)
    (parts : List Nat)
    (bounded : ∀ task size, size ∈ parts → cost task size ≤ size * factor) :
    indexedSum cost ordinal parts ≤ parts.sum * factor := by
  induction parts generalizing ordinal with
  | nil => simp [indexedSum]
  | cons size rest induction =>
    have head : cost ordinal size ≤ size * factor := bounded ordinal size (by simp)
    have remaining : indexedSum cost (ordinal + 1) rest ≤ rest.sum * factor := by
      apply induction (ordinal + 1)
      intro task member inside
      exact bounded task member (List.mem_cons_of_mem _ inside)
    simpa only [indexedSum, List.sum_cons, Nat.add_mul] using Nat.add_le_add head remaining

/-- One merge pass partitions the population into adjacent left/right run pairs.
Each pair carries its own finite comparator-result trace. -/
def mergePass (count width : Nat) (choices : Nat → List Bool) : Nat :=
  indexedSum
    (fun ordinal size =>
      merge (min width size) (size - min width size) (choices ordinal))
    0 (sizes (2 * width) count)

/-- A merge pass returns at most one comparison per input occurrence. This
follows from the consuming merge primitive and the exact chunk population sum;
it is not a per-layer bound supplied as a hypothesis. -/
theorem mergePass_bound (count width : Nat) (choices : Nat → List Bool)
    (positive : PositiveWidth width) : mergePass count width choices ≤ count := by
  have pairsPositive : PositiveWidth (2 * width) := by unfold PositiveWidth at positive ⊢; omega
  have each : ∀ ordinal size, size ∈ sizes (2 * width) count →
      merge (min width size) (size - min width size) (choices ordinal) ≤ size * 1 := by
    intro ordinal size _member
    have primitive : merge (min width size) (size - min width size) (choices ordinal) ≤
        min width size + (size - min width size) :=
      merge_bound _ _ (choices ordinal)
    have within : min width size ≤ size := Nat.min_le_right _ _
    omega
  have combined : mergePass count width choices ≤ (sizes (2 * width) count).sum * 1 :=
    indexedSum_bound _ 1 0 _ each
  simpa only [sizes_sum _ _ pairsPositive, Nat.mul_one] using combined

end Zetesis.NativeSortChunks

import Zetesis.NativeSortChunks

/-!
# The fixed RUN16/BLOCK1024 comparison ceiling

The schedule below mirrors the sort's comparison-producing structure: binary
insertion in runs of sixteen, six possible doubling merge passes inside each
1024-entry block, followed by doubling passes beginning at width 1024. Every
pass tests its width against the actual population, so final partial runs and
blocks are not padded and inactive passes do no work.

Comparator-result lists may end before completion. Thus the bound applies to
both completed and typed interrupted task traces. Other tasks may have already
started before a parallel stop; their complete returned prefixes remain included.
The theorem has no worker-count parameter and assumes no per-layer work bound:
the primitive, chunk and depth laws derive it. Rust trace extraction, checked
machine arithmetic, task joining, and panic exclusion remain correspondence.
-/

namespace Zetesis.NativeSortSchedule

open NativeSortDepth NativeSortPrimitives NativeSortChunks

/-- Fixed doubling passes. A width at least the population ends this sequence,
as the executable while condition does. `passes` bounds the available exponents. -/
def mergeRounds (passes exponent count : Nat)
    (choices : Nat → Nat → List Bool) : Nat :=
  match passes with
  | 0 => 0
  | rest + 1 =>
    if 2 ^ exponent < count then
      mergePass count (2 ^ exponent) (choices exponent) +
        mergeRounds rest (exponent + 1) count choices
    else 0

/-- The actual active doubling schedule contributes at most one population per
active exponent. Both the pass bound and active-exponent test are derived laws. -/
theorem mergeRounds_bound (passes exponent count : Nat)
    (choices : Nat → Nat → List Bool) :
    mergeRounds passes exponent count choices ≤
      count * min passes (ceilLog count - exponent) := by
  induction passes generalizing exponent with
  | zero => simp [mergeRounds]
  | succ passes induction =>
    by_cases active : 2 ^ exponent < count
    · have below : exponent < ceilLog count :=
        (active_width_iff count exponent).mp active
      have pass : mergePass count (2 ^ exponent) (choices exponent) ≤ count :=
        mergePass_bound count (2 ^ exponent) (choices exponent) (Nat.two_pow_pos exponent)
      have remaining : mergeRounds passes (exponent + 1) count choices ≤
          count * min passes (ceilLog count - (exponent + 1)) := induction (exponent + 1)
      have depths : min (passes + 1) (ceilLog count - exponent) =
          1 + min passes (ceilLog count - (exponent + 1)) := by omega
      calc
        mergeRounds (passes + 1) exponent count choices =
            mergePass count (2 ^ exponent) (choices exponent) +
              mergeRounds passes (exponent + 1) count choices := by
          simp only [mergeRounds, if_pos active]
        _ ≤ count + count * min passes (ceilLog count - (exponent + 1)) :=
          Nat.add_le_add pass remaining
        _ = count * min (passes + 1) (ceilLog count - exponent) := by
          rw [depths, Nat.mul_add, Nat.mul_one]
    · simp [mergeRounds, active]

/-- The insertion stage partitions a block into runs of at most sixteen. -/
def insertRuns (count : Nat) (choices : Nat → Nat → List Bool) : Nat :=
  indexedSum (fun ordinal size => insertion size (choices ordinal)) 0 (sizes 16 count)

/-- Every run is bounded by the smaller of RUN's depth and the whole input's
covering depth. Summing exact run sizes covers the block without padding. -/
theorem insertRuns_bound (block count : Nat) (choices : Nat → Nat → List Bool)
    (included : block ≤ count) :
    insertRuns block choices ≤ block * min 4 (ceilLog count) := by
  have each : ∀ ordinal size, size ∈ sizes 16 block →
      insertion size (choices ordinal) ≤ size * min 4 (ceilLog count) := by
    intro ordinal size member
    have inRun : size ≤ 16 ∧ size ≤ block := sizes_member 16 block size member
    have input : size ≤ count := Nat.le_trans inRun.2 included
    have capacity : size ≤ 2 ^ min 4 (ceilLog count) := run_capacity size count inRun.1 input
    exact insertion_bound size (min 4 (ceilLog count)) (choices ordinal) capacity
  have combined : insertRuns block choices ≤
      (sizes 16 block).sum * min 4 (ceilLog count) :=
    indexedSum_bound _ (min 4 (ceilLog count)) 0 _ each
  simpa only [sizes_sum 16 block (by unfold PositiveWidth; decide)] using combined

/-- Returning comparator results for each structural task. The indices are
logical block/run/exponent/pair ordinals, never physical worker identities. -/
structure Choices where
  insertion : Nat → Nat → Nat → List Bool
  localMerge : Nat → Nat → Nat → List Bool
  globalMerge : Nat → Nat → List Bool

/-- One fixed block uses insertion plus widths 16,32,64,128,256,512. The width
condition in `mergeRounds` skips passes beyond a partial block's actual size. -/
def blockCost (ordinal count : Nat) (choices : Choices) : Nat :=
  insertRuns count (choices.insertion ordinal) +
    mergeRounds 6 4 count (choices.localMerge ordinal)

/-- The full comparison schedule includes every block and every subsequent
cross-block pass. The global fuel is the full covering depth; the width guard
stops before it can add spurious late passes. -/
def sortCost (count : Nat) (choices : Choices) : Nat :=
  indexedSum (fun ordinal size => blockCost ordinal size choices) 0 (sizes 1024 count) +
    mergeRounds (ceilLog count) 10 count choices.globalMerge

/-- A block's comparison bound uses a common whole-input depth, while retaining
its actual size as multiplier. The min accounts for all partial block sizes. -/
theorem blockCost_bound (ordinal block count : Nat) (choices : Choices)
    (included : block ≤ count) :
    blockCost ordinal block choices ≤
      block * (min 4 (ceilLog count) + min 6 (ceilLog count - 4)) := by
  have insertionPart : insertRuns block (choices.insertion ordinal) ≤
      block * min 4 (ceilLog count) :=
    insertRuns_bound block count (choices.insertion ordinal) included
  have localPart : mergeRounds 6 4 block (choices.localMerge ordinal) ≤
      block * min 6 (ceilLog block - 4) :=
    mergeRounds_bound 6 4 block (choices.localMerge ordinal)
  have monotone : ceilLog block ≤ ceilLog count := ceilLog_monotone block count included
  have depthBound : min 6 (ceilLog block - 4) ≤ min 6 (ceilLog count - 4) := by omega
  have commonLocal : mergeRounds 6 4 block (choices.localMerge ordinal) ≤
      block * min 6 (ceilLog count - 4) :=
    Nat.le_trans localPart (Nat.mul_le_mul_left block depthBound)
  simpa only [blockCost, Nat.mul_add] using Nat.add_le_add insertionPart commonLocal

/-- The concrete comparison schedule is bounded by `n * ceil(log2 n)`, including
empty, singleton, partial-run, partial-block and interrupted traces. This is
stronger than the executable reservation's extra-one ceiling. -/
theorem sortCost_bound (count : Nat) (choices : Choices) :
    sortCost count choices ≤ count * ceilLog count := by
  let localDepth : Nat := min 4 (ceilLog count) + min 6 (ceilLog count - 4)
  have each : ∀ ordinal size, size ∈ sizes 1024 count →
      blockCost ordinal size choices ≤ size * localDepth := by
    intro ordinal size member
    have included : size ≤ count := (sizes_member 1024 count size member).2
    exact blockCost_bound ordinal size count choices included
  have blocks : indexedSum (fun ordinal size => blockCost ordinal size choices)
      0 (sizes 1024 count) ≤ count * localDepth := by
    have summed : indexedSum (fun ordinal size => blockCost ordinal size choices)
        0 (sizes 1024 count) ≤ (sizes 1024 count).sum * localDepth :=
      indexedSum_bound _ localDepth 0 (sizes 1024 count) each
    simpa only [sizes_sum 1024 count (by unfold PositiveWidth; decide)] using summed
  have outerRaw : mergeRounds (ceilLog count) 10 count choices.globalMerge ≤
      count * min (ceilLog count) (ceilLog count - 10) :=
    mergeRounds_bound (ceilLog count) 10 count choices.globalMerge
  have outer : mergeRounds (ceilLog count) 10 count choices.globalMerge ≤
      count * (ceilLog count - 10) := by
    simpa only [Nat.min_eq_right (Nat.sub_le _ _)] using outerRaw
  have depths : localDepth + (ceilLog count - 10) = ceilLog count :=
    depth_partition (ceilLog count)
  calc
    sortCost count choices ≤ count * localDepth + count * (ceilLog count - 10) :=
      Nat.add_le_add blocks outer
    _ = count * (localDepth + (ceilLog count - 10)) := (Nat.mul_add _ _ _).symm
    _ = count * ceilLog count := by rw [depths]

/-- Natural-number specification of the existing executable ceiling. -/
def reservation (count : Nat) : Nat :=
  if count < 2 then 0 else count * (ceilLog count + 1)

/-- The concrete schedule fits the unchanged conservative reservation. No
hypothesis supplies per-layer comparison bounds or the desired total bound. -/
theorem sortCost_within_reservation (count : Nat) (choices : Choices) :
    sortCost count choices ≤ reservation count := by
  have actual : sortCost count choices ≤ count * ceilLog count := sortCost_bound count choices
  by_cases small : count < 2
  · have depth : ceilLog count = 0 := by simp [ceilLog, show count ≤ 1 by omega]
    simpa only [reservation, if_pos small, depth, Nat.mul_zero] using actual
  · have padded : count * ceilLog count ≤ count * (ceilLog count + 1) :=
      Nat.mul_le_mul_left count (Nat.le_succ _)
    simpa only [reservation, if_neg small] using Nat.le_trans actual padded

/-- The reported count is the sum of returning comparison events in this fixed
structural schedule. This is the explicit Rust refinement boundary, not a
numerical upper-bound hypothesis. It excludes panic/unwind without a receipt. -/
def ReturnsSchedule (count reported : Nat) (choices : Choices) : Prop :=
  reported = sortCost count choices

/-- Once the concrete implementation's returned events refine the schedule,
its receipt fits the conservative reservation for success or typed interruption. -/
theorem returned_comparisons_fit (count reported : Nat) (choices : Choices)
    (corresponds : ReturnsSchedule count reported choices) :
    reported ≤ reservation count := by
  have receiptMatch : reported = sortCost count choices := corresponds
  rw [receiptMatch]
  exact sortCost_within_reservation count choices

end Zetesis.NativeSortSchedule

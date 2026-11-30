import Zetesis.NativeSortSchedule

/-!
# Machine-width correspondence for the native sort ceiling

The Rust primitive `leading_zeros` is not implemented or verified by Lean here.
Its named specification states the ordinary highest-set-bit relationship for a
nonzero represented word. Under that premise the subtraction in `bound` equals
the independently defined ceiling logarithm. Checked multiplication/conversion
is a separate named machine-room premise; the sort-count theorem supplies its
actual-work side and never assumes the desired comparison bound.
-/

namespace Zetesis.NativeSortWordSpec

open NativeSortDepth NativeSortSchedule

/-- For a positive input word, leading zero bits plus the number of significant
bits equal the machine width. This is the required Rust primitive contract. -/
def LeadingZerosSpec (bits word zeros : Nat) : Prop :=
  word ≠ 0 ∧ word < 2 ^ bits ∧ zeros + (word.log2 + 1) = bits

/-- The sort selected its nontrivial input branch. -/
def NontrivialInput (count : Nat) : Prop := 2 ≤ count

/-- The executable significant-bit subtraction equals the ceiling logarithm
of the original population when the primitive satisfies its word contract. -/
theorem leading_zeros_gives_depth (bits count zeros : Nat)
    (large : NontrivialInput count)
    (primitive : LeadingZerosSpec bits (count - 1) zeros) :
    bits - zeros = ceilLog count := by
  have enough : 2 ≤ count := large
  have significant : zeros + ((count - 1).log2 + 1) = bits := primitive.2.2
  have notSmall : ¬ count ≤ 1 := by omega
  simp only [ceilLog, if_neg notSmall]
  omega

/-- The imported receipt plus the complete natural-number reservation fit the
machine receipt ceiling;
this is what checked conversion and multiplication must establish before debit. -/
def ReceiptRoom (imported maximum count : Nat) : Prop :=
  imported + reservation count ≤ maximum

/-- Returned comparison work fits the machine ceiling after schedule refinement
and checked reservation admission. The numeric bound comes from the concrete
sort proof, not from either machine premise. -/
theorem returned_comparisons_fit_word (imported maximum count reported : Nat) (choices : Choices)
    (corresponds : ReturnsSchedule count reported choices)
    (room : ReceiptRoom imported maximum count) : imported + reported ≤ maximum := by
  have bounded : reported ≤ reservation count :=
    returned_comparisons_fit count reported choices corresponds
  have admitted : imported + reservation count ≤ maximum := room
  exact Nat.le_trans (Nat.add_le_add_left bounded imported) admitted

end Zetesis.NativeSortWordSpec

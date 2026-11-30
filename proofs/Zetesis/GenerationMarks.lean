import Init

/-!
# Generation marks stay fresh without clearing

A witness traversal marks the nodes it has visited by writing the current
generation into each node's stamp. Starting a traversal advances the generation
instead of clearing every stamp, so marks left by earlier traversals, or by an
earlier narrowing before a Used reset, read as unvisited. Only when the
generation would wrap does the traversal clear every stamp first.

The object is a list of stamps bounded by the current generation (`MarksBounded`).
The laws: advancing the generation makes every existing stamp stale
(`next_generation_is_fresh`); a clear interrupted after any prefix still
satisfies the old bound, so it is no fresh epoch (`cleared_prefix_stays_bounded`);
and a completed wrap clear makes generation one fresh
(`completed_wrap_is_fresh`). Stamps are scratch, never logical premises: the
associative witness laws (`AssociativeWitnesses`) still require the same
complete leaf and cone traversal.

Rust correspondence, not established here: in `zetesis-ferraris`,
`witnesses::Scratch::begin_with` advances the generation before every traversal's
first membership read, or charges a complete clear before wrapping its `u32`;
`Scratch::reset_used` keeps stamps and generation while clearing pending work;
and every external membership query follows a complete cone marking. Machine
room for the increment, the charged clears and the call graph remain Rust
obligations. No theorem here permits reading an interrupted wrap as a completed
traversal.
-/
namespace Zetesis.GenerationMarks

/-- No allocated stamp names a generation later than the current one. -/
def MarksBounded (marks : List Nat) (generation : Nat) : Prop :=
  ∀ stamp, stamp ∈ marks → stamp ≤ generation

/-- Advancing a nonwrapping generation makes every existing stamp stale. The
caller separately establishes machine room for the increment. -/
theorem next_generation_is_fresh (marks : List Nat) (generation : Nat)
    (bounded : MarksBounded marks generation) :
    ∀ stamp, stamp ∈ marks → stamp ≠ generation + 1 := by
  intro stamp member
  have before : stamp < generation + 1 := Nat.lt_succ_of_le (bounded stamp member)
  exact Nat.ne_of_lt before

/-- A typed failure during clearing may leave zeroes followed by old stamps.
That prefix still satisfies the old generation bound; it is not a fresh epoch.
A retry can clear the complete owner before publishing its wrapped generation. -/
theorem cleared_prefix_stays_bounded (marks : List Nat) (generation count : Nat)
    (bounded : MarksBounded marks generation) :
    MarksBounded ((marks.take count).map (fun _ => 0) ++ marks.drop count) generation := by
  intro stamp member
  rcases List.mem_append.mp member with cleared | retained
  · obtain ⟨_, _, same⟩ := List.mem_map.mp cleared
    have zero : stamp = 0 := same.symm
    rw [zero]
    exact Nat.zero_le generation
  · exact bounded stamp (List.mem_of_mem_drop retained)

/-- A completed wrap clears every stamp before choosing generation one. A
partial clear can neither establish this premise nor use this conclusion. -/
theorem completed_wrap_is_fresh (count : Nat) :
    ∀ stamp, stamp ∈ List.replicate count 0 → stamp ≠ 1 := by
  have cleared : MarksBounded (List.replicate count 0) 0 := by
    intro stamp member
    have zero : stamp = 0 := (List.mem_replicate.mp member).2
    simpa only [zero] using (Nat.le_refl 0)
  exact next_generation_is_fresh (List.replicate count 0) 0 cleared

end Zetesis.GenerationMarks

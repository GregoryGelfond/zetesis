import Zetesis.Search

/-!
# The frontier of a coverage tree walked by several workers

A coverage tree is walked by keeping a frontier: the regions reached and not
yet resolved, each with the subtree that covers it, including regions waiting
in worker queues and regions currently held by workers. A step takes any pending region,
whichever worker holds it, and does what its subtree says: a refuted region is
dropped, an accepted leaf is emitted, a split region is replaced by its two
children, a narrowed region by its child. Steps interleave in any order, and a
region transferred between workers changes nothing here, since the
frontier is one list whoever holds its members. The law is that the leaves
emitted and the leaves still pending are together a permutation of the tree's
outputs after every step, so a walk that empties the frontier has emitted every
accepted leaf exactly once, in the schedule's order: the family is exact at any
worker count, and the order is not a property of the result.

The module rests on `Search.CoverageTree` for the tree and its outputs. That
the workers' removals, transfers and active regions together form one frontier
of the tree, a step being one worker's visit of the region it took, is the Rust
obligation.
-/
namespace Zetesis

universe u

/-- A region reached and not yet visited, with the subtree that covers it. -/
structure Pending {α : Type u} (valid : Atoms α → Prop) where
  region : Region α
  tree : CoverageTree valid region

namespace Pending

variable {α : Type u} {valid : Atoms α → Prop}

/-- The accepted leaves the pending regions still hold, in frontier order. -/
def outputs (frontier : List (Pending valid)) : List (Atoms α) :=
  frontier.flatMap (fun pending => pending.tree.outputs)

theorem outputs_append (left right : List (Pending valid)) :
    outputs (left ++ right) = outputs left ++ outputs right :=
  List.flatMap_append

theorem outputs_cons (pending : Pending valid) (rest : List (Pending valid)) :
    outputs (pending :: rest) = pending.tree.outputs ++ outputs rest :=
  List.flatMap_cons

/-- One step of one worker on one pending region, at any position of the
frontier, with the leaves emitted so far. -/
inductive Step :
    List (Pending valid) → List (Atoms α) → List (Pending valid) → List (Atoms α) → Prop
  | refuted (before after : List (Pending valid)) (emitted : List (Atoms α))
      (c : Region α) (sound : ∀ z, c.Contains z → ¬ valid z) :
      Step (before ++ ⟨c, .refuted c sound⟩ :: after) emitted (before ++ after) emitted
  | accepted (before after : List (Pending valid)) (emitted : List (Atoms α))
      (z : Atoms α) (sound : valid z) :
      Step (before ++ ⟨Region.singleton z, .accepted z sound⟩ :: after) emitted
        (before ++ after) (emitted ++ [z])
  /-- Choose the undefined atom `a` of a pending region, by the name of record
  of ruling 0020: its two refinements take its place. -/
  | choose (before after : List (Pending valid)) (emitted : List (Atoms α))
      (c : Region α) (a : α) (fresh : c.Fresh a)
      (left : CoverageTree valid (c.splitFalse a))
      (right : CoverageTree valid (c.splitTrue a)) :
      Step (before ++ ⟨c, .choose c a fresh left right⟩ :: after) emitted
        (before ++ ⟨c.splitFalse a, left⟩ :: ⟨c.splitTrue a, right⟩ :: after) emitted
  | narrowed (before after : List (Pending valid)) (emitted : List (Atoms α))
      (c : Region α) (lo hi : Atoms α)
      (forcedLower : ∀ z, c.Contains z → valid z → Sub lo z)
      (forcedUpper : ∀ z, c.Contains z → valid z → Sub z hi)
      (child : CoverageTree valid (c.narrow lo hi)) :
      Step (before ++ ⟨c, .narrowed c lo hi forcedLower forcedUpper child⟩ :: after) emitted
        (before ++ ⟨c.narrow lo hi, child⟩ :: after) emitted

/-- A step keeps the leaves emitted and the leaves pending, together, a
permutation of what they were: a dropped region held none, an emitted leaf
moves from pending to emitted, and children hold exactly their parent's. -/
theorem Step.perm {frontier frontier' : List (Pending valid)}
    {emitted emitted' : List (Atoms α)}
    (step : Step frontier emitted frontier' emitted') :
    (emitted ++ outputs frontier).Perm (emitted' ++ outputs frontier') := by
  cases step with
  | refuted before after emitted c sound =>
    simp only [outputs_append, outputs_cons, CoverageTree.outputs, List.nil_append]
    exact List.Perm.refl _
  | accepted before after emitted z sound =>
    simp only [outputs_append, outputs_cons, CoverageTree.outputs, List.singleton_append]
    have moved : (outputs before ++ z :: outputs after).Perm (z :: (outputs before ++ outputs after)) :=
      List.perm_middle
    have front : emitted ++ [z] ++ (outputs before ++ outputs after)
        = emitted ++ z :: (outputs before ++ outputs after) := by
      simp only [List.append_assoc, List.singleton_append]
    rw [front]
    exact List.Perm.append_left emitted moved
  | choose before after emitted c a fresh left right =>
    simp only [outputs_append, outputs_cons, CoverageTree.outputs, List.append_assoc]
    exact List.Perm.refl _
  | narrowed before after emitted c lo hi forcedLower forcedUpper child =>
    simp only [outputs_append, outputs_cons, CoverageTree.outputs]
    exact List.Perm.refl _

/-- Any number of steps, in any interleaving of workers. -/
inductive Search :
    List (Pending valid) → List (Atoms α) → List (Pending valid) → List (Atoms α) → Prop
  | done (frontier : List (Pending valid)) (emitted : List (Atoms α)) :
      Search frontier emitted frontier emitted
  | step {frontier emitted frontier' emitted' frontier'' emitted''}
      (first : Step frontier emitted frontier' emitted')
      (rest : Search frontier' emitted' frontier'' emitted'') :
      Search frontier emitted frontier'' emitted''

/-- The permutation law holds along a whole search. -/
theorem Search.perm {frontier frontier' : List (Pending valid)}
    {emitted emitted' : List (Atoms α)}
    (walk : Search frontier emitted frontier' emitted') :
    (emitted ++ outputs frontier).Perm (emitted' ++ outputs frontier') := by
  induction walk with
  | done _ _ => exact List.Perm.refl _
  | step first _ ih => exact first.perm.trans ih

/-- A search from the root that empties the frontier has emitted the tree's
accepted leaves in some order, each once: exactly the valid seeds of the root
region, by `mem_outputs_iff` and `outputs_nodup`. The order is the search's. -/
theorem Search.exhausted {c : Region α} (tree : CoverageTree valid c)
    {emitted : List (Atoms α)} (walk : Search [⟨c, tree⟩] [] [] emitted) :
    emitted.Perm tree.outputs ∧ (∀ z, z ∈ emitted ↔ c.Contains z ∧ valid z) ∧ emitted.Nodup := by
  have law : ([] ++ outputs [⟨c, tree⟩]).Perm (emitted ++ outputs []) := walk.perm
  simp only [outputs, List.flatMap_cons, List.flatMap_nil, List.append_nil,
    List.nil_append] at law
  refine ⟨law.symm, fun z => ?_, ?_⟩
  · exact (law.symm.mem_iff).trans (tree.mem_outputs_iff z)
  · exact law.nodup_iff.mp tree.outputs_nodup

/-- A frontier rearranged keeps the leaves it holds, up to order.

Proof. `outputs` is a `flatMap`, which respects permutations of its list. -/
theorem outputs_perm {frontier frontier' : List (Pending valid)}
    (rearranged : frontier.Perm frontier') :
    (outputs frontier).Perm (outputs frontier') :=
  rearranged.flatMap_right _

/-- Deferring a pending region, moving it to the far end of the frontier with
no step, keeps the leaves the frontier holds, up to order: the walk's deferral
(`Pending::defer` in `Search`, `requeue_oldest` in the work-stealing frontier)
changes which region a later step takes, never the family, and so composes with
`Search.perm`. That a deferred region is returned to the frontier unchanged, or
narrowed by a `narrowed` step first, is the Rust obligation.

Proof. Moving the head to the end is a rotation, a permutation. -/
theorem outputs_defer (pending : Pending valid) (rest : List (Pending valid)) :
    (outputs (pending :: rest)).Perm (outputs (rest ++ [pending])) :=
  outputs_perm (List.perm_append_comm (l₁ := [pending]) (l₂ := rest))

end Pending

end Zetesis

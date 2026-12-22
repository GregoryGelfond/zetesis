import Zetesis.Algebra

/-!
# A classically closed refutation needs no Used replay

A Used capture replays a refuted region's classical closure from the region's
decisions alone. In the algebra's terms the replay computes the joint fixed point
of the classical subjects started at the region (`Algebra.joint`), and a
contradiction is a joint fixed point that holds an atom it does not admit.

An ordinary narrowing holds every decision of the same region and may add more
knowledge from producer support or learned rows. Suppose that at some moment it
has reached a classical fixed point without contradiction: its knowledge is then
a region inside the start that every classical subject leaves unchanged
(`Algebra.Closed`) and that is consistent. The joint fixed point is the least
closed region inside the start (`Algebra.joint_least`), so that knowledge lies
inside it, and consistency passes from the more precise region to the less
precise one (`replay_consistent`). The replay therefore cannot contradict,
whatever refutes the region afterwards, and a capture may skip it without losing
any core it could have found. Skipping optional learning never changes an answer.

The objects are regions in the precision order (`FormulaBounds.Inside`) and a
family of subjects of any class; `Consistent` says every held atom is admitted.
The law is a direct consequence of the closure laws of `Algebra` and adds no
premise of its own.

Rust correspondence, not established here: in `zetesis-ferraris` the narrowing
records the moment it first enters learned-row matching or the possible-foundedness
pass, both of which run only after the node, threshold, witness and residual
queues are empty; that its knowledge then is a closed region of the replay's
classical subjects as they run, holding the region's decisions, with each subject
monotone, the bounded possible-sum check on two grounds (a witness persists at
less precise knowledge, and a refutation needs no more visits as knowledge grows
while a replay pays every visit the narrowing pays at equal knowledge), except
after a defensive decline for an over-allocating allocator, where the skip may
forgo a capture, never certify one; and that a Rust contradiction of the replay
corresponds to an inconsistent joint fixed point.
-/

namespace Zetesis.UsedReplayEligibility

open Zetesis.FormulaBounds (Inside)

universe u

variable {α : Type u}

/-- A region is consistent when every atom it holds is admitted. -/
def Consistent (r : Region α) : Prop :=
  ∀ a, r.lower a → r.upper a

/-- **A consistent closed region inside the start keeps the replay consistent.**
If a region inside `r` is left unchanged by every subject of the family and holds
only admitted atoms, then the family's joint fixed point from `r`, the closure a
fresh replay of `r` computes, holds only admitted atoms too.

Proof outline: the closed region lies inside the joint fixed point
(`Algebra.joint_least`), so an atom the fixed point holds is held by the closed
region, hence admitted there, hence admitted by the fixed point. -/
theorem replay_consistent {C : Algebra.Family α} {family : List (Algebra.RefinementOperator C)}
    {r q : Region α} (closed : Algebra.Closed family q) (inside : Inside q r)
    (consistent : Consistent q) : Consistent (Algebra.joint family r) := by
  have bound : Inside q (Algebra.joint family r) := Algebra.joint_least closed inside
  intro a held
  have heldInClosed : q.lower a := bound.1 a held
  have admittedInClosed : q.upper a := consistent a heldInClosed
  exact bound.2 a admittedInClosed

end Zetesis.UsedReplayEligibility

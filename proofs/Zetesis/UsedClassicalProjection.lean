import Zetesis.ReasonSoundness

/-!
# Used replay ignores support cursors and region publication

A Used capture replays the original theory's classical closure from a reset of
the refuted region's abandoned knowledge. The replay keeps every mask, counter,
numeric requirement, node, row and witness event and complete reason cone that
the closure reads: its classical projection. Two owners stay outside that
projection. Producer-support cursors are read only by producer rechecks, which a
producer-free replay never queues. The list of atoms an ordinary closure
publishes into its caller's region is drained only after a noncontradictory
ordinary closure, and a verdict-only replay never drains it.

The objects are states with a classical projection, a support owner and a
publication list (`State`), completed logical operations (`Step`), and finite
prefixes of them (`run`). When the next operation factors through the classical
projection (`ClassicalFactorization`), arbitrary support cursors and either
publication policy leave the same classical projection after every completed
prefix (`run_same_classical`). A complete contradiction cone extracted from that
projection is therefore the same cone, and the existing reason soundness keeps it
entailed (`complete_core_remains_entailed`, through
`RefuterReasons.contradiction_core`).

The factorization is a local read-dependency premise, not an assumed equality of
complete runs. Rust establishes it for exact original-theory, producer-free,
matching-disabled, verdict-only replay (`Narrower::close_used` after
`Narrower::reset_used` in `zetesis-ferraris`): every support recheck is queued
only when producers are known, and the verdict-only replay differs from a
publishing one only in omitting the publication push and its capacity check.
Fuel counts completed logical operations, not Meter visits.
Omitting a useless write may let a previously refused attempt complete, so
nothing here equates bounded outcomes, refusal prefixes or work receipts.
-/
namespace Zetesis.UsedClassicalProjection

universe u v w

/-- A replay state. `classical` holds all remaining closure state, including its
complete reason log. `support` may retain any old cursor values; it provides no
classical evidence. `publication` lists atoms awaiting publication into the
caller's region. -/
structure State (α : Type u) (σ : Type v) (Support : Type w) where
  classical : σ
  support : Support
  publication : List α

/-- One completed logical operation either terminates, or produces the next
classical state and an optional newly changed atom for ordinary publication. -/
inductive Step (α : Type u) (σ : Type v) where
  | done
  | advance (classical : σ) (changedAtom : Option α)

/-- The next logical operation factors through the classical projection. This is
a local read-dependency premise, not an assumed equality of completed runs. -/
def ClassicalFactorization {α : Type u} {σ : Type v} {Support : Type w}
    (next : State α σ Support → Step α σ) (kernel : σ → Step α σ) : Prop :=
  ∀ state, next state = kernel state.classical

/-- An admitted classical operation updates the projection. Ordinary closure
also appends its changed atom; verdict-only replay leaves that list alone.
Neither operation reads or changes support cursor contents. -/
def commit {α : Type u} {σ : Type v} {Support : Type w}
    (publish : Bool) (state : State α σ Support) (classical : σ)
    (changedAtom : Option α) : State α σ Support :=
  { classical := classical
    support := state.support
    publication := if publish then
      match changedAtom with
      | none => state.publication
      | some atom => state.publication ++ [atom]
    else state.publication }

/-- A finite prefix of completed operations. Fuel is a proof induction measure,
not a Rust work tariff, cancellation policy or permission to treat a prefix as a
completed refutation. -/
def run {α : Type u} {σ : Type v} {Support : Type w}
    (next : State α σ Support → Step α σ) (publish : Bool) :
    Nat → State α σ Support → State α σ Support
  | 0, state => state
  | fuel + 1, state =>
      match next state with
      | .done => state
      | .advance classical atom => run next publish fuel (commit publish state classical atom)

/-- Equality of every field the classical kernel can read. -/
def SameClassical {α : Type u} {σ : Type v} {Support : Type w}
    (left right : State α σ Support) : Prop := left.classical = right.classical

/-- Arbitrary support cursors and publication lists cannot change any completed
classical prefix once the next-operation selector factors through that
projection. The reference may publish and the replay may omit publication.

Proof outline: by induction on fuel. Equal projections select the same next
operation; a terminating step keeps them equal, and an advancing step commits
the same classical state on both sides. -/
theorem run_same_classical {α : Type u} {σ : Type v} {Support : Type w}
    (next : State α σ Support → Step α σ) (kernel : σ → Step α σ)
    (factor : ClassicalFactorization next kernel) (fuel : Nat)
    (publishLeft publishRight : Bool) (left right : State α σ Support)
    (same : SameClassical left right) :
    SameClassical (run next publishLeft fuel left) (run next publishRight fuel right) := by
  induction fuel generalizing left right with
  | zero => exact same
  | succ fuel induction =>
    have dispatched : next left = next right := by
      rw [factor left, factor right, same]
    cases operation : next left with
    | done =>
      have otherDone : next right = .done := dispatched.symm.trans operation
      simpa only [run, operation, otherDone] using same
    | advance classical atom =>
      have otherAdvance : next right = .advance classical atom := dispatched.symm.trans operation
      have nextSame : SameClassical
          (commit publishLeft left classical atom)
          (commit publishRight right classical atom) := rfl
      have retained : SameClassical
          (run next publishLeft fuel (commit publishLeft left classical atom))
          (run next publishRight fuel (commit publishRight right classical atom)) :=
        induction _ _ nextSame
      simpa only [run, operation, otherAdvance] using retained

/-- A complete contradiction cone extracted solely from the shared classical
projection is the same cone after removing auxiliary publication and reset work,
and remains entailed. Existing reason soundness, not cursor contents or queue
omission, supplies the core-entailment premise. A refusal or an incomplete log
cannot supply the completed extraction. -/
theorem complete_core_remains_entailed {α : Type u} {σ : Type v} {Support : Type w}
    (N : Atoms α → Prop) (next : State α σ Support → Step α σ)
    (kernel : σ → Step α σ) (factor : ClassicalFactorization next kernel)
    (fuel : Nat) (reference replay : State α σ Support)
    (same : SameClassical reference replay)
    (extract : σ → Option (List (LearnedRegions.Literal α)))
    (cone : List (LearnedRegions.Literal α))
    (complete : extract (run next false fuel replay).classical = some cone)
    (reasons : ∀ result,
      extract (run next true fuel reference).classical = some result →
      RefuterReasons.FactEntailed N result (fun _ => False)) :
    LeafRefinement.CoreEntailed N cone := by
  have equalProjection : (run next true fuel reference).classical =
      (run next false fuel replay).classical :=
    run_same_classical next kernel factor fuel true false reference replay same
  have referenceComplete : extract (run next true fuel reference).classical = some cone := by
    rw [equalProjection]
    exact complete
  exact RefuterReasons.contradiction_core (reasons cone referenceComplete)

end Zetesis.UsedClassicalProjection

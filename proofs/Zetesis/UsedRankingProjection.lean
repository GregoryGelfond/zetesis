import Init

/-!
# Used replay without split-ranking maintenance

A closure's semantic state includes its masks, neutral counters, numeric
requirements, queues and complete reason cones. The split ranking, each atom's
count of parents not yet known, is a separate field: only split selection reads
it, and a Used replay returns a verdict without selecting a split. The replay
therefore neither resets the ranking nor maintains it while revisiting nodes.

The objects are states with a semantic projection and a ranking (`State`),
completed semantic operations that finish with a result or advance (`Step`), and
the outcome of a finite prefix, pending or finished (`Outcome`, `run`). When the
next semantic operation, including termination and result selection, ignores the
ranking (`RankingIndependent`), arbitrary initial ranks and arbitrary rank
maintenance give the same outcome after every completed prefix
(`ranking_maintenance_preserves_prefix`); a finished replay has the reference's
result, verdict and complete cone included (`completed_replay_preserves_result`).
This is the projection argument of `UsedClassicalProjection`, with arbitrary rank
updates in place of an unused publication list.

Rust establishes the read-dependency premise: in `zetesis-ferraris`, the
ranking's only readers are split selection (`preferred_split` and
`regions/preference.rs`), `Narrower::reset_used` leaves the ranking cells alone,
and `NarrowingState::revisit` skips both ranking traversals, the atom-operand
decrements and the ordinal leaf scan, exactly when its hooks are bounded. Removing
reset alone while keeping the decrements is not covered: a checked decrement of
a stale count could underflow. Fuel counts semantic operations, not Meter
visits. The removed operations had real admitted costs, so equal budgets need not
reach equal prefixes (`same_budget_need_not_preserve_completion`); no prefix or
refusal proves a refutation.
-/
namespace Zetesis.UsedRankingProjection

universe u v w

/-- A replay state. All semantically read state, propagation counters and
reason evidence included, belongs in `semantic`; `ranking` holds only the split
ranking's values. -/
structure State (σ : Type u) (ρ : Type v) where
  semantic : σ
  ranking : ρ

/-- A completed semantic operation either yields a terminal result or advances
semantic state. `β` may contain both the verdict and its complete reason cone. -/
inductive Step (σ : Type u) (β : Type w) where
  | finished (result : β)
  | advance (semantic : σ)

/-- The next semantic operation, including termination and result selection,
factors through semantic state. This is a one-operation read-dependency premise,
not a hypothesis that complete executions already have equal results. -/
def RankingIndependent {σ : Type u} {ρ : Type v} {β : Type w}
    (next : State σ ρ → Step σ β) (kernel : σ → Step σ β) : Prop :=
  ∀ state, next state = kernel state.semantic

/-- The two starts agree on every field the semantic operation may read. Their
ranking storage can hold unrelated, including stale, values. -/
def SameSemantic {σ : Type u} {ρ : Type v} (left right : State σ ρ) : Prop :=
  left.semantic = right.semantic

/-- An exhausted proof prefix does not claim a terminal semantic result. -/
inductive Outcome (σ : Type u) (β : Type w) where
  | pending (semantic : σ)
  | finished (result : β)

/-- Commit semantic work unchanged. The reference may maintain ranks by any
function; the replay leaves them alone. Rank updates cannot modify semantic
state. -/
def commit {σ : Type u} {ρ : Type v}
    (maintain : Bool) (update : State σ ρ → σ → ρ)
    (state : State σ ρ) (semantic : σ) : State σ ρ :=
  { semantic := semantic
    ranking := if maintain then update state semantic else state.ranking }

/-- A prefix of completed semantic operations, independently of admission. A
reference rank reset is represented by any initial ranking value. -/
def run {σ : Type u} {ρ : Type v} {β : Type w}
    (next : State σ ρ → Step σ β) (update : State σ ρ → σ → ρ)
    (maintain : Bool) : Nat → State σ ρ → Outcome σ β
  | 0, state => .pending state.semantic
  | fuel + 1, state =>
      match next state with
      | .finished result => .finished result
      | .advance semantic => run next update maintain fuel (commit maintain update state semantic)

/-- Arbitrary reset values and per-operation rank updates cannot alter a
completed semantic prefix once the next-operation selector ignores the ranking.
The common fuel is semantic-prefix length, not a common bounded work grant.

Proof outline: by induction on fuel. Equal semantic states select the same next
operation; a finished step gives the same result, and an advancing step commits
the same semantic state whatever happens to the ranks. -/
theorem ranking_maintenance_preserves_prefix
    {σ : Type u} {ρ : Type v} {β : Type w}
    (next : State σ ρ → Step σ β) (kernel : σ → Step σ β)
    (independent : RankingIndependent next kernel)
    (update : State σ ρ → σ → ρ) (fuel : Nat)
    (reference replay : State σ ρ) (same : SameSemantic reference replay) :
    run next update true fuel reference = run next update false fuel replay := by
  induction fuel generalizing reference replay with
  | zero =>
      simpa only [run] using congrArg Outcome.pending same
  | succ fuel induction =>
      have sameOperation : next reference = next replay := by
        rw [independent reference, independent replay, same]
      cases operation : next reference with
      | finished result =>
          have otherFinished : next replay = .finished result :=
            sameOperation.symm.trans operation
          simp only [run, operation, otherFinished]
      | advance semantic =>
          have otherAdvance : next replay = .advance semantic :=
            sameOperation.symm.trans operation
          have nextSame : SameSemantic
              (commit true update reference semantic)
              (commit false update replay semantic) := rfl
          have sameSuffix :
              run next update true fuel (commit true update reference semantic) =
              run next update false fuel (commit false update replay semantic) :=
            induction _ _ nextSame
          simpa only [run, operation, otherAdvance] using sameSuffix

/-- A finished replay has the same terminal result as the reference's semantic
execution. This does not assert that a metered reference completes at the same
budget; it can refuse during ranking work before reaching this prefix. A pending
replay cannot provide the `finished` hypothesis. -/
theorem completed_replay_preserves_result
    {σ : Type u} {ρ : Type v} {β : Type w}
    (next : State σ ρ → Step σ β) (kernel : σ → Step σ β)
    (independent : RankingIndependent next kernel)
    (update : State σ ρ → σ → ρ) (fuel : Nat)
    (reference replay : State σ ρ) (same : SameSemantic reference replay)
    (result : β) (finished : run next update false fuel replay = .finished result) :
    run next update true fuel reference = .finished result := by
  have samePrefix : run next update true fuel reference = run next update false fuel replay :=
    ranking_maintenance_preserves_prefix next kernel independent update fuel reference replay same
  exact samePrefix.trans finished

/-- An illustrative all-or-nothing work admission. This is not the Rust Meter's
reservation and cancellation model; it isolates why the semantic projection alone
cannot promise identical bounded completion. `none` grants no semantic
conclusion. -/
def admitted {α : Type u} (cost budget : Nat) (value : α) : Option α :=
  if cost ≤ budget then some value else none

/-- Equal semantic results can have different bounded outcomes: with one unit
available, a result costing one semantic visit completes, while the same result
preceded by one ranking visit is refused. -/
theorem same_budget_need_not_preserve_completion :
    admitted 2 1 (Outcome.finished true : Outcome Unit Bool) = none ∧
    admitted 1 1 (Outcome.finished true : Outcome Unit Bool) = some (.finished true) := by
  constructor <;> rfl

end Zetesis.UsedRankingProjection

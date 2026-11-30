import Zetesis.AtomicWork
import Zetesis.WorkPermits

/-!
# Optional source ceilings on one work receipt

One account owns an admitted total and a performed count. A source lends that
same account under an additional absolute ceiling. Admission uses their minimum;
settlement deducts one performed difference from each containing source. Scope
exit restores the current account, including any valid intervening grants.

The owner label below names a lexical source scope in the mathematical model;
it is not an additional Rust identity field. Explicit failure origins distinguish
global representability, a marked source refusal, and external control/caller
failure. Only the marked owning source converts its refusal to optional decline.

The local laws derive arithmetic bounds from admission and an actual-work bound.
They do not prove that Rust emits exactly these transitions, preserves callback
identity, polls control at the required point, or supplies a complete receipt
after unwind. There is no byte admission, liveness or solver correctness claim.
-/

namespace Zetesis.ScopedWork

/-- One cumulative performed count and its currently owned global grant. -/
structure Account where
  charged : Nat
  admitted : Nat
  deriving DecidableEq

/-- The global account owns its performed prefix. -/
def Account.Owned (account : Account) : Prop :=
  account.charged ≤ account.admitted

/-- A lexical source owns an inclusive absolute ceiling. -/
structure Cap where
  ceiling : Nat
  owner : Nat
  deriving DecidableEq

/-- The narrower source wins; equal ceilings belong to the inner source. -/
def select (outer inner : Cap) : Cap :=
  if outer.ceiling < inner.ceiling then outer else inner

/-- Selecting an owner implements the minimum of the two ceilings. -/
theorem select_ceiling (outer inner : Cap) :
    (select outer inner).ceiling = min outer.ceiling inner.ceiling := by
  by_cases tighter : outer.ceiling < inner.ceiling
  · simp [select, tighter, Nat.min_eq_left (Nat.le_of_lt tighter)]
  · have inner_bounded : inner.ceiling ≤ outer.ceiling := by omega
    simp [select, tighter, Nat.min_eq_right inner_bounded]

/-- Strictly tighter enclosing sources retain refusal ownership. -/
theorem select_outer (outer inner : Cap)
    (tighter : outer.ceiling < inner.ceiling) : select outer inner = outer := by
  simp [select, tighter]

/-- Equal ceilings deliberately select the inner owner, not its parent. -/
theorem select_equal_inner (outer inner : Cap)
    (equal : outer.ceiling = inner.ceiling) : select outer inner = inner := by
  simp [select, equal]

/-- Scope restriction hides permits without changing their global owner. -/
def effective (account : Account) (scope : Cap) : Nat :=
  min account.admitted scope.ceiling

/-- The complete request fits the effective admitted allowance. -/
def DemandFits (account : Account) (scope : Cap) (amount : Nat) : Prop :=
  account.charged + amount ≤ effective account scope

/-- Admission under the minimum is exactly admission under both original
ceilings. There is one increment, not one increment per owner. -/
theorem demand_fits_iff (account : Account) (scope : Cap) (amount : Nat) :
    DemandFits account scope amount ↔
      account.charged + amount ≤ account.admitted ∧
      account.charged + amount ≤ scope.ceiling := by
  simp only [DemandFits, effective]
  omega

/-- Atomic admission records one sum and checks both required ceilings. -/
theorem accepted_iff (account : Account) (scope : Cap) (amount result : Nat) :
    AtomicWork.charge account.charged (effective account scope) amount =
        .accepted result ↔
      DemandFits account scope amount ∧ result = account.charged + amount := by
  exact AtomicWork.accepted_iff account.charged (effective account scope) amount result

/-- A completed kernel reports actual work no greater than its admitted bound. -/
def ActualWithin (actual maximum : Nat) : Prop := actual ≤ maximum

/-- Record performed work once, leaving the owned grant unchanged. -/
def perform (account : Account) (actual : Nat) : Account :=
  { account with charged := account.charged + actual }

/-- A completed source receipt is monotone and fits its source ceiling. -/
def RecordedPrefix (before after ceiling : Nat) : Prop :=
  before ≤ after ∧ after ≤ ceiling

/-- An admitted complete bound and a bounded actual receipt establish both
source and global ownership of the recorded step. This supplies a local prefix
fact; the implementation must still establish its actual-work premise.

First expand admission into the two ceilings. Actual work is below the admitted
maximum, so adding it to the unchanged count fits each ceiling. -/
theorem performed_prefix (account : Account) (scope : Cap) (maximum actual : Nat)
    (fits : DemandFits account scope maximum) (bounded : ActualWithin actual maximum) :
    RecordedPrefix account.charged (perform account actual).charged scope.ceiling ∧
      (perform account actual).Owned ∧
      (perform account actual).admitted = account.admitted := by
  have ceilings : account.charged + maximum ≤ account.admitted ∧
      account.charged + maximum ≤ scope.ceiling :=
    (demand_fits_iff account scope maximum).mp fits
  have actual_bounded : actual ≤ maximum := bounded
  constructor
  · show account.charged ≤ account.charged + actual ∧
      account.charged + actual ≤ scope.ceiling
    omega
  · constructor
    · show account.charged + actual ≤ account.admitted
      omega
    · rfl

/-- Consecutive bounded steps compose into one source receipt. -/
theorem prefix_trans (before middle after ceiling : Nat)
    (first : RecordedPrefix before middle ceiling)
    (second : RecordedPrefix middle after ceiling) :
    RecordedPrefix before after ceiling := by
  exact ⟨Nat.le_trans first.1 second.1, second.2⟩

/-- The remaining source allowance after its completed performed difference. -/
def remainder (before remaining after : Nat) : Nat :=
  remaining - (after - before)

/-- Completed source settlement partitions its old remainder exactly. The
absolute end is constructed as before+remaining, without word truncation. -/
theorem settlement_exact (before remaining after : Nat)
    (recorded : RecordedPrefix before after (before + remaining)) :
    (after - before) + remainder before remaining after = remaining ∧
      after + remainder before remaining after = before + remaining := by
  have monotone : before ≤ after := recorded.1
  have bounded : after ≤ before + remaining := recorded.2
  have difference_bounded : after - before ≤ remaining := by omega
  have partition : (after - before) + remainder before remaining after = remaining := by
    have taken := WorkPermits.take_partitions_remaining (after - before)
      ⟨remaining, remaining⟩
    simpa only [WorkPermits.Window.taken, WorkPermits.Window.take,
      Nat.min_eq_left difference_bounded, remainder] using taken
  exact ⟨partition, by omega⟩

/-- Two source scopes deduct the same performed difference. Their different
remainders do not introduce a second global charge. The common start models
scopes entered before this shared segment; longer outer histories use prefix_trans. -/
theorem nested_settlement (before outerRemaining innerRemaining after : Nat)
    (outer : RecordedPrefix before after (before + outerRemaining))
    (inner : RecordedPrefix before after (before + innerRemaining)) :
    (after - before) + remainder before outerRemaining after = outerRemaining ∧
      (after - before) + remainder before innerRemaining after = innerRemaining := by
  exact ⟨(settlement_exact before outerRemaining after outer).1,
    (settlement_exact before innerRemaining after inner).1⟩

/-- If an inner scope starts later, its performed difference is only the suffix
of the outer receipt. Both scopes settle from the same final global count. -/
theorem nested_suffix (outerStart innerStart after outerRemaining innerRemaining : Nat)
    (starts_ordered : outerStart ≤ innerStart)
    (outer : RecordedPrefix outerStart after (outerStart + outerRemaining))
    (inner : RecordedPrefix innerStart after (innerStart + innerRemaining)) :
    after - outerStart = (innerStart - outerStart) + (after - innerStart) ∧
      (after - outerStart) + remainder outerStart outerRemaining after = outerRemaining ∧
      (after - innerStart) + remainder innerStart innerRemaining after = innerRemaining := by
  have inner_monotone : innerStart ≤ after := inner.1
  have split_receipt : after - outerStart =
      (innerStart - outerStart) + (after - innerStart) := by omega
  exact ⟨split_receipt, (settlement_exact outerStart outerRemaining after outer).1,
    (settlement_exact innerStart innerRemaining after inner).1⟩

/-- A scoped view owns the account separately from its optional restriction. -/
structure View where
  account : Account
  active : Option Cap

/-- Enter a source while preserving the same global account. -/
def enter (state : View) (source : Cap) : View :=
  { account := state.account
    active := some (match state.active with
      | none => source
      | some outer => select outer source) }

/-- Restore the previous restriction over the current account, not a saved
account snapshot. Valid refills may have changed the currently owned grant. -/
def leave (previous : Option Cap) (current : View) : View :=
  { current with active := previous }

/-- Entering a source neither charges work nor transfers global ownership. -/
theorem enter_preserves_account (state : View) (source : Cap) :
    (enter state source).account = state.account := by
  rfl

/-- Exiting a source retains exactly the current count and current grant. -/
theorem leave_preserves_current (previous : Option Cap) (current : View) :
    (leave previous current).account = current.account := by
  rfl

/-- A view exposes its current effective allowance. -/
def visible (state : View) : Nat :=
  match state.active with
  | none => state.account.admitted
  | some scope => effective state.account scope

/-- Leaving the outermost source exposes the current admitted grant. -/
theorem leave_restores_admitted (current : View) :
    visible (leave none current) = current.account.admitted := by
  rfl

/-- The globally owned unused part remains a partition of the current grant
after exit. This numerical law does not perform a quota callback or refund. -/
theorem leave_preserves_partition (previous : Option Cap) (current : View)
    (owned : current.account.Owned) :
    (leave previous current).account.charged +
      (current.account.admitted - current.account.charged) =
      current.account.admitted := by
  have bounded : current.account.charged ≤ current.account.admitted := owned
  change current.account.charged +
    (current.account.admitted - current.account.charged) = current.account.admitted
  omega

/-- Distinct source identities cannot claim each other's recorded refusal. -/
def DistinctOwners (left right : Nat) : Prop := left ≠ right

/-- Origins relevant to the optional-source decision. `external` includes both
control stops and caller quota errors. Unmarked WorkLimit is modeled as global. -/
inductive Failure (Error : Type) where
  | global
  | source (owner : Nat)
  | external (error : Error)

/-- The global receipt can represent the complete request. -/
def WordRoom (wordMax charged amount : Nat) : Prop := charged + amount ≤ wordMax

/-- Pre-quota request checks: representability precedes optional restriction.
This does not model quota replenishment or the distinct retrospective absorb poll. -/
def boundary (wordMax charged amount : Nat) (scope : Cap) : Option (Failure Unit) :=
  if wordMax < charged + amount then some .global
  else if scope.ceiling < charged + amount then some (.source scope.owner)
  else none

/-- A global overflow remains global even when the optional ceiling is exceeded. -/
theorem overflow_is_global (wordMax charged amount : Nat) (scope : Cap)
    (overflow : ¬ WordRoom wordMax charged amount) :
    boundary wordMax charged amount scope = some .global := by
  have exceeds : wordMax < charged + amount := by
    unfold WordRoom at overflow
    omega
  simp [boundary, exceeds]

/-- Only a representable request can be classified as optional source exhaustion. -/
theorem source_boundary (wordMax charged amount : Nat) (scope : Cap)
    (room : WordRoom wordMax charged amount)
    (exceeds : scope.ceiling < charged + amount) :
    boundary wordMax charged amount scope = some (.source scope.owner) := by
  have no_overflow : ¬ wordMax < charged + amount := by
    unfold WordRoom at room
    omega
  simp [boundary, no_overflow, exceeds]

/-- A scope translates only its own marked refusal to an optional decline. -/
def finish {Error Value : Type} (owner : Nat) :
    Except (Failure Error) Value → Except (Failure Error) (Option Value)
  | .ok value => .ok (some value)
  | .error (.source source) =>
      if source = owner then .ok none else .error (.source source)
  | .error error => .error error

/-- The owning scope translates its own marked refusal to optional decline. -/
theorem finish_own_source {Error Value : Type} (owner : Nat) :
    finish (Error := Error) (Value := Value) owner (.error (.source owner)) =
      .ok none := by
  simp [finish]

/-- A nonzero scope's result translation declines exactly for its own marked
source refusal. Global, external and foreign-source failures cannot decline. -/
theorem finish_decline_iff {Error Value : Type} (owner : Nat)
    (result : Except (Failure Error) Value) :
    finish owner result = .ok none ↔ result = .error (.source owner) := by
  cases result with
  | ok value => simp [finish]
  | error error =>
    cases error with
    | global => simp [finish]
    | external error => simp [finish]
    | source source =>
      by_cases owns : source = owner
      · simp [finish, owns]
      · simp [finish, owns]

/-- A tighter enclosing source passes through the inner boundary unchanged. -/
theorem finish_foreign_source {Error Value : Type} (owner source : Nat)
    (distinct : DistinctOwners source owner) :
    finish (Error := Error) (Value := Value) owner (.error (.source source)) =
      .error (.source source) := by
  simp [finish, DistinctOwners] at distinct ⊢
  exact distinct

/-- Unmarked global work refusal cannot become an optional decline. -/
theorem finish_global {Error Value : Type} (owner : Nat) :
    finish (Error := Error) (Value := Value) owner (.error .global) =
      .error .global := by
  rfl

/-- Control and caller errors remain unchanged at the optional boundary. -/
theorem finish_external {Error Value : Type} (owner : Nat) (error : Error) :
    finish (Value := Value) owner (.error (.external error)) =
      .error (.external error) := by
  rfl

/-- Zero source allowance selects a branch independent of the operation.
The function is pure; correspondence to skipping a Rust callback is separate. -/
def runOptional {Error Value : Type} (owner remaining : Nat)
    (operation : Unit → Except (Failure Error) Value) :
    Except (Failure Error) (Option Value) :=
  if remaining = 0 then .ok none else finish owner (operation ())

/-- Zero allowance returns decline without using the operation's result. -/
theorem zero_source {Error Value : Type} (owner : Nat)
    (operation : Unit → Except (Failure Error) Value) :
    runOptional owner 0 operation = .ok none := by
  simp [runOptional]

end Zetesis.ScopedWork

import Zetesis.AtomicWork
import Zetesis.WorkPermits
import Zetesis.StorageOwners

/-!
# Admitted native prefixes and reservation settlement

This module models unit admission before recording an operation, exact typed
refusal prefixes and settlement of an admitted conservative reservation.
NativePublication separately composes these receipts with staged publication.

The finite list of operations is the serial runner's decreasing measure. Its
`decideAction` function represents the typed decision for each operation occurrence,
not a verified Rust callback or concurrent execution. An action may include its
occurrence index so that equal payloads can receive different control outcomes.
Its successful decision and AtomicWork together represent one completed logical
admission, not two executed Rust debits. A trace records operations whose admission
returned success and whose native operation begins; an uncharged poll/copy is
not a trace entry. The model excludes panic/unwind, exactly as Meter's bounded
operation contract does. It does not prove allocation capacity, actual callback
order, comparator termination, hash-table behavior, or a Rust memory model.

The layer-budget theorem derives a comparison ceiling from per-layer bounds and
a layer-count bound. Establishing those premises for the executable RUN/BLOCK
sort is independent of this module. NativeSortSchedule derives its concrete
natural-number ceiling, and NativeSortWordSpec names the remaining machine
bridge. No theorem assumes the aggregate comparison-bound conclusion itself.
-/

namespace Zetesis.NativeWorkControl

universe u v w
variable {Action : Type u} {Fault : Type v} {Value : Type w}

/-- A requested typed stop or refusal of the next numerical work unit. -/
inductive Refusal (Fault : Type v) where
  | control (fault : Fault)
  | work

/-- A serial attempt retains its performed prefix and its untouched suffix.
`charged` is the imported receipt plus performed unit operations. -/
structure Receipt (Action : Type u) (Fault : Type v) where
  performed : List Action
  pending : List Action
  charged : Nat
  stopped : Option (Refusal Fault)

/-- The operation trace is recorded only after its typed and numeric admission.
A refused next operation stays at the front of the untouched suffix. -/
def run (decideAction : Action → Except Fault Unit) (limit before : Nat) :
    List Action → Receipt Action Fault
  | [] => ⟨[], [], before, none⟩
  | action :: rest =>
    match decideAction action with
    | .error fault => ⟨[], action :: rest, before, some (.control fault)⟩
    | .ok () =>
      match AtomicWork.charge before limit 1 with
      | .refused _ => ⟨[], action :: rest, before, some .work⟩
      | .accepted next =>
        let tail := run decideAction limit next rest
        { tail with performed := action :: tail.performed }

/-- Performed and untouched operations preserve every original occurrence. -/
def PrefixExact (input : List Action) (receipt : Receipt Action Fault) : Prop :=
  receipt.performed ++ receipt.pending = input

/-- Every unit in the imported-plus-performed receipt has an operation owner. -/
def ReceiptExact (before : Nat) (receipt : Receipt Action Fault) : Prop :=
  receipt.charged = before + receipt.performed.length

/-- Every performed operation received a successful typed admission. -/
def AllAdmitted (decideAction : Action → Except Fault Unit) (actions : List Action) : Prop :=
  ∀ action, action ∈ actions → decideAction action = .ok ()

/-- A typed decision refuses the next operation; this does not describe the
runner's result and is independent of any proposed prefix-preservation law. -/
def RefusedRequest (decideAction : Action → Except Fault Unit) (action : Action)
    (fault : Fault) : Prop := decideAction action = .error fault

/-- Serial admission neither loses operations nor runs beyond a refused prefix.
Induct on the input: refusal retains it whole, while acceptance prepends the
one admitted occurrence to the recursively established partition. -/
theorem run_prefix (decideAction : Action → Except Fault Unit) (limit before : Nat)
    (input : List Action) : PrefixExact input (run decideAction limit before input) := by
  induction input generalizing before with
  | nil => rfl
  | cons action rest induction =>
    cases decision : decideAction action with
    | error fault => simp [PrefixExact, run, decision]
    | ok acceptedUnit =>
      cases acceptedUnit
      cases admission : AtomicWork.charge before limit 1 with
      | refused recorded => simp [PrefixExact, run, decision, admission]
      | accepted next =>
        have tailPartition : PrefixExact rest (run decideAction limit next rest) := induction next
        show (run decideAction limit before (action :: rest)).performed ++
          (run decideAction limit before (action :: rest)).pending = action :: rest
        simpa only [run, decision, admission, List.cons_append] using
          congrArg (List.cons action) tailPartition

/-- A stopped result retains exactly the units admitted before the stop.
The accepted branch uses AtomicWork's additive receipt rather than assuming
that the recursively returned receipt already equals the final conclusion. -/
theorem run_receipt (decideAction : Action → Except Fault Unit) (limit before : Nat)
    (input : List Action) : ReceiptExact before (run decideAction limit before input) := by
  induction input generalizing before with
  | nil => simp [ReceiptExact, run]
  | cons action rest induction =>
    cases decision : decideAction action with
    | error fault => simp [ReceiptExact, run, decision]
    | ok acceptedUnit =>
      cases acceptedUnit
      cases admission : AtomicWork.charge before limit 1 with
      | refused recorded => simp [ReceiptExact, run, decision, admission]
      | accepted next =>
        have nextReceipt : next = before + 1 :=
          AtomicWork.accepted_additive before limit 1 next admission
        have tailReceipt : (run decideAction limit next rest).charged =
            next + (run decideAction limit next rest).performed.length := induction next
        simp only [ReceiptExact, run, decision, admission, List.length_cons]
        omega

/-- No operation in a returned prefix can have a refused typed admission. -/
theorem run_admitted (decideAction : Action → Except Fault Unit) (limit before : Nat)
    (input : List Action) : AllAdmitted decideAction (run decideAction limit before input).performed := by
  induction input generalizing before with
  | nil => simp [AllAdmitted, run]
  | cons action rest induction =>
    cases decision : decideAction action with
    | error fault => simp [AllAdmitted, run, decision]
    | ok acceptedUnit =>
      cases acceptedUnit
      cases admission : AtomicWork.charge before limit 1 with
      | refused recorded => simp [AllAdmitted, run, decision, admission]
      | accepted next =>
        have tailAdmitted : AllAdmitted decideAction (run decideAction limit next rest).performed := induction next
        intro member present
        simp only [run, decision, admission] at present
        rcases List.mem_cons.mp present with same | later
        · subst member
          exact decision
        · exact tailAdmitted member later

/-- The three serial obligations compose: exact ordered partition, exact charged
prefix and successful admission for every performed operation. -/
theorem typed_prefix_contract (decideAction : Action → Except Fault Unit) (limit before : Nat)
    (input : List Action) :
    PrefixExact input (run decideAction limit before input) ∧
    ReceiptExact before (run decideAction limit before input) ∧
    AllAdmitted decideAction (run decideAction limit before input).performed := by
  exact ⟨run_prefix decideAction limit before input,
    run_receipt decideAction limit before input, run_admitted decideAction limit before input⟩

/-- A refused first decision performs no operation and preserves the supplied
receipt and full suffix, with the exact error value. -/
theorem refused_head_performs_nothing (decideAction : Action → Except Fault Unit)
    (limit before : Nat) (action : Action) (rest : List Action) (fault : Fault)
    (refused : RefusedRequest decideAction action fault) :
    run decideAction limit before (action :: rest) =
      ⟨[], action :: rest, before, some (.control fault)⟩ := by
  have decision : decideAction action = .error fault := refused
  simp only [run, decision]

/-- Applying only the admitted trace cannot apply the refused first operation.
This is a denotational effect law, not a proof that Rust invokes no callback. -/
theorem refused_head_has_no_effect (decideAction : Action → Except Fault Unit)
    (limit before : Nat) (action : Action) (rest : List Action) (fault : Fault)
    (effect : Value → Action → Value) (initial : Value)
    (refused : RefusedRequest decideAction action fault) :
    (run decideAction limit before (action :: rest)).performed.foldl effect initial = initial := by
  rw [refused_head_performs_nothing decideAction limit before action rest fault refused]
  rfl

/-- The next numerical work unit exceeds the current inclusive ceiling. -/
def NumericallyRefused (before limit : Nat) : Prop := limit < before + 1

/-- Even after a successful nonnumeric decision, a refused unit is not part of
performed work and the earlier receipt remains exact. -/
theorem numeric_refusal_preserves_prefix (decideAction : Action → Except Fault Unit)
    (limit before : Nat) (action : Action) (rest : List Action)
    (decision : decideAction action = .ok ()) (refused : NumericallyRefused before limit) :
    run decideAction limit before (action :: rest) =
      ⟨[], action :: rest, before, some .work⟩ := by
  have excess : limit < before + 1 := refused
  have refusal : AtomicWork.charge before limit 1 = .refused before :=
    (AtomicWork.refused_iff before limit 1 before).mpr ⟨excess, rfl⟩
  simp only [run, decision, refusal]

/-- Each actual comparison layer has at most one comparison per input item. -/
def PerLayerBound (count : Nat) (layers : List Nat) : Prop :=
  ∀ comparisons ∈ layers, comparisons ≤ count

/-- The represented fixed schedule has at most this many logical layers. -/
def LayerDepth (depth : Nat) (layers : List Nat) : Prop := layers.length ≤ depth + 1

/-- Per-layer comparison bounds imply the conservative whole-sort reservation.
Neither premise asserts the aggregate conclusion. The Rust correspondence must
supply its actual layer decomposition and the log-derived depth bound. -/
theorem comparison_bound_from_layers (count depth : Nat) (layers : List Nat)
    (bounded : PerLayerBound count layers) (depthBound : LayerDepth depth layers) :
    layers.sum ≤ count * (depth + 1) := by
  have perLayer : layers.sum ≤ layers.length * count :=
    StorageOwners.sum_within_reservations layers count bounded
  have levels : layers.length ≤ depth + 1 := depthBound
  have enlarged : layers.length * count ≤ (depth + 1) * count :=
    Nat.mul_le_mul_right count levels
  calc
    layers.sum ≤ layers.length * count := perLayer
    _ ≤ (depth + 1) * count := enlarged
    _ = count * (depth + 1) := Nat.mul_comm _ _

/-- The complete conservative grant fits the source's still available permits. -/
def ReservationFits (maximum : Nat) (source : WorkPermits.Ledger) : Prop :=
  maximum ≤ source.available

/-- The returned actual work belongs to, and fits inside, this reservation. -/
def ActualWithin (actual maximum : Nat) : Prop := actual ≤ maximum

/-- Reserving a conservative maximum and then settling the actual typed outcome
commits exactly actual work, restores all other outstanding grants, and returns
all unused permits. The result's value/error is intentionally absent: the same
settlement applies on either normal success or typed refusal, never on unwind. -/
theorem reserved_attempt_settles_actual (limit maximum actual : Nat)
    (source : WorkPermits.Ledger)
    (conserved : WorkPermits.Conserves limit source)
    (admitted : ReservationFits maximum source)
    (bounded : ActualWithin actual maximum) :
    WorkPermits.Conserves limit
      (WorkPermits.settle maximum actual (WorkPermits.grant maximum source)) ∧
    (WorkPermits.settle maximum actual (WorkPermits.grant maximum source)).spent =
      source.spent + actual ∧
    (WorkPermits.settle maximum actual (WorkPermits.grant maximum source)).outstanding =
      source.outstanding ∧
    (WorkPermits.settle maximum actual (WorkPermits.grant maximum source)).available =
      source.available - actual := by
  have fits : maximum ≤ source.available := admitted
  have consumed : actual ≤ maximum := bounded
  have granted : WorkPermits.Conserves limit (WorkPermits.grant maximum source) :=
    WorkPermits.grant_conserves limit maximum source conserved fits
  have owned : maximum ≤ (WorkPermits.grant maximum source).outstanding := by
    simp only [WorkPermits.grant]
    omega
  have settled : WorkPermits.Conserves limit
      (WorkPermits.settle maximum actual (WorkPermits.grant maximum source)) :=
    WorkPermits.settle_conserves limit maximum actual
      (WorkPermits.grant maximum source) granted owned consumed
  refine ⟨settled, ?_, ?_, ?_⟩
  · rfl
  · simp only [WorkPermits.settle, WorkPermits.grant]
    omega
  · simp only [WorkPermits.settle, WorkPermits.grant]
    omega

end Zetesis.NativeWorkControl

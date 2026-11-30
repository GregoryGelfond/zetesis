import Init

/-!
# First-touch neutral counters in Used replay

A chain's neutral counter counts the operand events the closure has processed at
the chain's neutral polarity: failing operands of a disjunction, holding operands
of a conjunction. The count is processed evidence. It may lag the operands'
truth bits while their events are queued, so it cannot be recomputed from those
bits. A Used replay starts from the refuted region's abandoned knowledge, whose
cells hold stale counts. Instead of clearing every cell before each fresh pass,
the replay keeps one initialization tag per chain. A clear tag means the count
is zero whatever the cell holds. The first access to a chain zeroes its cell and
then publishes its tag; later accesses use the cell.

The objects are physical cells, tags and the eager counts they represent
(`Represents`); the first-touch boundary (`touch`, `prepare`); the adapter's read
and increment (`read`, `increment`) beside the eager ones (`accessEager`); and
closures that finish or make one counter access and continue (`Step`,
`runEager`, `runFirstTouch`).

Clearing every tag represents the eager reset to zero
(`clear_represents_zero`). A first touch of an untagged chain preserves every
represented count (`first_touch_preserves`), leaves the chain tagged with its
cell holding its count, zero (`first_touch_reads_zero`), and changes no other
chain (`first_touch_local`). The adapter returns the eager values and keeps the
representation (`read_corresponds`, `increment_corresponds`), so a physical
increment fits every width the eager one fits (`increment_fits`). A cell write
whose tag is not yet published changes no represented count
(`typed_prefix_unpublished`), whereas an interrupted tag clear can expose an
earlier pass's count (`partial_clear_exposes_stale`). A closure whose next
operation reads counters only through the adapter (`AccessComplete`) makes the
same accesses and reaches the same outcome over first-touch storage as over
eager storage (`first_touch_run_agrees`). Started from cleared tags it agrees
with the eager reset to zero, whatever the abandoned cells hold
(`first_touch_replay_agrees`), and a finished first-touch replay has the eager
replay's result (`completed_first_touch_result`).

Counts are acceleration state, not premises. The chain laws (`FormulaChains`;
for reasons, `UsedBooleanReasons.disjunction_all_false`, `disjunction_unit`,
`conjunction_all_true` and `conjunction_unit`) decide a chain from its operands'
knowledge, and a count only records how many neutral operand events were
processed. This module shows that first-touch storage returns the same counts at
the same operations. It does not re-prove the chain laws, and no count enters a
reason cone.

Rust correspondence, not established here: in `zetesis-ferraris` the tags are a
packed bitmap owned by one Used capture; every chain identifier is below the
narrower's chain count and indexes both the counter slice and one tag bit; the
closure holds its counts only as `NeutralCounts` typed by its own mode, whose
reads and updates take that mode's hooks, so the bounded hooks route every
neutral-counter access (`NarrowingState::operand_changed` and `teach_chain`)
through the adapter by construction while ordinary hooks read the cells
directly; and compact counter widths, word addressing, allocation, work tariffs
and interruption prefixes follow their Rust contracts. Fuel counts completed
closure operations, not Meter visits.
-/
namespace Zetesis.UsedNeutralInitialization

universe u v w x

section Representation

variable {ι : Type u}

/-- Physical cells and initialization tags represent the eager counts: a tagged
chain's count is its cell, and an untagged chain's count is zero whatever its
cell holds. -/
def Represents (cells : ι → Nat) (tags : ι → Bool) (counts : ι → Nat) : Prop :=
  ∀ i, counts i = if tags i then cells i else 0

/-- Clearing every tag represents the eager reset to zero, whatever the
abandoned cells hold. -/
theorem clear_represents_zero (cells : ι → Nat) :
    Represents cells (fun _ => false) (fun _ => 0) := by
  intro i
  simp

/-- A tagged cell holds its chain's count. -/
theorem tagged_cell_exact {cells : ι → Nat} {tags : ι → Bool} {counts : ι → Nat}
    (represents : Represents cells tags counts) {i : ι} (tagged : tags i = true) :
    cells i = counts i := by
  have count : counts i = if tags i then cells i else 0 := represents i
  simp only [tagged, if_true] at count
  exact count.symm

/-- An untagged chain counts zero, whatever its cell holds. -/
theorem untagged_count_zero {cells : ι → Nat} {tags : ι → Bool} {counts : ι → Nat}
    (represents : Represents cells tags counts) {i : ι} (untagged : tags i = false) :
    counts i = 0 := by
  have count : counts i = if tags i then cells i else 0 := represents i
  simpa [untagged] using count

/-- An interrupted tag clear is not a reset: of two chains whose earlier pass
left both tagged with count seven, a clear stopped after the first leaves the
second reading seven. Rust never starts a closure after a refused reset. -/
theorem partial_clear_exposes_stale :
    ¬ Represents (fun _ : Bool => 7) (fun chain => chain) (fun _ => 0) := by
  intro represents
  have stale := represents true
  simp at stale

end Representation

section FirstTouch

variable {ι : Type u} [DecidableEq ι]

/-- `f` with its value at `i` replaced: one cell or tag write. -/
def write {γ : Type v} (f : ι → γ) (i : ι) (value : γ) : ι → γ :=
  fun j => if j = i then value else f j

/-- The first touch of chain `i`: zero its cell, then publish its tag. -/
def touch (cells : ι → Nat) (tags : ι → Bool) (i : ι) : (ι → Nat) × (ι → Bool) :=
  (write cells i 0, write tags i true)

/-- A first touch of an untagged chain preserves every represented count. The
untagged premise is essential: zeroing a tagged cell would lose its processed
events. -/
theorem first_touch_preserves {cells : ι → Nat} {tags : ι → Bool} {counts : ι → Nat}
    (represents : Represents cells tags counts) {i : ι} (untagged : tags i = false) :
    Represents (touch cells tags i).1 (touch cells tags i).2 counts := by
  intro j
  by_cases target : j = i
  · have zero : counts i = 0 := untagged_count_zero represents untagged
    rw [target]
    simp [touch, write, zero]
  · have unchanged : counts j = if tags j then cells j else 0 := represents j
    simpa [touch, write, target] using unchanged

/-- After a first touch of an untagged chain, the chain is tagged and its cell
holds its count, zero. -/
theorem first_touch_reads_zero {cells : ι → Nat} {tags : ι → Bool} {counts : ι → Nat}
    (represents : Represents cells tags counts) {i : ι} (untagged : tags i = false) :
    (touch cells tags i).2 i = true ∧ (touch cells tags i).1 i = counts i := by
  have zero : counts i = 0 := untagged_count_zero represents untagged
  simp [touch, write, zero]

/-- A first touch changes neither the cell nor the tag of any other chain. -/
theorem first_touch_local (cells : ι → Nat) (tags : ι → Bool) {i j : ι} (other : j ≠ i) :
    (touch cells tags i).1 j = cells j ∧ (touch cells tags i).2 j = tags j := by
  simp [touch, write, other]

/-- The first-touch boundary of chain `i`: a tagged chain is left alone, and an
untagged one is touched. -/
def prepare (cells : ι → Nat) (tags : ι → Bool) (i : ι) : (ι → Nat) × (ι → Bool) :=
  if tags i then (cells, tags) else touch cells tags i

/-- The boundary preserves every represented count. -/
theorem prepare_preserves {cells : ι → Nat} {tags : ι → Bool} {counts : ι → Nat}
    (represents : Represents cells tags counts) (i : ι) :
    Represents (prepare cells tags i).1 (prepare cells tags i).2 counts := by
  cases tagged : tags i with
  | true => simpa [prepare, tagged] using represents
  | false => simpa [prepare, tagged] using first_touch_preserves represents tagged

/-- After the boundary the chain is tagged and its cell holds its count. -/
theorem prepare_reads_count {cells : ι → Nat} {tags : ι → Bool} {counts : ι → Nat}
    (represents : Represents cells tags counts) (i : ι) :
    (prepare cells tags i).2 i = true ∧ (prepare cells tags i).1 i = counts i := by
  cases tagged : tags i with
  | true => simp [prepare, tagged, tagged_cell_exact represents tagged]
  | false => simpa [prepare, tagged] using first_touch_reads_zero represents tagged

/-- The adapter's read: cross the boundary, then read the cell. -/
def read (cells : ι → Nat) (tags : ι → Bool) (i : ι) : Nat × (ι → Nat) × (ι → Bool) :=
  let prepared := prepare cells tags i
  (prepared.1 i, prepared.1, prepared.2)

/-- The adapter's increment: cross the boundary, count one more processed
neutral operand in the cell, and read the new count. -/
def increment (cells : ι → Nat) (tags : ι → Bool) (i : ι) : Nat × (ι → Nat) × (ι → Bool) :=
  let prepared := prepare cells tags i
  let count := prepared.1 i + 1
  (count, write prepared.1 i count, prepared.2)

/-- A read returns the eager count and keeps the representation. -/
theorem read_corresponds {cells : ι → Nat} {tags : ι → Bool} {counts : ι → Nat}
    (represents : Represents cells tags counts) (i : ι) :
    (read cells tags i).1 = counts i ∧
      Represents (read cells tags i).2.1 (read cells tags i).2.2 counts :=
  ⟨(prepare_reads_count represents i).2, prepare_preserves represents i⟩

/-- An increment returns the eager incremented count and represents the eager
increment. -/
theorem increment_corresponds {cells : ι → Nat} {tags : ι → Bool} {counts : ι → Nat}
    (represents : Represents cells tags counts) (i : ι) :
    (increment cells tags i).1 = counts i + 1 ∧
      Represents (increment cells tags i).2.1 (increment cells tags i).2.2
        (write counts i (counts i + 1)) := by
  have readable := prepare_reads_count represents i
  have kept := prepare_preserves represents i
  constructor
  · simp [increment, readable.2]
  · intro j
    by_cases target : j = i
    · rw [target]
      simp [increment, write, readable.1, readable.2]
    · have unchanged := kept j
      simpa [increment, write, target] using unchanged

/-- A machine width holds a count. -/
def CountFits (bound count : Nat) : Prop := count ≤ bound

/-- The physical value an increment writes is the eager incremented count, so it
fits every width the eager count fits: first touch introduces no overflow. A
stale cell incremented without its first touch could exceed the width. -/
theorem increment_fits {cells : ι → Nat} {tags : ι → Bool} {counts : ι → Nat}
    (represents : Represents cells tags counts) (i : ι) {bound : Nat}
    (fits : CountFits bound (counts i + 1)) :
    CountFits bound ((increment cells tags i).2.1 i) := by
  have written : (increment cells tags i).2.1 i = counts i + 1 := by
    simp [increment, write, (prepare_reads_count represents i).2]
  unfold CountFits
  rw [written]
  exact fits

/-- A cell written before its tag is published, as by a first touch refused
after zeroing its cell, changes no represented count: an untagged chain reads
zero whatever its cell holds. A refusal before the write leaves the state
itself unchanged. -/
theorem typed_prefix_unpublished {cells : ι → Nat} {tags : ι → Bool} {counts : ι → Nat}
    (represents : Represents cells tags counts) {i : ι} (untagged : tags i = false)
    (value : Nat) : Represents (write cells i value) tags counts := by
  intro j
  by_cases target : j = i
  · have zero : counts i = 0 := untagged_count_zero represents untagged
    rw [target]
    simp [untagged, zero]
  · have unchanged : counts j = if tags j then cells j else 0 := represents j
    simpa [write, target] using unchanged

end FirstTouch

/-- A counter access a closure makes: read a chain's count, or count one more
processed neutral operand and read the new count. -/
inductive Access (ι : Type u) where
  | read (chain : ι)
  | increment (chain : ι)

/-- One completed closure operation: finish with a result, or make one counter
access and continue from a semantic state that may depend on the value
returned. -/
inductive Step (ι : Type u) (σ : Type v) (β : Type w) where
  | finished (result : β)
  | access (counter : Access ι) (continuation : Nat → σ)

/-- The outcome of a finite prefix: still pending, or finished with a result. -/
inductive Outcome (σ : Type v) (β : Type w) where
  | pending (semantic : σ)
  | finished (result : β)

section Replay

variable {ι : Type u} [DecidableEq ι] {σ : Type v} {β : Type w}

/-- An access to eager storage, which holds the counts themselves. -/
def accessEager (counts : ι → Nat) : Access ι → Nat × (ι → Nat)
  | .read i => (counts i, counts)
  | .increment i => (counts i + 1, write counts i (counts i + 1))

/-- An access to first-touch storage through the adapter. -/
def accessFirstTouch (cells : ι → Nat) (tags : ι → Bool) :
    Access ι → Nat × (ι → Nat) × (ι → Bool)
  | .read i => read cells tags i
  | .increment i => increment cells tags i

/-- Every access returns the eager value and keeps the representation. -/
theorem access_corresponds {cells : ι → Nat} {tags : ι → Bool} {counts : ι → Nat}
    (represents : Represents cells tags counts) (counter : Access ι) :
    (accessFirstTouch cells tags counter).1 = (accessEager counts counter).1 ∧
      Represents (accessFirstTouch cells tags counter).2.1
        (accessFirstTouch cells tags counter).2.2 (accessEager counts counter).2 := by
  cases counter with
  | read i => exact read_corresponds represents i
  | increment i => exact increment_corresponds represents i

/-- The closure reads counter storage only through the adapter: its next
operation factors through its semantic state. This is a one-operation
read-dependency premise on the Rust closure, not an assumed equality of runs. -/
def AccessComplete {Store : Type x} (next : σ × Store → Step ι σ β)
    (kernel : σ → Step ι σ β) : Prop :=
  ∀ state, next state = kernel state.1

/-- A prefix of completed operations over eager storage. -/
def runEager (next : σ × (ι → Nat) → Step ι σ β) : Nat → σ → (ι → Nat) → Outcome σ β
  | 0, semantic, _ => .pending semantic
  | fuel + 1, semantic, counts =>
      match next (semantic, counts) with
      | .finished result => .finished result
      | .access counter continuation =>
          runEager next fuel (continuation (accessEager counts counter).1)
            (accessEager counts counter).2

/-- A prefix of completed operations over first-touch storage. -/
def runFirstTouch (next : σ × ((ι → Nat) × (ι → Bool)) → Step ι σ β) :
    Nat → σ → (ι → Nat) → (ι → Bool) → Outcome σ β
  | 0, semantic, _, _ => .pending semantic
  | fuel + 1, semantic, cells, tags =>
      match next (semantic, (cells, tags)) with
      | .finished result => .finished result
      | .access counter continuation =>
          runFirstTouch next fuel (continuation (accessFirstTouch cells tags counter).1)
            (accessFirstTouch cells tags counter).2.1 (accessFirstTouch cells tags counter).2.2

/-- The same closure, reading counters only through accesses, reaches the same
outcome over first-touch storage as over the eager storage it represents, after
every completed prefix.

Proof outline: by induction on fuel. Both selectors reduce to the same kernel
operation. A finished operation gives the same result; an access returns the
same value on both sides (`access_corresponds`), so the continuation receives the
same semantic state, and the new storage still represents the new counts. -/
theorem first_touch_run_agrees
    (nextEager : σ × (ι → Nat) → Step ι σ β)
    (nextFirstTouch : σ × ((ι → Nat) × (ι → Bool)) → Step ι σ β)
    (kernel : σ → Step ι σ β)
    (eagerComplete : AccessComplete nextEager kernel)
    (firstTouchComplete : AccessComplete nextFirstTouch kernel)
    (fuel : Nat) (semantic : σ) (cells : ι → Nat) (tags : ι → Bool) (counts : ι → Nat)
    (represents : Represents cells tags counts) :
    runFirstTouch nextFirstTouch fuel semantic cells tags =
      runEager nextEager fuel semantic counts := by
  induction fuel generalizing semantic cells tags counts with
  | zero => rfl
  | succ fuel induction =>
    have sameEager : nextEager (semantic, counts) = kernel semantic :=
      eagerComplete (semantic, counts)
    have sameFirstTouch : nextFirstTouch (semantic, (cells, tags)) = kernel semantic :=
      firstTouchComplete (semantic, (cells, tags))
    cases operation : kernel semantic with
    | finished result =>
      simp only [runFirstTouch, runEager, sameEager, sameFirstTouch, operation]
    | access counter continuation =>
      have corresponds := access_corresponds represents counter
      have suffix := induction (continuation (accessEager counts counter).1)
        (accessFirstTouch cells tags counter).2.1 (accessFirstTouch cells tags counter).2.2
        (accessEager counts counter).2 corresponds.2
      simp only [runFirstTouch, runEager, sameEager, sameFirstTouch, operation, corresponds.1]
      exact suffix

/-- A replay started from cleared tags agrees with one started from the eager
reset to zero, whatever the abandoned cells hold. -/
theorem first_touch_replay_agrees
    (nextEager : σ × (ι → Nat) → Step ι σ β)
    (nextFirstTouch : σ × ((ι → Nat) × (ι → Bool)) → Step ι σ β)
    (kernel : σ → Step ι σ β)
    (eagerComplete : AccessComplete nextEager kernel)
    (firstTouchComplete : AccessComplete nextFirstTouch kernel)
    (fuel : Nat) (semantic : σ) (cells : ι → Nat) :
    runFirstTouch nextFirstTouch fuel semantic cells (fun _ => false) =
      runEager nextEager fuel semantic (fun _ => 0) :=
  first_touch_run_agrees nextEager nextFirstTouch kernel eagerComplete firstTouchComplete
    fuel semantic cells (fun _ => false) (fun _ => 0) (clear_represents_zero cells)

/-- A finished first-touch replay has the eager replay's result: the same
verdict and, for a logged replay, the same complete cone. This says nothing
about bounded completion; a pending replay cannot supply the hypothesis. -/
theorem completed_first_touch_result
    (nextEager : σ × (ι → Nat) → Step ι σ β)
    (nextFirstTouch : σ × ((ι → Nat) × (ι → Bool)) → Step ι σ β)
    (kernel : σ → Step ι σ β)
    (eagerComplete : AccessComplete nextEager kernel)
    (firstTouchComplete : AccessComplete nextFirstTouch kernel)
    (fuel : Nat) (semantic : σ) (cells : ι → Nat) (result : β)
    (finished : runFirstTouch nextFirstTouch fuel semantic cells (fun _ => false) =
      .finished result) :
    runEager nextEager fuel semantic (fun _ => 0) = .finished result :=
  (first_touch_replay_agrees nextEager nextFirstTouch kernel eagerComplete
    firstTouchComplete fuel semantic cells).symm.trans finished

end Replay

end Zetesis.UsedNeutralInitialization

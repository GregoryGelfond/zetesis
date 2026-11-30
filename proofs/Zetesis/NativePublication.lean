import Zetesis.AtomCatalogs
import Zetesis.NativeWorkControl

/-!
# Staged native publication

Preparatory writes append to a private arena suffix or a replacement table.
They never change the old visible identities or the retained open generation.
On a typed refusal, truncating that suffix and discarding the replacement table
restores the logical starting state. On commit, appending any prepared suffix
preserves every old identity.

The operation list is finite and is the recursion measure. These laws derive
preservation from the definitions of the two permitted writes; no premise merely
asserts that a complete preparation has the desired result. They do not prove
that arbitrary Rust code uses only these writes, that a hash table decodes the
arena, that the copied suffix is sorted, or that a remap is complete. Those are
separate representation obligations. The model is logical content, not capacity
or RSS. An aborted Rust attempt may retain grown capacity while preserving this
state. Panic/unwind and asynchronous publication are outside this model.
-/

namespace Zetesis.NativePublication

universe u
variable {Atom : Type u}

/-- Visible identities and retained open values remain distinct from the arena
under construction and its private replacement table entries. -/
structure Stage (Atom : Type u) where
  visible : List Atom
  opened : List Atom
  arena : List Atom
  replacement : List Nat

/-- Begin a transaction with no private suffix and no replacement membership. -/
def begin (visible opened : List Atom) : Stage Atom :=
  ⟨visible, opened, visible, []⟩

/-- The two writes allowed during preparation. A table write is an identity,
not an assertion that its lookup is already valid. -/
inductive Write (Atom : Type u) where
  | arena (value : Atom)
  | table (identity : Nat)

/-- Apply one private preparatory write. Neither branch modifies visibility or
open ownership. -/
def applyWrite (write : Write Atom) (state : Stage Atom) : Stage Atom :=
  match write with
  | .arena value => { state with arena := state.arena ++ [value] }
  | .table identity => { state with replacement := state.replacement ++ [identity] }

/-- Execute a finite sequence in its original order. A typed stopped prefix is
represented by choosing just that prefix as `writes`. -/
def prepare : List (Write Atom) → Stage Atom → Stage Atom
  | [], state => state
  | write :: rest, state => prepare rest (applyWrite write state)

/-- Preparatory writes preserve their old visibility and open owner, and append
only after the previously prepared arena. -/
def Extends (before after : Stage Atom) : Prop :=
  after.visible = before.visible ∧ after.opened = before.opened ∧
    ∃ suffix, after.arena = before.arena ++ suffix

/-- A single permitted write preserves the owners and appends at most one value.
Each case follows the concrete field updated by that write. -/
theorem one_write_extends (write : Write Atom) (state : Stage Atom) :
    Extends state (applyWrite write state) := by
  cases write with
  | arena value => exact ⟨rfl, rfl, [value], rfl⟩
  | table identity => exact ⟨rfl, rfl, [], (List.append_nil state.arena).symm⟩

/-- Extension composes by appending the two private suffixes. The premises refer
to two adjacent steps, not to the desired whole-transaction conclusion. -/
theorem extension_transitive (first middle last : Stage Atom)
    (firstStep : Extends first middle) (lastStep : Extends middle last) :
    Extends first last := by
  rcases firstStep with ⟨visibleMiddle, openMiddle, firstSuffix, arenaMiddle⟩
  rcases lastStep with ⟨visibleLast, openLast, lastSuffix, arenaLast⟩
  refine ⟨visibleLast.trans visibleMiddle, openLast.trans openMiddle,
    firstSuffix ++ lastSuffix, ?_⟩
  calc
    last.arena = middle.arena ++ lastSuffix := arenaLast
    _ = (first.arena ++ firstSuffix) ++ lastSuffix := by rw [arenaMiddle]
    _ = first.arena ++ (firstSuffix ++ lastSuffix) := List.append_assoc _ _ _

/-- Every finite preparation prefix preserves the owners and old arena prefix.
The induction composes the current single write with the remaining suffix. -/
theorem preparation_extends (writes : List (Write Atom)) (state : Stage Atom) :
    Extends state (prepare writes state) := by
  induction writes generalizing state with
  | nil => exact ⟨rfl, rfl, [], (List.append_nil state.arena).symm⟩
  | cons write rest induction =>
    have current : Extends state (applyWrite write state) := one_write_extends write state
    have remaining : Extends (applyWrite write state)
        (prepare rest (applyWrite write state)) := induction (applyWrite write state)
    exact extension_transitive state (applyWrite write state)
      (prepare rest (applyWrite write state)) current remaining

/-- Abort restores the saved arena length and discards unpublished membership.
Visible and open fields were never changed by preparation. -/
def abort (savedLength : Nat) (state : Stage Atom) : Stage Atom :=
  { state with arena := state.arena.take savedLength, replacement := [] }

/-- Any typed stopped prefix restores the original logical owners and contents.
The private suffix may be arbitrarily long: its truncation is justified by the
proved extension invariant, not an assumed whole-result equality. -/
theorem aborted_prefix_restores (visible opened : List Atom)
    (writes : List (Write Atom)) :
    abort visible.length (prepare writes (begin visible opened)) = begin visible opened := by
  have preserved : Extends (begin visible opened)
      (prepare writes (begin visible opened)) :=
    preparation_extends writes (begin visible opened)
  rcases preserved with ⟨visibleSame, openSame, suffix, arenaSame⟩
  have arenaRestored :
      (prepare writes (begin visible opened)).arena.take visible.length = visible := by
    rw [arenaSame]
    simp [begin]
  change Stage.mk (prepare writes (begin visible opened)).visible
      (prepare writes (begin visible opened)).opened
      ((prepare writes (begin visible opened)).arena.take visible.length) [] = _
  rw [visibleSame, openSame, arenaRestored]
  rfl

/-- The logical commit selects the prepared arena. Actual replacement-table and
remap publication must still refine this operation. -/
def publish (state : Stage Atom) : List Atom := state.arena

/-- An identity belongs to the already published prefix. -/
def OldIdentity (visible : List Atom) (position : Nat) : Prop := position < visible.length

/-- Publishing a prepared suffix preserves every old identity. Correct ordering
and identity assignment for new values are supplied separately by the content
order and remap laws. -/
theorem publication_preserves_old_identity (visible opened : List Atom)
    (writes : List (Write Atom)) (position : Nat)
    (old : OldIdentity visible position) :
    (publish (prepare writes (begin visible opened)))[position]? = visible[position]? := by
  have preserved : Extends (begin visible opened)
      (prepare writes (begin visible opened)) :=
    preparation_extends writes (begin visible opened)
  rcases preserved with ⟨_visibleSame, _openSame, suffix, arenaSame⟩
  have present : position < visible.length := old
  calc
    (publish (prepare writes (begin visible opened)))[position]? =
        (visible ++ suffix)[position]? := by rw [publish, arenaSame]; rfl
    _ = AtomCatalogs.lookup visible suffix position :=
      AtomCatalogs.commit_preserves_lookup visible suffix position
    _ = visible[position]? :=
      AtomCatalogs.append_preserves_identity visible suffix position present

/-- Logical rollback does not erase the charged work of the attempted prefix.
This composes the admission recursion with staged-owner restoration. A typed
error can therefore leave an unchanged semantic owner and a nonzero receipt. -/
theorem stopped_attempt_preserves_owner_and_receipt {Fault : Type}
    (visible opened : List Atom)
    (decideAction : Write Atom → Except Fault Unit) (limit before : Nat)
    (writes : List (Write Atom)) :
    abort visible.length
        (prepare (NativeWorkControl.run decideAction limit before writes).performed
          (begin visible opened)) = begin visible opened ∧
    NativeWorkControl.ReceiptExact before
      (NativeWorkControl.run decideAction limit before writes) := by
  have restored : abort visible.length
        (prepare (NativeWorkControl.run decideAction limit before writes).performed
          (begin visible opened)) = begin visible opened :=
    aborted_prefix_restores visible opened
      (NativeWorkControl.run decideAction limit before writes).performed
  have accounted : NativeWorkControl.ReceiptExact before
      (NativeWorkControl.run decideAction limit before writes) :=
    NativeWorkControl.run_receipt decideAction limit before writes
  exact ⟨restored, accounted⟩

end Zetesis.NativePublication

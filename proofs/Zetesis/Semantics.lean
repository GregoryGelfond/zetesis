import Zetesis.Transformers

/-!
# Normalized reduct semantics

A rule has a head, or none, and a finite body in three parts: atoms, atoms
under `not not` and atoms under `not`. The parts under negation are read in the
candidate that fixes the reduct; the positive part is read in the set under
test. Filters are propositions on already-ground values. The source parser and
source-to-rule translation are outside this module. Stability is independently
defined as minimal-model semantics for the positive reduct, including
constraints.
-/
namespace Zetesis
namespace Semantics

universe u
variable {α : Type u}

/-- A ground rule

    h ← b₁, …, bₖ, not not d₁, …, not not dₘ, not c₁, …, not cₙ

`head` is the atom `h`, or none. The body has three parts: `positive` lists the
atoms `bᵢ`, `doubleNegative` the atoms `dᵢ` under `not not`, and `negative` the
atoms `cᵢ` under `not`. A body is a set of literals: the definitions below read
each list only through membership, so order and repetition do not matter.

A rule with no head is a constraint. The literature reads it in two ways.
Ferraris, Lee and Lifschitz, *Stable Models and Circumscription* (2011), call a
constraint a rule with the empty head. Lifschitz, Tang and Turner, *Nested
Expressions in Logic Programs* (1999), give it the head falsum, `⊥ ← B`, and
write it `← B`. This record takes the first reading; `NormalFerraris.rule`
takes the second and gives a missing head the formula `⊥`. Both give the same
answer sets: `NormalFerraris.answer_set_iff`, and as a test by least closure
`NormalFerraris.ferraris_answer_set_iff_closure`.

`filter` is a ground condition that grounding leaves on the rule, such as a
comparison between two of its terms. A rule whose filter does not hold has no
effect: it derives no atom and forbids no interpretation. -/
structure Rule (α : Type u) where
  head : Option α
  positive : List α
  doubleNegative : List α
  negative : List α
  filter : Prop

/-- A program is a finite list of rules. The definitions below read the list
only through membership: a program is used as the set of its rules. -/
abbrev Program (α : Type u) := List (Rule α)

/-- The positive body of `r` holds in `X`: every atom of `r.positive` is in `X`. -/
def Body (r : Rule α) (X : Atoms α) : Prop :=
  ∀ a, a ∈ r.positive → X a

/-- Rule `r` remains in the reduct relative to `z`, when the reduct is formed
by deletion: every atom of `r.doubleNegative` is in `z`, and no atom of
`r.negative` is.

Gelfond and Lifschitz, *The Stable Model Semantics for Logic Programming*
(1988), form the reduct relative to a set in two steps: delete each rule that
has `not c` in its body with `c` in the set, then delete the negative literals
of the remaining rules. For a rule without `not not` this predicate says that
the rule is one of the remaining rules.

Lifschitz, Tang and Turner (1999), whose rules admit `not not`, delete no
rule: in their reduct `not c` becomes `⊥` when `c` is in the set and `⊤`
otherwise, and `not not d` becomes `⊤` when `d` is in the set and `⊥`
otherwise. This predicate says that in `r` each of them becomes `⊤`. When it
fails, the reduct of `r` has `⊥` in its body, as `p ← ⊥` is the reduct of
`p ← not not p` relative to the empty set. Every set is closed under such a
rule, so the reduct of the program has the same answer sets without it. The
rules then left are those for which this predicate holds; with `⊤` dropped,
what is left of each is its head and its positive body. The filter is a
separate condition. -/
def Remains (r : Rule α) (z : Atoms α) : Prop :=
  (∀ a, a ∈ r.doubleNegative → z a) ∧
  (∀ a, a ∈ r.negative → ¬ z a)

/-- One step of derivation by the reduct of `P` relative to `z`: from `X` it
gives the head of each rule whose filter holds, which remains in the reduct and
whose positive body holds in `X`. This is the transformation that van Emden and
Kowalski, *The Semantics of Predicate Logic as a Programming Language* (1976),
associate with a program, taken for the reduct's rules with a head. -/
def Consequence (P : Program α) (z : Atoms α) : Transformer α :=
  fun X a => ∃ r, r ∈ P ∧ r.head = some a ∧ r.filter ∧ Remains r z ∧ Body r X

/-- `X` violates no constraint of the reduct of `P` relative to `z`: no
constraint whose filter holds and which remains in the reduct has its positive
body in `X`. -/
def ConstraintsOK (P : Program α) (z X : Atoms α) : Prop :=
  ∀ r, r ∈ P → r.head = none → r.filter → Remains r z → ¬ Body r X

/-- The least set closed under the rules of the reduct of `P` relative to `z`.
Gelfond and Lifschitz (1988) write `S` for this operator; its fixed points that
violate no constraint are the answer sets (`stable_iff_gamma`). -/
def Gamma (P : Program α) (z : Atoms α) : Atoms α := Least (Consequence P z)

/-- `X` is a model of the reduct of `P` relative to `z`: it is closed under the
reduct's rules and violates none of its constraints. -/
def ReductModel (P : Program α) (z X : Atoms α) : Prop :=
  Closed (Consequence P z) X ∧ ConstraintsOK P z X

/-- `M` is an answer set of `P`: `M` is a model of the reduct of `P` relative
to `M`, and no model of that reduct is a proper subset of `M`. Minimality is
taken with respect to the model's own frozen reduct. -/
def Stable (P : Program α) (M : Atoms α) : Prop :=
  ReductModel P M M ∧
  ∀ X, ReductModel P M X → Sub X M → Sub M X

/-- Program `P` negates only within `S`: every atom under `not not` or under
`not` in a rule of `P` is in `S`. The reduct of `P` relative to a set then
depends only on the part of that set in `S` (`gamma_eq_on`,
`constraints_eq_on`), so a candidate needs to be given on `S` only. -/
def NegatesWithin (P : Program α) (S : Atoms α) : Prop :=
  ∀ r, r ∈ P →
    (∀ a, a ∈ r.doubleNegative → S a) ∧ (∀ a, a ∈ r.negative → S a)

/-- Seed `z` is accepted on the carrier `S`: the least set closed under the
reduct of `P` relative to `z` has in `S` exactly the atoms of `z`, and it
violates no constraint of that reduct. When `P` negates only within `S`, the
accepted seeds are the parts in `S` of the answer sets
(`stable_iff_exists_seed`). -/
def Accept (P : Program α) (S z : Atoms α) : Prop :=
  Inter (Gamma P z) S = z ∧ ConstraintsOK P z (Gamma P z)

theorem body_mono {r : Rule α} {X Y : Atoms α}
    (h : Sub X Y) (hb : Body r X) : Body r Y :=
  fun a ha => h a (hb a ha)

theorem consequence_mono (P : Program α) (z : Atoms α) :
    MonotoneT (Consequence P z) := by
  intro X Y h a ha
  obtain ⟨r, hr, hh, hf, hg, hb⟩ := ha
  exact ⟨r, hr, hh, hf, hg, body_mono h hb⟩

theorem constraints_down {P : Program α} {z X Y : Atoms α}
    (hXY : Sub X Y) (hY : ConstraintsOK P z Y) : ConstraintsOK P z X := by
  intro r hr hh hf hg hb
  exact hY r hr hh hf hg (body_mono hXY hb)

theorem gamma_closed (P : Program α) (z : Atoms α) :
    Closed (Consequence P z) (Gamma P z) :=
  least_closed (consequence_mono P z)

theorem gamma_le {P : Program α} {z X : Atoms α}
    (h : Closed (Consequence P z) X) : Sub (Gamma P z) X := least_le h

/-- Positive Horn least closure plus constraints equals reduct minimality. -/
theorem stable_iff_gamma (P : Program α) (M : Atoms α) :
    Stable P M ↔ Gamma P M = M ∧ ConstraintsOK P M M := by
  constructor
  · intro ⟨hmodel, hmin⟩
    have hle := gamma_le hmodel.1
    have hgc := constraints_down hle hmodel.2
    have hge := hmin (Gamma P M) ⟨gamma_closed P M, hgc⟩ hle
    exact ⟨sub_antisymm hle hge, hmodel.2⟩
  · intro ⟨heq, hc⟩
    refine ⟨⟨?_, hc⟩, ?_⟩
    · simpa only [heq] using (gamma_closed P M)
    · intro X hX _
      rw [← heq]
      exact gamma_le hX.1

/-- Whether a rule remains depends only on the atoms under its negations: two
sets that agree on a set holding those atoms keep the rule or delete it alike. -/
theorem remains_eq_on {r : Rule α} {S z w : Atoms α}
    (hcover : (∀ a, a ∈ r.doubleNegative → S a) ∧
      (∀ a, a ∈ r.negative → S a)) (h : EqOn S z w) :
    Remains r z ↔ Remains r w := by
  constructor
  · intro ⟨ht, hf⟩
    constructor
    · intro a ha
      exact (h a (hcover.1 a ha)).mp (ht a ha)
    · intro a ha hw
      exact hf a ha ((h a (hcover.2 a ha)).mpr hw)
  · intro ⟨ht, hf⟩
    constructor
    · intro a ha
      exact (h a (hcover.1 a ha)).mpr (ht a ha)
    · intro a ha hz
      exact hf a ha ((h a (hcover.2 a ha)).mp hz)

theorem consequence_eq_on {P : Program α} {S z w : Atoms α}
    (hS : NegatesWithin P S) (h : EqOn S z w) :
    TEquivalent (Consequence P z) (Consequence P w) := by
  intro X a
  constructor
  · rintro ⟨r, hr, hh, hf, hg, hb⟩
    exact ⟨r, hr, hh, hf, (remains_eq_on (hS r hr) h).mp hg, hb⟩
  · rintro ⟨r, hr, hh, hf, hg, hb⟩
    exact ⟨r, hr, hh, hf, (remains_eq_on (hS r hr) h).mpr hg, hb⟩

theorem gamma_eq_on {P : Program α} {S z w : Atoms α}
    (hS : NegatesWithin P S) (h : EqOn S z w) : Gamma P z = Gamma P w :=
  least_congr (consequence_eq_on hS h)

theorem constraints_eq_on {P : Program α} {S z w X : Atoms α}
    (hS : NegatesWithin P S) (h : EqOn S z w) :
    ConstraintsOK P z X ↔ ConstraintsOK P w X := by
  constructor
  · intro hc r hr hh hf hg
    exact hc r hr hh hf ((remains_eq_on (hS r hr) h).mpr hg)
  · intro hc r hr hh hf hg
    exact hc r hr hh hf ((remains_eq_on (hS r hr) h).mp hg)

theorem accepted_seed_in_carrier {P : Program α} {S z : Atoms α}
    (h : Accept P S z) : Sub z S := by
  intro a ha
  rw [← h.1] at ha
  exact ha.2

/-- Acceptance reconstructs a stable model; it never seeds positive closure. -/
theorem accept_sound {P : Program α} {S z : Atoms α}
    (hS : NegatesWithin P S) (h : Accept P S z) : Stable P (Gamma P z) := by
  have hagree : EqOn S z (Gamma P z) := by
    intro a ha
    have hp : (Gamma P z a ∧ S a) = z a := congrArg (fun X => X a) h.1
    exact ⟨fun hz => (Eq.mpr hp hz).1, fun hx => Eq.mp hp ⟨hx, ha⟩⟩
  have heq := gamma_eq_on hS hagree
  apply (stable_iff_gamma P (Gamma P z)).mpr
  constructor
  · exact heq.symm
  · exact (constraints_eq_on hS hagree).mp h.2

/-- Every stable model supplies the sparse true seed obtained by projection. -/
theorem stable_complete {P : Program α} {S M : Atoms α}
    (hS : NegatesWithin P S) (hM : Stable P M) :
    Accept P S (Inter M S) ∧ Gamma P (Inter M S) = M := by
  have hagree : EqOn S (Inter M S) M :=
    fun _ ha => ⟨fun hm => hm.1, fun hm => ⟨hm, ha⟩⟩
  obtain ⟨hm, hc⟩ := (stable_iff_gamma P M).mp hM
  have heq : Gamma P (Inter M S) = M := (gamma_eq_on hS hagree).trans hm
  refine ⟨⟨?_, ?_⟩, heq⟩
  · rw [heq]
  · rw [heq]
    exact (constraints_eq_on hS hagree).mpr hc

theorem accepted_seed_unique {P : Program α} {S z w : Atoms α}
    (hz : Accept P S z) (hw : Accept P S w)
    (hmodel : Gamma P z = Gamma P w) : z = w := by
  calc
    z = Inter (Gamma P z) S := hz.1.symm
    _ = Inter (Gamma P w) S := congrArg (fun X => Inter X S) hmodel
    _ = w := hw.1

/-- The complete factorization theorem, including stable-model existence. -/
theorem stable_iff_exists_seed {P : Program α} {S M : Atoms α}
    (hS : NegatesWithin P S) :
    Stable P M ↔ ∃ z, Accept P S z ∧ Gamma P z = M := by
  constructor
  · intro hM
    exact ⟨Inter M S, stable_complete hS hM⟩
  · rintro ⟨z, hz, heq⟩
    rw [← heq]
    exact accept_sound hS hz

end Semantics
end Zetesis

/-!
# Paged spans of a Used reason log

A Used reason log gives every signed fact of one theory either a complete
assumption cone or no reason at all. Its dense reading is a function from facts
to optional cones. The log stores that function in pages: one append-only arena
of words holds both the cones and pages of `P` spans, and a directory names the
page of each run of `P` consecutive facts once one of them publishes. A span is
two words, the cone's length plus one (zero while no reason is published) and
the cone's start.

The laws state when the directory and arena represent the dense reading
(`Represents`) under a layout invariant (`Layout`): every named page lies in the
arena, distinct pages occupy distinct words, and every published cone lies in
the arena clear of every page. Appending words, including a zeroed page that
the directory does not yet name, preserves the reading (`append_preserves`).
Taking a zeroed page and naming it preserves every lookup, each fact of the
page being missing before and after (`take_page_preserves`). A completed
publication changes the reading at exactly its fact (`publish_represents`). An
interrupted publication, whose arena is truncated back to its starting length
with the directory unchanged, leaves the reading unchanged
(`interrupted_preserves`). An axiom's empty cone is a published reason,
distinct from a missing one (`empty_cone_published`, `zero_span_missing`).

These are statements about the representation, not about entailment: whether a
published cone justifies its fact is the business of `RefuterReasons`. The Rust
`PackedReasons` must establish the premises from its own representation: its
`u32` words and their conversions, the page size of 64 spans, the directory's
`offset + 1` encoding, the capacity check before any write, and the order of
its writes, which put the span and then the directory entry after the last
admitted visit. Work and byte accounting are outside this module.
-/

namespace Zetesis.UsedSpanPages

/-- An append-only arena of words. Reads at or past `length` carry no meaning;
the layout invariant keeps every meaningful read below it. -/
structure Arena where
  length : Nat
  word : Nat → Nat

/-- Append words at the end of the arena. -/
def Arena.append (a : Arena) (words : List Nat) : Arena where
  length := a.length + words.length
  word := fun j => if j < a.length then a.word j else words.getD (j - a.length) 0

/-- Overwrite one word. -/
def Arena.write (a : Arena) (i value : Nat) : Arena where
  length := a.length
  word := fun j => if j = i then value else a.word j

/-- Keep the first `mark` words, as a refused publication truncates. -/
def Arena.truncate (a : Arena) (mark : Nat) : Arena where
  length := mark
  word := a.word

/-- Write a span, the cone's length plus one and then its start, at `i`. -/
def Arena.writeSpan (a : Arena) (i : Nat) (span : Nat × Nat) : Arena :=
  (a.write i (span.2 + 1)).write (i + 1) span.1

section Pages

variable (P : Nat)

/-- The arena word of `fact`'s span in the page starting at `offset`. -/
def slot (offset fact : Nat) : Nat := offset + 2 * (fact % P)

/-- A zero span word is a missing reason; otherwise the span names the
cone's start and its length. -/
def decode (a : Arena) (i : Nat) : Option (Nat × Nat) :=
  match a.word i with
  | 0 => none
  | length + 1 => some (a.word (i + 1), length)

/-- `fact`'s span, when its page is named and the span is set. -/
def lookup (directory : Nat → Option Nat) (a : Arena) (fact : Nat) :
    Option (Nat × Nat) :=
  match directory (fact / P) with
  | none => none
  | some offset => decode a (slot P offset fact)

/-- The words of a cone, read from the arena. -/
def contents (a : Arena) (span : Nat × Nat) : List Nat :=
  (List.range span.2).map fun i => a.word (span.1 + i)

/-- The reason the paged log gives `fact`: its cone, or none when missing. -/
def reason (directory : Nat → Option Nat) (a : Arena) (fact : Nat) :
    Option (List Nat) :=
  (lookup P directory a fact).map (contents a)

/-- The paged log represents the dense reading on the first `facts` facts. -/
def Represents (facts : Nat) (directory : Nat → Option Nat) (a : Arena)
    (dense : Nat → Option (List Nat)) : Prop :=
  ∀ fact, fact < facts → reason P directory a fact = dense fact

/-- Word `i` belongs to the page that starts at `offset`. -/
def InPage (offset i : Nat) : Prop := offset ≤ i ∧ i < offset + 2 * P

/-- The layout every reachable state keeps: named pages lie in the arena and do
not overlap, and every published cone lies in the arena clear of every named
page, so that writing a span never changes a cone. -/
structure Layout (facts : Nat) (directory : Nat → Option Nat) (a : Arena) :
    Prop where
  pageInside : ∀ p offset, directory p = some offset → offset + 2 * P ≤ a.length
  pagesDisjoint : ∀ p q op oq, p ≠ q → directory p = some op →
    directory q = some oq → op + 2 * P ≤ oq ∨ oq + 2 * P ≤ op
  coneInside : ∀ fact span, fact < facts → lookup P directory a fact = some span →
    span.1 + span.2 ≤ a.length
  coneClear : ∀ fact span p offset i, fact < facts →
    lookup P directory a fact = some span → directory p = some offset →
    span.1 ≤ i → i < span.1 + span.2 → ¬ InPage P offset i

/-- Name page `p` at `offset`. -/
def name (directory : Nat → Option Nat) (p offset : Nat) : Nat → Option Nat :=
  fun q => if q = p then some offset else directory q

/-- Take a page: append its zeroed spans. The directory does not name it. -/
def zeroPage (a : Arena) : Arena := a.append (List.replicate (2 * P) 0)

/-- Append `cone`, then write `fact`'s span in the page at `offset`. -/
def onPage (offset : Nat) (a : Arena) (fact : Nat) (cone : List Nat) : Arena :=
  (a.append cone).writeSpan (slot P offset fact) (a.length, cone.length)

/-- A completed publication of `cone` as `fact`'s reason. On a named page it
appends the cone and writes the span; otherwise it first takes a zeroed page at
the arena's end and names it. Rust names the page after writing the span; the
completed state is the same. -/
def publish (directory : Nat → Option Nat) (a : Arena) (fact : Nat)
    (cone : List Nat) : (Nat → Option Nat) × Arena :=
  match directory (fact / P) with
  | some offset => (directory, onPage P offset a fact cone)
  | none => (name directory (fact / P) a.length,
      onPage P a.length (zeroPage P a) fact cone)

/-- Make `fact`'s reason missing again: zero the first word of its span in
the named page at `offset`. -/
def forget (offset : Nat) (a : Arena) (fact : Nat) : Arena :=
  a.write (slot P offset fact) 0

end Pages

/-- The dense reading with `fact` given `value`. -/
def update (dense : Nat → Option (List Nat)) (fact : Nat)
    (value : Option (List Nat)) : Nat → Option (List Nat) :=
  fun other => if other = fact then value else dense other

/-- Appending leaves every word below the old length unchanged. -/
theorem append_old (a : Arena) (words : List Nat) {j : Nat} (old : j < a.length) :
    (a.append words).word j = a.word j := by
  simp [Arena.append, old]

/-- The `i`th appended word is read at the old length plus `i`. -/
theorem append_new (a : Arena) (words : List Nat) (i : Nat) :
    (a.append words).word (a.length + i) = words.getD i 0 := by
  have past : ¬ a.length + i < a.length := by omega
  simp [Arena.append, past]

/-- Writing a span changes only its two words. -/
theorem writeSpan_other (a : Arena) (i : Nat) (span : Nat × Nat) {j : Nat}
    (first : j ≠ i) (second : j ≠ i + 1) :
    (a.writeSpan i span).word j = a.word j := by
  simp [Arena.writeSpan, Arena.write, first, second]

/-- A span's first word holds the cone's length plus one. -/
theorem writeSpan_first (a : Arena) (i : Nat) (span : Nat × Nat) :
    (a.writeSpan i span).word i = span.2 + 1 := by
  simp [Arena.writeSpan, Arena.write]

/-- A span's second word holds the cone's start. -/
theorem writeSpan_second (a : Arena) (i : Nat) (span : Nat × Nat) :
    (a.writeSpan i span).word (i + 1) = span.1 := by
  simp [Arena.writeSpan, Arena.write]

/-- Reading back every appended word recovers the list. -/
theorem contents_appended (words : List Nat) (read : Nat → Nat)
    (appended : ∀ i, i < words.length → read i = words.getD i 0) :
    (List.range words.length).map read = words := by
  apply List.ext_getElem
  · simp
  · intro i inRange bound
    simp only [List.getElem_map, List.getElem_range]
    rw [appended i bound]
    simp [bound]

/-- Two readings of a cone agree when its words agree. -/
theorem contents_congr (a b : Arena) (span : Nat × Nat)
    (same : ∀ i, i < span.2 → b.word (span.1 + i) = a.word (span.1 + i)) :
    contents b span = contents a span := by
  unfold contents
  apply List.map_congr_left
  intro i listed
  exact same i (List.mem_range.mp listed)

section Laws

variable {P : Nat}

/-- A fact whose page is unnamed has no reason. -/
theorem untaken_page_missing (directory : Nat → Option Nat) (a : Arena)
    {fact : Nat} (untaken : directory (fact / P) = none) :
    reason P directory a fact = none := by
  simp [reason, lookup, untaken]

/-- An axiom's span names a complete empty cone: a published reason. -/
theorem empty_cone_published (directory : Nat → Option Nat) (a : Arena)
    {fact offset : Nat} (named : directory (fact / P) = some offset)
    (axiomSpan : a.word (slot P offset fact) = 1) :
    reason P directory a fact = some [] := by
  simp [reason, lookup, named, decode, axiomSpan, contents]

/-- A zero span word is a missing reason, never an empty cone. -/
theorem zero_span_missing (directory : Nat → Option Nat) (a : Arena)
    {fact offset : Nat} (named : directory (fact / P) = some offset)
    (zero : a.word (slot P offset fact) = 0) :
    reason P directory a fact = none := by
  simp [reason, lookup, named, decode, zero]

/-- A fact's span words lie in its named page, below the arena's length. -/
theorem slot_inside {facts : Nat} {directory : Nat → Option Nat} {a : Arena}
    (positive : 0 < P) (layout : Layout P facts directory a) {fact offset : Nat}
    (named : directory (fact / P) = some offset) :
    InPage P offset (slot P offset fact) ∧ InPage P offset (slot P offset fact + 1) ∧
      slot P offset fact + 1 < a.length := by
  have remainder : fact % P < P := Nat.mod_lt fact positive
  have inside := layout.pageInside (fact / P) offset named
  unfold InPage slot
  omega

/-- Two distinct facts never share a span word: on one page their slots
differ by at least two words, and distinct pages are disjoint. -/
theorem slots_apart {facts : Nat} {directory : Nat → Option Nat} {a : Arena}
    (positive : 0 < P) (layout : Layout P facts directory a)
    {fact other offset otherOffset : Nat} (distinct : other ≠ fact)
    (named : directory (fact / P) = some offset)
    (otherNamed : directory (other / P) = some otherOffset) :
    slot P otherOffset other ≠ slot P offset fact ∧
      slot P otherOffset other ≠ slot P offset fact + 1 ∧
      slot P otherOffset other + 1 ≠ slot P offset fact ∧
      slot P otherOffset other + 1 ≠ slot P offset fact + 1 := by
  have remainder : fact % P < P := Nat.mod_lt fact positive
  have otherRemainder : other % P < P := Nat.mod_lt other positive
  unfold slot
  by_cases samePage : other / P = fact / P
  · have sameOffset : otherOffset = offset := by
      rw [samePage, named] at otherNamed
      exact (Option.some.inj otherNamed).symm
    have distinctRemainder : other % P ≠ fact % P := by
      intro same
      apply distinct
      rw [← Nat.div_add_mod other P, ← Nat.div_add_mod fact P, samePage, same]
    omega
  · have apart := layout.pagesDisjoint (other / P) (fact / P) otherOffset offset
      samePage otherNamed named
    omega

/-- Arenas that agree below `a`'s length give the same lookups and reasons
when `a` keeps the layout: reads of spans and cones stay below it. -/
theorem agree_reason {facts : Nat} {directory : Nat → Option Nat} {a b : Arena}
    (positive : 0 < P) (layout : Layout P facts directory a)
    (agree : ∀ j, j < a.length → b.word j = a.word j) {fact : Nat}
    (present : fact < facts) :
    lookup P directory b fact = lookup P directory a fact ∧
      reason P directory b fact = reason P directory a fact := by
  have sameLookup : lookup P directory b fact = lookup P directory a fact := by
    cases named : directory (fact / P) with
    | none => simp [lookup, named]
    | some offset =>
        obtain ⟨_, _, below⟩ := slot_inside positive layout named
        have first := agree (slot P offset fact) (by omega)
        have second := agree (slot P offset fact + 1) below
        simp [lookup, named, decode, first, second]
  refine ⟨sameLookup, ?_⟩
  cases found : lookup P directory a fact with
  | none => simp [reason, sameLookup, found]
  | some span =>
      have inside := layout.coneInside fact span present found
      have words : contents b span = contents a span :=
        contents_congr a b span (fun i bound => agree (span.1 + i) (by omega))
      simp [reason, sameLookup, found, words]

/-- Agreement below `a`'s length, in an arena at least as long, carries the
layout over. -/
theorem agree_layout {facts : Nat} {directory : Nat → Option Nat} {a b : Arena}
    (positive : 0 < P) (layout : Layout P facts directory a)
    (longer : a.length ≤ b.length)
    (agree : ∀ j, j < a.length → b.word j = a.word j) :
    Layout P facts directory b := by
  have sameLookup : ∀ fact, fact < facts →
      lookup P directory b fact = lookup P directory a fact :=
    fun fact present => (agree_reason positive layout agree present).1
  refine
    { pageInside := ?pageInside, pagesDisjoint := layout.pagesDisjoint,
      coneInside := ?coneInside, coneClear := ?coneClear }
  case pageInside =>
    intro p offset named
    have inside := layout.pageInside p offset named
    omega
  case coneInside =>
    intro fact span present found
    rw [sameLookup fact present] at found
    have inside := layout.coneInside fact span present found
    omega
  case coneClear =>
    intro fact span p offset i present found
    rw [sameLookup fact present] at found
    exact layout.coneClear fact span p offset i present found

/-- Appending words preserves every reason and the layout. This covers a
zeroed page that the directory does not yet name, and the literals of a cone
not yet published. -/
theorem append_preserves {facts : Nat} {directory : Nat → Option Nat} {a : Arena}
    {dense : Nat → Option (List Nat)} (positive : 0 < P)
    (layout : Layout P facts directory a)
    (represents : Represents P facts directory a dense) (words : List Nat) :
    Represents P facts directory (a.append words) dense ∧
      Layout P facts directory (a.append words) := by
  have agree : ∀ j, j < a.length → (a.append words).word j = a.word j :=
    fun j old => append_old a words old
  refine ⟨?_, agree_layout positive layout (by simp [Arena.append]) agree⟩
  intro fact present
  rw [(agree_reason positive layout agree present).2]
  exact represents fact present

/-- A publication refused before its final writes has appended only words
past the starting length and has not changed the directory. Truncating the
arena back to that length leaves the reading and the layout unchanged. -/
theorem interrupted_preserves {facts : Nat} {directory : Nat → Option Nat}
    {a : Arena} {dense : Nat → Option (List Nat)} (positive : 0 < P)
    (layout : Layout P facts directory a)
    (represents : Represents P facts directory a dense) (words : List Nat) :
    Represents P facts directory ((a.append words).truncate a.length) dense ∧
      Layout P facts directory ((a.append words).truncate a.length) := by
  have agree : ∀ j, j < a.length →
      ((a.append words).truncate a.length).word j = a.word j :=
    fun j old => append_old a words old
  refine ⟨?_, agree_layout positive layout (by simp [Arena.truncate]) agree⟩
  intro fact present
  rw [(agree_reason positive layout agree present).2]
  exact represents fact present

/-- Taking a zeroed page at the arena's end and naming it preserves every
lookup: before, the page was unnamed; after, its spans are zero. -/
theorem take_page_lookup {facts : Nat} {directory : Nat → Option Nat} {a : Arena}
    (positive : 0 < P) (layout : Layout P facts directory a) {p : Nat}
    (untaken : directory p = none) {fact : Nat} :
    lookup P (name directory p a.length) (zeroPage P a) fact =
      lookup P directory a fact := by
  have remainder : fact % P < P := Nat.mod_lt fact positive
  by_cases onTaken : fact / P = p
  · have zero : (zeroPage P a).word (slot P a.length fact) = 0 := by
      unfold zeroPage slot
      rw [append_new]
      simp [List.getElem?_replicate]
      split <;> simp
    simp [lookup, name, onTaken, untaken, decode, zero]
  · have unchanged : name directory p a.length (fact / P) = directory (fact / P) := by
      simp [name, onTaken]
    cases named : directory (fact / P) with
    | none => simp [lookup, unchanged, named]
    | some offset =>
        have inside := layout.pageInside (fact / P) offset named
        have first : (zeroPage P a).word (slot P offset fact) =
            a.word (slot P offset fact) := by
          unfold zeroPage
          exact append_old a _ (by unfold slot; omega)
        have second : (zeroPage P a).word (slot P offset fact + 1) =
            a.word (slot P offset fact + 1) := by
          unfold zeroPage
          exact append_old a _ (by unfold slot; omega)
        simp [lookup, unchanged, named, decode, first, second]

/-- Taking and naming a zeroed page preserves the reading and the layout.
Every fact of the new page stays missing until a publication sets its span. -/
theorem take_page_preserves {facts : Nat} {directory : Nat → Option Nat}
    {a : Arena} {dense : Nat → Option (List Nat)} (positive : 0 < P)
    (layout : Layout P facts directory a)
    (represents : Represents P facts directory a dense) {p : Nat}
    (untaken : directory p = none) :
    Represents P facts (name directory p a.length) (zeroPage P a) dense ∧
      Layout P facts (name directory p a.length) (zeroPage P a) := by
  have long : (zeroPage P a).length = a.length + 2 * P := by
    simp [zeroPage, Arena.append]
  have agree : ∀ j, j < a.length → (zeroPage P a).word j = a.word j :=
    fun j old => append_old a _ old
  have sameLookup : ∀ fact,
      lookup P (name directory p a.length) (zeroPage P a) fact =
        lookup P directory a fact :=
    fun fact => take_page_lookup positive layout untaken
  have sameReason : ∀ fact, fact < facts →
      reason P (name directory p a.length) (zeroPage P a) fact =
        reason P directory a fact := by
    intro fact present
    unfold reason
    rw [sameLookup fact]
    cases found : lookup P directory a fact with
    | none => rfl
    | some span =>
        have inside := layout.coneInside fact span present found
        simp only [Option.map_some]
        rw [contents_congr a (zeroPage P a) span
          (fun i bound => agree (span.1 + i) (by omega))]
  refine ⟨fun fact present => (sameReason fact present).trans (represents fact present),
    { pageInside := ?pageInside, pagesDisjoint := ?pagesDisjoint,
      coneInside := ?coneInside, coneClear := ?coneClear }⟩
  case pageInside =>
    intro q offset named
    by_cases taken : q = p
    · simp [name, taken] at named
      omega
    · simp [name, taken] at named
      have inside := layout.pageInside q offset named
      omega
  case pagesDisjoint =>
    intro q r oq orr distinct namedQ namedR
    by_cases takenQ : q = p
    · have notR : r ≠ p := fun same => distinct (takenQ.trans same.symm)
      simp [name, takenQ] at namedQ
      simp [name, notR] at namedR
      have inside := layout.pageInside r orr namedR
      omega
    · by_cases takenR : r = p
      · simp [name, takenR] at namedR
        simp [name, takenQ] at namedQ
        have inside := layout.pageInside q oq namedQ
        omega
      · simp [name, takenQ] at namedQ
        simp [name, takenR] at namedR
        exact layout.pagesDisjoint q r oq orr distinct namedQ namedR
  case coneInside =>
    intro fact span present found
    rw [sameLookup fact] at found
    have inside := layout.coneInside fact span present found
    omega
  case coneClear =>
    intro fact span q offset i present found namedQ start finish
    rw [sameLookup fact] at found
    by_cases taken : q = p
    · simp [name, taken] at namedQ
      have inside := layout.coneInside fact span present found
      unfold InPage
      omega
    · simp [name, taken] at namedQ
      exact layout.coneClear fact span q offset i present found namedQ start finish

/-- Publishing `cone` for `fact` on its named page changes the reading at
exactly that fact and keeps the layout. The span words lie in the page, below
the arena's old length; the cone is appended past it, clear of every page;
every other fact's span words and cone are untouched. -/
theorem onPage_represents {facts : Nat} {directory : Nat → Option Nat}
    {a : Arena} {dense : Nat → Option (List Nat)} (positive : 0 < P)
    (layout : Layout P facts directory a)
    (represents : Represents P facts directory a dense) {fact offset : Nat}
    (named : directory (fact / P) = some offset) (cone : List Nat) :
    Represents P facts directory (onPage P offset a fact cone)
        (update dense fact (some cone)) ∧
      Layout P facts directory (onPage P offset a fact cone) := by
  obtain ⟨firstIn, secondIn, below⟩ := slot_inside positive layout named
  have long : (onPage P offset a fact cone).length = a.length + cone.length := by
    simp [onPage, Arena.writeSpan, Arena.write, Arena.append]
  -- Words below the old length, away from the span, keep their values.
  have kept : ∀ j, j < a.length → j ≠ slot P offset fact →
      j ≠ slot P offset fact + 1 → (onPage P offset a fact cone).word j = a.word j := by
    intro j old first second
    unfold onPage
    rw [writeSpan_other _ _ _ first second, append_old a cone old]
  -- The appended cone is read back at the arena's old length.
  have appended : ∀ i, i < cone.length →
      (onPage P offset a fact cone).word (a.length + i) = cone.getD i 0 := by
    intro i _
    unfold onPage
    rw [writeSpan_other _ _ _ (by omega) (by omega), append_new]
  have targetLookup : lookup P directory (onPage P offset a fact cone) fact =
      some (a.length, cone.length) := by
    have first : (onPage P offset a fact cone).word (slot P offset fact) =
        cone.length + 1 := by
      unfold onPage
      exact writeSpan_first _ _ _
    have second : (onPage P offset a fact cone).word (slot P offset fact + 1) =
        a.length := by
      unfold onPage
      exact writeSpan_second _ _ _
    simp [lookup, named, decode, first, second]
  have targetReason : reason P directory (onPage P offset a fact cone) fact =
      some cone := by
    simp only [reason, targetLookup, Option.map_some, contents]
    rw [contents_appended cone _ appended]
  -- Another fact's span words are untouched, so its lookup is unchanged.
  have otherLookup : ∀ other, other ≠ fact →
      lookup P directory (onPage P offset a fact cone) other =
        lookup P directory a other := by
    intro other distinct
    cases otherNamed : directory (other / P) with
    | none => simp [lookup, otherNamed]
    | some otherOffset =>
        obtain ⟨_, _, otherBelow⟩ := slot_inside positive layout otherNamed
        obtain ⟨apart1, apart2, apart3, apart4⟩ :=
          slots_apart positive layout distinct named otherNamed
        have first := kept (slot P otherOffset other) (by omega) apart1 apart2
        have second := kept (slot P otherOffset other + 1) otherBelow apart3 apart4
        simp [lookup, otherNamed, decode, first, second]
  -- Its cone lies below the old length and clear of the written page.
  have otherReason : ∀ other, other < facts → other ≠ fact →
      reason P directory (onPage P offset a fact cone) other =
        reason P directory a other := by
    intro other present distinct
    unfold reason
    rw [otherLookup other distinct]
    cases found : lookup P directory a other with
    | none => rfl
    | some span =>
        have inside := layout.coneInside other span present found
        have clear := layout.coneClear other span (fact / P) offset
        simp only [Option.map_some]
        congr 1
        apply contents_congr
        intro i bound
        have outside := clear (span.1 + i) present found named (by omega) (by omega)
        unfold InPage at firstIn secondIn outside
        exact kept (span.1 + i) (by omega) (by omega) (by omega)
  refine ⟨?represents,
    { pageInside := ?pageInside, pagesDisjoint := layout.pagesDisjoint,
      coneInside := ?coneInside, coneClear := ?coneClear }⟩
  case represents =>
    intro other present
    by_cases same : other = fact
    · subst same
      simp [update, targetReason]
    · simp only [update, same, if_false]
      rw [otherReason other present same]
      exact represents other present
  case pageInside =>
    intro p pageOffset pageNamed
    have inside := layout.pageInside p pageOffset pageNamed
    omega
  case coneInside =>
    intro other span present found
    by_cases same : other = fact
    · subst same
      rw [targetLookup] at found
      cases found
      simp [long]
    · rw [otherLookup other same] at found
      have inside := layout.coneInside other span present found
      omega
  case coneClear =>
    intro other span p pageOffset i present found pageNamed start finish
    by_cases same : other = fact
    · subst same
      rw [targetLookup] at found
      cases found
      have inside := layout.pageInside p pageOffset pageNamed
      unfold InPage
      omega
    · rw [otherLookup other same] at found
      exact layout.coneClear other span p pageOffset i present found pageNamed start finish

/-- A completed publication of `cone` as `fact`'s reason represents the dense
reading updated at exactly that fact, whether its page was already named or is
taken by this publication, and keeps the layout. -/
theorem publish_represents {facts : Nat} {directory : Nat → Option Nat}
    {a : Arena} {dense : Nat → Option (List Nat)} (positive : 0 < P)
    (layout : Layout P facts directory a)
    (represents : Represents P facts directory a dense) (fact : Nat)
    (cone : List Nat) :
    Represents P facts (publish P directory a fact cone).1
        (publish P directory a fact cone).2 (update dense fact (some cone)) ∧
      Layout P facts (publish P directory a fact cone).1
        (publish P directory a fact cone).2 := by
  unfold publish
  cases named : directory (fact / P) with
  | some offset =>
      exact onPage_represents positive layout represents named cone
  | none =>
      obtain ⟨takenRepresents, takenLayout⟩ :=
        take_page_preserves positive layout represents named
      have nowNamed : name directory (fact / P) a.length (fact / P) = some a.length := by
        simp [name]
      exact onPage_represents positive takenLayout takenRepresents nowNamed cone

/-- **Forgetting a reason.** Zeroing a fact's span on its named page makes that
fact's reason missing, changes no other fact's reason and keeps the layout. A
requirement slot whose tighter bound cannot be explained is forgotten this way,
so the cone of its older, weaker bound never stands for the new one.

Proof outline: the written word is the fact's own first span word, which no
other fact's span shares (`slots_apart`) and no cone touches (`Layout.coneClear`),
so every other lookup and cone reads as before; the target decodes as missing. -/
theorem forget_represents {facts : Nat} {directory : Nat → Option Nat}
    {a : Arena} {dense : Nat → Option (List Nat)} (positive : 0 < P)
    (layout : Layout P facts directory a)
    (represents : Represents P facts directory a dense) {fact offset : Nat}
    (named : directory (fact / P) = some offset) :
    Represents P facts directory (forget P offset a fact) (update dense fact none) ∧
      Layout P facts directory (forget P offset a fact) := by
  obtain ⟨firstIn, _, _⟩ := slot_inside positive layout named
  -- Only the target's first span word changes.
  have kept : ∀ j, j ≠ slot P offset fact → (forget P offset a fact).word j = a.word j := by
    intro j other
    simp [forget, Arena.write, other]
  have targetLookup : lookup P directory (forget P offset a fact) fact = none := by
    simp [lookup, named, decode, forget, Arena.write]
  have otherLookup : ∀ other, other ≠ fact →
      lookup P directory (forget P offset a fact) other = lookup P directory a other := by
    intro other distinct
    cases otherNamed : directory (other / P) with
    | none => simp [lookup, otherNamed]
    | some otherOffset =>
        obtain ⟨apart1, _, apart3, _⟩ :=
          slots_apart positive layout distinct named otherNamed
        have first := kept (slot P otherOffset other) apart1
        have second := kept (slot P otherOffset other + 1) apart3
        simp [lookup, otherNamed, decode, first, second]
  have otherReason : ∀ other, other < facts → other ≠ fact →
      reason P directory (forget P offset a fact) other = reason P directory a other := by
    intro other present distinct
    unfold reason
    rw [otherLookup other distinct]
    cases found : lookup P directory a other with
    | none => rfl
    | some span =>
        have clear := layout.coneClear other span (fact / P) offset
        simp only [Option.map_some]
        congr 1
        apply contents_congr
        intro i bound
        have outside := clear (span.1 + i) present found named (by omega) (by omega)
        unfold InPage at firstIn outside
        exact kept (span.1 + i) (by omega)
  refine ⟨?represents,
    { pageInside := layout.pageInside, pagesDisjoint := layout.pagesDisjoint,
      coneInside := ?coneInside, coneClear := ?coneClear }⟩
  case represents =>
    intro other present
    by_cases same : other = fact
    · subst same
      simp [update, reason, targetLookup]
    · simp only [update, same, if_false]
      rw [otherReason other present same]
      exact represents other present
  case coneInside =>
    intro other span present found
    by_cases same : other = fact
    · subst same
      rw [targetLookup] at found
      cases found
    · rw [otherLookup other same] at found
      exact layout.coneInside other span present found
  case coneClear =>
    intro other span p pageOffset i present found pageNamed start finish
    by_cases same : other = fact
    · subst same
      rw [targetLookup] at found
      cases found
    · rw [otherLookup other same] at found
      exact layout.coneClear other span p pageOffset i present found pageNamed start finish

end Laws

end Zetesis.UsedSpanPages

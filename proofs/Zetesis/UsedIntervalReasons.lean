import Zetesis.UsedBooleanReasons
import Std.Tactic

/-!
# Signed interval requirement reasons

Rust stores admitted sums and guards as i128. These laws use mathematical Int;
checked arithmetic, nonnegative grouped weights and exact row meanings remain
Rust correspondence. A transported lower/exclusive-upper requirement carries
its prior cone, independently of processed condition sums. No counter is an axiom.
-/
namespace Zetesis.UsedIntervalReasons
open Ferraris LearnedRegions RefuterReasons UsedBooleanReasons
universe u
variable {α : Type u}

/-- The exact guard node tests this row sum against this bound. -/
def GuardMeaning (N guard : Atoms α → Prop) (sum : Atoms α → Int) (bound : Int) : Prop :=
  ∀ z, N z → (guard z ↔ bound ≤ sum z)

/-- Every compatible total for the first row is no greater than the second.
Exact prefix authentication and nonnegative coefficients establish this. -/
def RowIncluded (N : Atoms α → Prop) (small large : Atoms α → Int) : Prop :=
  ∀ z, N z → small z ≤ large z

/-- A true guard supplies its exact lower requirement, with the guard's cone. -/
theorem guard_lower {N guard : Atoms α → Prop} {sum : Atoms α → Int} {bound : Int}
    {cone : List (Literal α)} (meaning : GuardMeaning N guard sum bound)
    (held : FactEntailed N cone guard) :
    FactEntailed N cone (fun z => bound ≤ sum z) :=
  transfer_reason held (fun z theory => (meaning z theory).mp)

/-- A false guard supplies an exclusive upper requirement. -/
theorem guard_upper {N guard : Atoms α → Prop} {sum : Atoms α → Int} {bound : Int}
    {cone : List (Literal α)} (meaning : GuardMeaning N guard sum bound)
    (absent : FactEntailed N cone (fun z => ¬ guard z)) :
    FactEntailed N cone (fun z => sum z < bound) := by
  refine transfer_reason absent ?_
  intro z theory no
  have forbidden : ¬ bound ≤ sum z := fun enough => no ((meaning z theory).mpr enough)
  omega

/-- A lower reading or transported lower requirement proves a weaker guard. -/
theorem lower_guard {N guard : Atoms α → Prop} {sum : Atoms α → Int} {lower bound : Int}
    {cone : List (Literal α)} (meaning : GuardMeaning N guard sum bound)
    (sound : FactEntailed N cone (fun z => lower ≤ sum z)) (enough : bound ≤ lower) :
    FactEntailed N cone guard := by
  refine transfer_reason sound ?_
  intro z theory bounded
  exact (meaning z theory).mpr (Int.le_trans enough bounded)

/-- An exclusive upper requirement forbids a guard at least as high. -/
theorem upper_guard {N guard : Atoms α → Prop} {sum : Atoms α → Int} {upper bound : Int}
    {cone : List (Literal α)} (meaning : GuardMeaning N guard sum bound)
    (sound : FactEntailed N cone (fun z => sum z < upper)) (enough : upper ≤ bound) :
    FactEntailed N cone (fun z => ¬ guard z) := by
  refine transfer_reason sound ?_
  intro z theory bounded held
  have reached : bound ≤ sum z := (meaning z theory).mp held
  omega

/-- A weak upper reading strictly below a guard also forbids that guard. -/
theorem possible_guard {N guard : Atoms α → Prop} {sum : Atoms α → Int} {possible bound : Int}
    {cone : List (Literal α)} (meaning : GuardMeaning N guard sum bound)
    (sound : FactEntailed N cone (fun z => sum z ≤ possible)) (misses : possible < bound) :
    FactEntailed N cone (fun z => ¬ guard z) := by
  refine transfer_reason sound ?_
  intro z theory bounded held
  have reached : bound ≤ sum z := (meaning z theory).mp held
  omega

/-- A lower requirement that exceeds the possible sum is contradictory. -/
theorem lower_possible_conflict {N : Atoms α → Prop} {sum : Atoms α → Int}
    {lower possible : Int} {required excluded : List (Literal α)}
    (low : FactEntailed N required (fun z => lower ≤ sum z))
    (high : FactEntailed N excluded (fun z => sum z ≤ possible))
    (crossed : possible < lower) : FactEntailed N (required ++ excluded) (fun _ => False) := by
  refine transfer_reason (pair_reason low high) ?_
  intro z _ bounds
  omega

/-- A known or transported lower requirement meeting an exclusive upper conflicts. -/
theorem exclusive_conflict {N : Atoms α → Prop} {sum : Atoms α → Int}
    {lower upper : Int} {yes no : List (Literal α)}
    (low : FactEntailed N yes (fun z => lower ≤ sum z))
    (high : FactEntailed N no (fun z => sum z < upper)) (crossed : upper ≤ lower) :
    FactEntailed N (yes ++ no) (fun _ => False) := by
  refine transfer_reason (pair_reason low high) ?_
  intro z _ bounds
  omega

/-- Lower requirements travel from a prefix into its authenticated extension. -/
theorem prefix_lower {N : Atoms α → Prop} {small large : Atoms α → Int} {bound : Int}
    {cone : List (Literal α)} (included : RowIncluded N small large)
    (sound : FactEntailed N cone (fun z => bound ≤ small z)) :
    FactEntailed N cone (fun z => bound ≤ large z) := by
  refine transfer_reason sound ?_
  intro z theory bounded
  exact Int.le_trans bounded (included z theory)

/-- Exclusive upper requirements travel from an extension to its prefix. -/
theorem prefix_upper {N : Atoms α → Prop} {small large : Atoms α → Int} {bound : Int}
    {cone : List (Literal α)} (included : RowIncluded N small large)
    (sound : FactEntailed N cone (fun z => large z < bound)) :
    FactEntailed N cone (fun z => small z < bound) := by
  refine transfer_reason sound ?_
  intro z theory bounded
  exact Int.lt_of_le_of_lt (included z theory) bounded

/-- Assuming the target false gives an insufficient possible sum. The condition
cone covers the complete mask used to establish this branch bound. -/
theorem condition_true {N target : Atoms α → Prop} {sum : Atoms α → Int}
    {lower possibleWithout : Int} {required conditions : List (Literal α)}
    (low : FactEntailed N required (fun z => lower ≤ sum z))
    (branch : FactEntailed N conditions (fun z => ¬ target z → sum z ≤ possibleWithout))
    (misses : possibleWithout < lower) :
    FactEntailed N (required ++ conditions) target := by
  classical
  refine transfer_reason (pair_reason low branch) ?_
  intro z _ bounds
  by_cases held : target z
  · exact held
  · have upper : sum z ≤ possibleWithout := bounds.2 held
    omega

/-- Assuming the target true reaches a forbidden sum. This also covers capacity
exclusion: target is the required body, and branch is its proved minimum sum. -/
theorem condition_false {N target : Atoms α → Prop} {sum : Atoms α → Int}
    {upper knownWith : Int} {required conditions : List (Literal α)}
    (high : FactEntailed N required (fun z => sum z < upper))
    (branch : FactEntailed N conditions (fun z => target z → knownWith ≤ sum z))
    (reaches : upper ≤ knownWith) :
    FactEntailed N (required ++ conditions) (fun z => ¬ target z) := by
  refine transfer_reason (pair_reason high branch) ?_
  intro z _ bounds held
  have lower : knownWith ≤ sum z := bounds.2 held
  omega

/-- Both branch exclusions force a contradiction without promoting a missing
branch proof to an empty cone. This law also composes two residual exclusions. -/
theorem both_branches_conflict {N target : Atoms α → Prop} {yes no : List (Literal α)}
    (positive : FactEntailed N yes target)
    (negative : FactEntailed N no (fun z => ¬ target z)) :
    FactEntailed N (yes ++ no) (fun _ => False) := opposed_reasons positive negative

end Zetesis.UsedIntervalReasons

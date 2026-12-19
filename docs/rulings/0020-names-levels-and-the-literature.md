# 0020 Names are words of the theory; two levels joined by proofs

**Status:** Confirmed. The owner decided or stated a preference on each quoted point from 2026-12-16 to
2026-12-17 and confirmed the ruling as drafted on 2026-12-19, which makes each preference a decision. It is
not yet implemented; the names still open are listed under Open items.

**Date:** 2026-12-17

## Decision

Card: none (typed)
Asked: none (typed)
Picked, 2026-12-16, 10:16 AM America/Chicago: "this is not intended as necessarily as a critique, but when it comes for example to the lean formulation of a rule, we have `positive` `gateFalse` and `gateTrue` - this fels off when it comes to naming and deviates a bit from the literature where the elements of a rule's body are broken into the \"positive\" and \"negative\" body elements."
Picked, 2026-12-16, 10:22 AM America/Chicago: "i accept the idea of doing the tril, but also `Producer` is a very odd name - it smacks of a procedural programming idiom/pattern instead of a mathmetical property, definition, etc."
Picked, 2026-12-16, 10:29 AM America/Chicago: "I'm fine with NestedRule"
Picked, 2026-12-16, 10:29 AM America/Chicago: "(as long as it's written in the comments what it denotes)"
Picked, 2026-12-16, 10:30 AM America/Chicago: "yes, the rename should reach the Rust code too I think"
Picked, 2026-12-16, 10:30 AM America/Chicago: "we want clarity everywhere we can achieve it and I'd rather take the time to get the names right"
Picked, 2026-12-16, 10:31 AM America/Chicago: "this will be doubly important I think for version 0.10.0 since I think we can expect collaboration after its release and the code and lean need to be \"accessible\" to people with logic programm/ASP background"
Picked, 2026-12-16, 10:36 AM America/Chicago: "yes, let's add the glossary page to 0.10.0 but carefully"
Picked, 2026-12-16, 1:15 PM America/Chicago: "For (4) we should use `NonDisjunctive`. For (5) is there a real strongman case for keeping `filter:`?"
Picked, 2026-12-16, 1:21 PM America/Chicago: "I like the pair of `PositiveBody` and `NegativeBody` - naming each component also will have broader applicability in other areas (e.g., definition of the reduct transformation)."
Picked, 2026-12-16, 1:53 PM America/Chicago: "An extended literla is either an atom (positive or negative literal), or a literal udner `not`."
Picked, 2026-12-16, 1:53 PM America/Chicago: "A literal is either an atom `p` or an atom \"under a strong/classical negation\" `-p`"
Picked, 2026-12-16, 1:56 PM America/Chicago: "I like having a real type here, partly because it makes representation of the lean work easier, and in some sense helps align with rust's type system. However programmatically I can accept a need to treat it the way zetesis and clingo do on the implementation side of things. But when we prove/verify correctness we can have \"multi-leveled\" proofs via \"bridging\" lemmas and vocabularies"
Picked, 2026-12-16, 1:59 PM America/Chicago: "that's fine I think when it comes to cost, and we can/should see if we can minimize the extent to which we have force the solver through the bridge. Ideally, the solver can be \"Level T\" where sensible and \"Level I\" where truly necessary. This is  similar in aims to how microkernels operate in OS design"
Picked, 2026-12-16, 4:12 PM America/Chicago: "You also wrote \"What shrinks is the number of distinctions a reader must hold that the theory does not make.\" this seems like a significant win that will carry forward"
Picked, 2026-12-16, 4:13 PM America/Chicago: "Also, aligning our vocabulary with the literature can pay dividends since as you mentioned with the proposition we were unable to represent previously, there are likely lemmas and other theorems we can exploit to advance our proof/lean-library work"
Picked, 2026-12-16, 4:14 PM America/Chicago: "I also think it may enable us to exploit Fages theorem within the solver"
Picked, 2026-12-16, 4:15 PM America/Chicago: "that's fine, and I also approve the use of the other theorems and prior art you cited"
Picked, 2026-12-16, 4:37 PM America/Chicago: "Note too that the naming is important to carry over into the cleanup work of the public APIs as well. Some of these are already well-aligned (AnswerSet, WorldView, etc.)"
Picked, 2026-12-16, 4:41 PM America/Chicago: "approved - these items can go in our second-brain as well for better lookup later and again, this is all part of our broader aims for version 0.10.0"
Picked, 2026-12-16, 8:31 PM America/Chicago: "I am not opposed to doing actual rewrites of existing code provide we don't lose correctness and can win on both clarity, engineering and alignment with our lean formulations. So for example, you mentioned that changing Region to PartialInterpretation or PartialModel is a big change - I wouldn't shy away from it since (a) we've already seen how altering vocabulary enabled us to see better openings and connections we can use, and (b) it helps with clarity to ASP practitioner when it comes to understanding the sovler, and (c) helps the lean align with the code and makes the algebra easier to relate to core ASP concepts"
Picked, 2026-12-16, 8:32 PM America/Chicago: "I am also not opposed to doing similar renames for the algebra if it shown to be warranted - some operations are clear and have parallels (for example) in functional programming, but it's not necessarily a given"
Picked, 2026-12-16, 8:34 PM America/Chicago: "and we should bear in mind that the public \"solver API\" already attempts to target the register of a logic programmer/ASP practitioner, there's no reason why the solver fundamentals shouldn't as well. Obviously when it comes to Phase 2, the register shifts a bit since the \"backends\" deal with distinct implementations of the core algebra for different hardware platforms, but you should get the idea"
Picked, 2026-12-16, 8:35 PM America/Chicago: "i think running core concept naming by me like we did earlier is a good exercise"
Asked, 2026-12-17: The statement of the search, as amended: "Close the partial interpretation under the program. If it is inconsistent, it has no answer set. If it is total, verify that it is an answer set. Otherwise choose an open atom and do the same for both refinements."
Picked, 2026-12-17, 8:34 AM America/Chicago: "i approve"
Picked, 2026-12-17, 8:44 AM America/Chicago: "the algebra necessarily overlaps with Lean and with Phase 2 I think"
Picked, 2026-12-17, 8:57 AM America/Chicago: "the operation `assign` is also distinct from \"querying\" the interpetation. The former is an assertion the latter is a query"
Picked, 2026-12-17, 9:06 AM America/Chicago: "I am fine with using `Search` instead of walk"
Picked, 2026-12-17, 9:10 AM America/Chicago: "I apporve of `is_undefined` if the code reads better and I suspect it's better than a conjunction of \"not true and not false\""
Picked, 2026-12-17, 9:16 AM America/Chicago: "`unassigned` again somehow feels like \"give me the set of literals whose values/denotations are unassigned\" - so it feels like a query by property as opposed to a construct. `new` feels a bit better when paired with `PartialInterpretation` since it says directly we are \"constructing a new partial interpretation\""
Picked, 2026-12-17, 9:21 AM America/Chicago: "I don't quite like `class` because it can get confused with (a) a rust/OOP concept, or with (b) class as in a set + operations its closed under. If it's closer in intent to (b) that can be fine though. Items `G` i agree don't bleong in the algebra directly but lower level and likely even on a \"per backend basis\" since what works for a CPU backend naming might not work for a CUDA or Metal one"
Picked, 2026-12-17, 9:43 AM America/Chicago: "we can remove it I think - I agree that `completion` is very close to clark's completion and while we likely will potentially use clark's completion for the class of programs where it behooves us, we shouldn't confuse anyone"
Picked, 2026-12-17, 9:46 AM America/Chicago: "All and Any aren't quite Conjunction and Disjunction - they're the \"unviersal forms\" of them"
Picked, 2026-12-17, 9:47 AM America/Chicago: "For (1) i like `Candidate`"
Picked, 2026-12-17, 9:48 AM America/Chicago: "I also like `RefinementOperator` and `RefinementOutcome`"
Picked, 2026-12-17, 9:49 AM America/Chicago: "I tend to like the relational operators it propsoed unless you can find a \"hole\""
Picked, 2026-12-17, 9:51 AM America/Chicago: "i accept your leans here"
Picked, 2026-12-17, 10:11 AM America/Chicago: "I like family."
Picked, 2026-12-17, 10:12 AM America/Chicago: "Let's use `CounterExamples` (plurarl form for the set, singular for an individuum)."
Picked, 2026-12-17, 10:14 AM America/Chicago: "I'm fine with the spelling you propose."
Picked, 2026-12-17, 10:14 AM America/Chicago: "when it comes to PartialInterpretation vs. PartialModel - the determining factor here is if there is a \"guarantee of truthiness\". What i mean is that interpretations do not necessarily have to be models in FOL, but for us, the notion that we are building towards a model suggests that PartialModel conveys additional invariants with it?"
Picked, 2026-12-17, 10:16 AM America/Chicago: "I don't think \"closed\" should be a type of it's own - it's not a noun for one thing and it seems to almost overlap with what we usd to term \"frozen\" but now have a new name for"
Picked, 2026-12-17, 10:19 AM America/Chicago: "we can possible use `Reduct` as a base type and since youe xpressly mentioned the Ferraris reduct here that can be a subtype that now allows us to optionally add the Gelfond/Zhang A-log reduct later as a peer?"
Picked, 2026-12-17, 10:21 AM America/Chicago: "I agree on the cautions, but we can eventually (not in version 0.10.0) add a CLI flag that can toggle aggregate semantics"
Asked, 2026-12-17: (A) `Region` becomes `PartialInterpretation`; `PartialModel` is kept for a partial interpretation that is proved to satisfy the program.
Picked, 2026-12-17, 10:23 AM America/Chicago: "For (A) I confirm the naming"
Picked, 2026-12-17, 10:26 AM America/Chicago: "I like the use of Pending"
Picked, 2026-12-17, 10:28 AM America/Chicago: "I like using \"extensional\" I think."
Picked, 2026-12-17, 10:35 AM America/Chicago: "we can use `NestedBody` and we are introducing the term ourselves here so I think that's ok that the literature doesn't mention it."
Picked, 2026-12-17, 10:44 AM America/Chicago: "I like feasible"
Picked, 2026-12-17, 11:23 AM America/Chicago: "determining set is a good name I think"
Picked, 2026-12-17, 11:25 AM America/Chicago: "I like it AND the fact taht we are able to as a consequence REMOVE word is a solid argument in favor as well"
Picked, 2026-12-17, 11:29 AM America/Chicago: "I agree shorter is not always clearer - the clarity comes from the names and alignment with prior actual ASP theory and our ability to \"essentially come close to importing it as-is\""
Picked, 2026-12-17, 11:31 AM America/Chicago: "there are places where failings or \"lean-isms\" will be unavoidable so we shouldn't chase perfect at the expense of good"
Asked, 2026-12-19: Ruling 0020 is proposed; confirming it as a whole makes every preference a decision.
Picked, 2026-12-19, about 8:44 AM America/Chicago: "Let's confirm ruling 0020 and then give me an update on what is actively being worked when it comes to version 0.10.0"
Meaning: operationalization by the 0.10.0 implementer: the owner's words above were typed over two days as
answers to proposals and tables of names; no card was used. They are of three kinds, and the ruling keeps them
apart. *Decisions* are the answers that confirm, approve or direct: the rename reaching the Rust code, the
names `NestedRule` and `NonDisjunctive`, the two definitions of a literal, the two levels, the use of the
literature's results, the statement of the search, `Search`, `is_undefined`, the removal of the counted visit,
`PartialInterpretation`, `Counterexamples` and its spelling, `NestedBody`, and the two cautions on clarity.
On *feasible* the owner chose the word; that the constraints are tested on the closure is the library's
existing definition, kept.
*Preferences* are the answers of the form "I like": `PositiveBody` and `NegativeBody`, `new`, `Candidate`,
`RefinementOperator` and `RefinementOutcome`, the relational operators' names, `Family`, `Reduct` with
`FerrarisReduct`, `Pending`, `extensional`, `feasible`, `determining set`. The ruling records each preference
as the name of record; his confirmation of 2026-12-19 makes them decisions, and the
[table of names](../0.10.0/names.md) marks them decided. Everything else below the Decision is the implementer's drafting: the grammar of names
as a rule, the reserved words, the method of change, the order of work and the stop rule's wording. The owner
named `assign(a, true)` and `assign(a, false)` and the distinction between an assertion and a query; that the
same distinction is a rule for every operation is the implementer's reading. He wrote `CounterExamples`; the
spelling of record, `Counterexamples`, is the one he accepted two minutes later.

## Context

Until this ruling the solver's fundamentals carried names of their implementation: a `Region` was `held`,
`cut` or `open`; a `Walk` made a `Visit`; a rule's body had `gateTrue` and `gateFalse`; a check ran against a
`FrozenReduct`; the search looked for `Countermodels` in a `Class`. The public solver interface already spoke
as a logic programmer does (`AnswerSet`, `WorldView`, `Candidate` in the manual's sense), and
[AGENTS.md](../../AGENTS.md) already required the logic programmer's vocabulary at semantic boundaries. Below
that boundary a reader who knows answer set programming had to learn a second vocabulary before the
correctness argument could be read, and the Lean library had the same second vocabulary.

The cost was measured once before it was ruled on. Two trials restated the Lean definitions of a rule, a
program and an answer set in the literature's words. In the first, a proposition that the library could not
state before (an answer set is a supported model, for the ladder of rule forms as data) became a theorem with
its usual name. In the second, the definition of an answer set for a program with strong negation was written
on a real type of literals and joined to the existing library by a bridge of 423 lines, with the proposition
of Gelfond and Lifschitz (1991) that relates the two as its main theorem. What became smaller in both was the
number of distinctions a reader must hold that the theory does not make.

The words themselves were read in their sources, not recalled. Van Gelder, Ross and Schlipf, *The Well-Founded
Semantics for General Logic Programs* (1991), Definition 2.4: a partial interpretation is a consistent set of
literals whose atoms are in the Herbrand base, and a total interpretation is one that contains every atom or
its negation; "the natural ordering on partial interpretations is ⊆"; Definition 2.6: a partial model is a
partial interpretation that can be extended to a total model. Lifschitz, Tang and Turner, *Nested Expressions
in Logic Programs* (1999): a rule's body may hold `not not l`, `not not not F` is equivalent to `not F`, so
three forms of body literal suffice. The reading record for the other sources is kept outside the repository;
a source is cited in the repository only for what was read in it.

## Ruling

### 1. A name is a word of the theory

A name in the Rust code, the Lean library, the manual and the command-line output that denotes a concept of
answer set programming is the word the literature uses for that concept, in the sense the literature gives
it. Its documentation comment says what it denotes and names the source. This holds for the solver's
fundamentals as it already holds for the public interface. A name of the implementation (a mask, a word of
bits, a queue) stays an implementation name and is not dressed as a concept.

### 2. Where the literature has no word

The project may introduce a term. It does so once, in the glossary, with the words "a term of this project",
its definition and the nearest term of the literature. The terms introduced so far are *nested literal* and
`NestedBody`, *dneg-literal* (a literal under default negation), *determining set*, *feasible*, *refinement* (a proper extension) and *pending*. The name *extends* for
the order on partial interpretations is also the project's: the sources read call it inclusion, the knowledge
order or the precision order. For a determining set `S` of a program, a subset `z` of `S` is a
*fixed point of Γ restricted to `S`* when Γ(`z`) ∩ `S` = `z`: Γ(`z`) itself may hold atoms outside `S`. It is
*feasible* when Γ(`z`), not `z`, satisfies every constraint.

### 3. Fewer distinctions than words

No name is introduced for a distinction the theory does not make. Between two candidate vocabularies, the one
that removes a word is preferred. Shorter is not the measure: the measure is whether a definition or theorem
of the literature can be stated in the library close to as written.

### 4. The form of a name shows the kind of operation

A constructor is a noun or `new`. A query is a question or a property (`value`, `is_true`, `is_undefined`). An
assertion is a verb (`assign`). An operation that both asserts and answers is split, or its documentation
states both effects. A family or set is named in the plural and its member in the singular
(`Counterexamples`, `Counterexample`).

### 5. Reserved words

- *satisfies* is the relation between an interpretation and a literal, a body, a rule or a program. No
  operation that changes a value is named with it.
- *model* is used only where a guarantee is proved. The object of the search is a `PartialInterpretation`: it
  carries no guarantee. `PartialModel` is kept for a partial interpretation with a proved one; the
  well-founded model is the first case. Which guarantee the type certifies is open. Two candidates are
  distinct and neither implies the other without a premise: the source's (some total model extends it) and
  the one a search can use (every answer set extends it, which holds of anything when the program has no
  answer set). The type states the one it proves.
- *completion* is Clark's completion and nothing else.
- *closed* is a property of a partial interpretation, not a type.
- *frozen* is retired as a word for a concept: it names no object of the theory. The interner's use of the
  word is an implementation name and is settled separately.
- *naf-literal* is not used. Default negation is the term; *dneg* is its short form.

### 6. Two levels joined by proofs

*Level T* states the theory on real types: `Literal` (an atom or its strong negation), `ExtendedLiteral` (a
literal, or a literal under `not`), the body of a rule in the three-part form as `PositiveBody`,
`NegativeBody` and `NestedBody`, the reduct as a transformation of a program, `AnswerSet`. The three parts
describe a rule whose body is a conjunction of literals, each under no, one or two default negations. A rule
with a nested expression in general (a disjunction in a body, a negation of a whole expression) keeps the
structure of its expression unless a translation to the three-part form is proved. *Level I* is the representation the implementation
needs: `-p` as a second atom with a consistency condition, lists and masks for sets. A *bridge* is a proved
statement that a level I object denotes a level T object and that an operation on one is the operation on the
other. The solver and its Lean are written at level T where that is sensible and at level I where it is truly
necessary, and the part that must be trusted at level I is kept small. A definition taken from the literature
is stated at level T first.

### 7. The names of record

The [table of names](../0.10.0/names.md) lists every old name with its new one, its source and its state:
decided, proposed or open. The decided names at the date of the confirmation are these.

| Concept | Name of record | Replaces |
| --- | --- | --- |
| Rule forms, from the least general | `DefiniteClause`, `HornClause`, `NormalRule`, `ChoiceRule`, `NestedRule`; `Formula` for the general case | the taxonomy by `Producer` |
| A program without disjunction in a head | `NonDisjunctive` | (new) |
| The parts of a rule's body | `PositiveBody`, `NegativeBody`, `NestedBody` | `positive`, `gateFalse`, `gateTrue`; `doubleNegative` |
| A ground condition whose truth is fixed outside the program, such as a comparison of two terms | `extensional` | the role of `filter`; the field's shape is open |
| The object of the search | `PartialInterpretation` | `Region` |
| Its constructor | `new(n)`, `try_new` | `all_open` |
| Its assertion | `assign(a, true)`, `assign(a, false)` | `hold`, `cut` |
| Its queries | `value(a)`, `is_true`, `is_false`, `is_undefined` | `decision`, `is_held`, `is_cut`, `is_open` |
| Its order and properties | *extends*; *refinement*, a proper extension; *total*, no undefined atom | in the Lean, `Inside` and `Refines` (proposed) |
| The search | `Search` | `Walk` |
| A total partial interpretation not yet verified | `Candidate` | `Visit` |
| A partial interpretation produced and not yet processed | `Pending` | `Entry` |
| An operator the closure applies, and one application's result | `RefinementOperator`; `RefinementOutcome` with `Unchanged`, `Refined`, `Inconsistent` | `Subject`, `SubjectStep` |
| What a search looks for | `Family`, with `AnswerSets` and `Counterexamples` | `Class`, `AnswerSetsSought`, `Countermodels` |
| The reduct | `Reduct` for the notion; `FerrarisReduct` for the present one | `FrozenReduct` |
| Relational operators | `equijoin`, `head_projection`, `least_fixed_point`; `union`, `filter`, `All`, `Any` kept | `join`, `project`, `least` |
| The theorem on atoms under default negation | a *determining set* and the *feasible* fixed points of Γ restricted to it | seed, carrier, `Accept`, `NegatesWithin` |

### 8. The search is stated once

> Close the partial interpretation under the program. If it is inconsistent, it has no answer set. If it is
> total, verify that it is an answer set. Otherwise choose an open atom and do the same for both refinements.

This sentence is the specification of the search for answer sets, for the code, the Lean and the manual. The
same search serves a second family: the counterexamples to a candidate, which are the models of the
candidate's reduct that are proper subsets of it. The general form reads "it has no member of the family
sought" and "verify that it is a member of the family sought"; that wording is the implementer's. Learning
from conflicts, optimization and the division of a search among workers are each stated as a refinement of
the search that keeps its result, with the proof or the argument that it does.

### 9. The counted visit is removed

`Counting`, `Step::Counted` and `Visit::Counted` leave the algebra. No caller in the solver selects them. The
operation that counts the answer sets of a program is a different one, with its own contract, and stays.

### 10. The literature's results are used, each read first

A theorem of the literature may be used in the solver or the library when it was read in its paper, with its
hypotheses, and stated in the library's list of results with one of three marks: stateable as it stands,
stateable with a stated translation, not yet stateable. Fages's theorem for tight programs is the first
entry. The relation of answer sets to the well-founded model, strong equivalence, splitting, loop formulas
and unfounded sets, and explicit definitions are candidates under the same condition.

### 11. Change may be a rewrite

A rename, and where it serves a rewrite, is allowed when no correctness is lost and clarity, engineering and
agreement with the Lean all gain. The size of a change is not an argument against it. The method is in the
[table of names](../0.10.0/names.md#method): a name whose only change is the word is renamed in place; a
definition whose shape changes is written beside the old one and joined to it by a bridge, and the old one is
removed when its last user is gone. The algebra's operations, names and laws, together with their Lean, are
one piece of work that is settled before the backends are reworked, with the backends' needs as an input.

### 12. A stop rule

Good is not given up for perfect. A place where Lean's own idiom or the implementation's needs prevent the
literature's form is recorded in the glossary with its reason and left. A name is discussed with the owner
once per group of names; a group that is settled is not reopened without a new fact.

### 13. Not in 0.10.0

A second reduct (Gelfond and Zhang's, for aggregates) as a peer of `FerrarisReduct`, and a command-line option
that selects the semantics of aggregates. A change of the thread runtime is not part of this ruling: it is
made only when a measurement shows a clear improvement.

## Consequences

- The algebra's public names change, and with them the names in its clients, the Lean library, the manual's
  [vocabulary page](../book/vocabulary.md) and the solver's statistics. Each change is recorded in
  [api-changes.md](../0.10.0/api-changes.md).
- About two thousand source lines and sixteen hundred Lean lines hold the word *frozen*; its retirement is the
  largest single rename and has its own branch.
- A glossary page is added to the manual. It is the one place where a term is defined, where a term of the
  project is marked as such, and where a departure under rule 12 is recorded.
- Reading comes before use (rule 10), so a result's entry in the list may wait on a paper.
- Rule 6 adds bridges that must be proved. The trials measured the first at 423 lines.

## 0.9.0 compatibility

Breaking for callers of the 0.9.0 algebra and of every public item renamed, under
[0008](0008-preserve-0.9.0.md). The published 0.9.0 release, its tag and `release/0.9` are untouched. The
renames land in 0.10.0 by the rule that governs its other removals and renames
([0012](0012-cleanup-and-optimization.md) rule 5, and [0016](0016-rust-api-clean-break.md) when confirmed).
The command-line interface and its output stay under 0008's contract. This ruling gives no permission to
change a printed label or a JSON key: [0015](0015-output-and-receipt-identity.md) and 0016 are proposed and
leave that question open, so each such change needs the owner's recorded approval.

## Implementation notes

- The table of names is the working list. A row moves from open to proposed to decided there; this ruling is
  not edited for it.
- Each group of renames is one topic branch with the whole gate green, the Lean and the manual changed in the
  same branch as the code they describe.
- The removal under rule 9 is its own branch and corrects the manual paragraphs that still describe a counted
  interval as current behavior.
- The order of work, the laws owed for each renamed operation and the disagreements between code and
  documentation found while the names were read are in the table of names' document.

## Open items

- A public source for *extended literal* in the sense of the Decision's definition.
- The guarantee that `PartialModel` certifies (rule 5).
- The names still open in the table: the order of choices (`SearchOrder`, its shape), the closure's outcome,
  `bind` and `rows`, the group that leaves the algebra for the backends, and the identifier for "the atoms of
  a program under default negation".

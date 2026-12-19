# 0019 An arithmetic failure in a rule: omit what has no value, refuse what cannot be held

**Status:** Confirmed. The owner ruled on rule 1, on the two rules of the Context table and on unbounded integers on 2026-12-14, and approved the ruling as drafted on 2026-12-15. Rule 3 is not yet implemented for an aggregate guard; the code's present difference is stated under Context.

**Date:** 2026-12-14

## Decision

Card: none (typed)
Asked: none (typed)
Picked, 2026-12-14, before 5:35 PM America/Chicago: "This \"when may an arithmetic failure in a head refuse a program?\" needs to have a principled answer: we could (a) have an arithmetic failure in the head of a rule simply drop the rule in some sense, or (b) refuse it and flag for the model author."
Picked, 2026-12-14, before 5:35 PM America/Chicago: "Is there another principled option?"
Asked: Shall I write this as a ruling proposal for the record, or do you want to rule on it now?
Picked, 2026-12-14, before 5:35 PM America/Chicago: "yes please"
Picked, 2026-12-14, before 6:03 PM America/Chicago, on reading the draft (the two rules were typed as a code block): "I'm inclined to think that for: `h(2000000000*Y) :- p(Y), N=#count{1}, Y=N.` `h(2000000000*Y) :- p(Y), Y=#count{1}.` the behavior should be identical. The inclusion of the equality test in the first rule shouldn't change the semantics from the perspective of zetesis"
Picked, 2026-12-14, before 6:11 PM America/Chicago: "unbounded integers are not in scope for zetesis 0.10.0 - we are expressly targetting clingo 5.8.3 as our input language. clingo-6 has unbounded integers and that work will be part of a successor project to zetesis"
Picked, 2026-12-14, before 6:11 PM America/Chicago: "you can continue - I was going to reconsider but changed my mind - for zetesis we are dealing with clingo 5.8.3 - in future version I think we will add the clingo-6 dialect, but not now"
Picked, 2026-12-14, before 6:19 PM America/Chicago: "regarding \"a later version of zetesis, not a successor project\" - this is an open question."
Picked, 2026-12-14, before 6:19 PM America/Chicago: "I thinkw e should refuse and keep that behavior - input language refers to syntax not the wrapped values. I think the behavior of zetesis is more \"mathematically principled\" and correct than clingo's"
Asked: The other half of rule 1: a zero divisor omits its instance with a warning. This is your option (a), and it is what both clingo and zetesis do today. You have not said yes to it.
Picked, 2026-12-14, before 6:22 PM America/Chicago: "I think we shuold continue iwht option (a)"
Picked, 2026-12-14, before 6:25 PM America/Chicago: "I am not relitigating the overflow when it comes to option (a) i was directly answering \"a zero divisor omits its instance with a warning\""
Asked, 2026-12-15: Does your approval cover ruling 0019 as drafted, so that I set its status to accepted with "I approve" as its Picked line?
Picked, 2026-12-15, about 10:47 AM America/Chicago: "Let's say I approve ruling 0019 as well"
Asked, 2026-12-19: Do you rule that `X \ Y` gives 0 when `Y` is -1, including at the least integer, with `X / Y` still refused there?
Picked, 2026-12-19, about 12:50 PM America/Chicago: "we can alter the behavior in both zetesis and themelios and rope that in to the overall work on both those fronts"
Meaning: operationalization by the 0.10.0 implementer. The owner asked for a principled answer and named two options; his answers of 2026-12-14 chose among the options below, and his answer of 2026-12-15 approves the ruling as drafted, with the parts he had not answered one by one: option (d) as not taken, and the limit of rule 5. The implementer answered that the question holds two different failures, that (a) is the standard meaning for one and unsound for the other, and that two further options exist, (c) and (d) under Ruling. The owner asked for that answer as a ruling proposal. The rule below was the implementer's recommendation: it states as a decision what the manual already describes as behavior, adds the requirement that the answer not depend on the route of evaluation, and names one case where the code does not yet meet it. The two answers on unbounded integers decide option (c); where that work will be done, in a later version of zetesis or in a successor project, is an open question by his later answer. His last answer chooses refusal for a value that cannot be held and keeps the difference from clingo: the input language is clingo 5.8.3's syntax, not its wrapped values. His answer on option (a) is read with the statement it answers: an operation without a value omits its instance, with a warning, as zetesis does today; it does not withdraw the refusal he chose for overflow. The answer on the two rules agrees with rules 3 and 4 for the two rules of the Context table; the implementer reads "identical" as: both admitted, with the answer clingo gives.

## Context

The manual states the present behavior under
[Numeric boundaries and refusal meaning](../book/reference/language.md#numeric-boundaries-and-refusal-meaning):
a division or remainder by zero omits its instance with a warning; overflow of the signed 32-bit
carrier, a negative exponent and arithmetic on a nonnumeric value refuse admission; a comparison that
is defined and false excludes a substitution, and nothing in an excluded substitution is evaluated.
No ruling records why, so a reviewer cannot tell a defect from a design choice.

Measured on 2026-12-14 with clingo 5.8.3 and the 0.9.0 release binary:

| Program | clingo 5.8.3 | zetesis 0.9.0 |
| --- | --- | --- |
| `p(0). p(2). h(6/Y) :- p(Y).` | `h(3)`, with an info line | `h(3)`, with a warning |
| `p(2). h(2000000000*Y) :- p(Y).` | `h(-294967296)` | refused: overflow |
| `p(1). p(2). h(2000000000*Y) :- p(Y), N=#count{1}, Y=N.` | `h(2000000000)` | `h(2000000000)` |
| `p(1). p(2). h(2000000000*Y) :- p(Y), Y=#count{1}.` | `h(2000000000)` | refused: overflow |

The last two rows are one rule written two ways. In both, the substitution `Y = 2` cannot satisfy the
body. zetesis excludes it when the equality is a comparison between terms, and evaluates the head for
it when the same equality is an aggregate guard. The second answer therefore depends on how the rule
is written and on which literal the grounder uses to bind a variable. The review of the binding plan
on 2026-12-14 found two more programs of this kind, where the side of an equality or the names of the
variables decided between an answer and a refusal.

## Ruling

1. **Two failures, two answers.** An arithmetic failure in a ground instance of a rule is one of two
   kinds.
   - *The operation has no value.* A division or remainder by zero. No ground term exists to
     substitute, so the rule has no such instance. The instance is omitted and a warning names the
     statement.
   - *The value exists and cannot be held, or the operation is outside the language.* Overflow of the
     integer carrier, a negative exponent, arithmetic on a nonnumeric value. The program is refused,
     with a diagnostic for its author. Such an instance is never omitted and its value never wraps:
     the atom it would derive belongs to the program's meaning, and an answer without it would be
     wrong.

   The value in question is the value of the expression that the program writes, in the integers. A
   number that only one way of computing it would pass through is not a value of the program. The
   remainder shows the difference: `X \ Y` with `Y = -1` is 0 for every `X`, and 0 can be held, so
   the instance has the value 0 also when `X` is the least integer, where the quotient cannot be
   held. `X / Y` at that pair asks for the quotient and is refused. (Clarified on 2026-12-19; before
   that day both operations were refused at that pair.)
2. **The same answer in every position.** Rule 1 holds for a head, a body, a guard, an aggregate
   element and a condition alike. A head has no rule of its own.
3. **Which instances count is defined by the program, not by the route.** A substitution for a rule's
   variables is *excluded* when a body literal that grounding decides is false under it. Grounding
   decides a comparison between defined terms; a literal over a
   [certain predicate](../book/architecture/grounding.md#certain-predicates); a default negation that
   the dependency order has settled; and an aggregate guard, of either relation and on either side,
   whose carrier under that substitution is decided. Nothing in an excluded substitution is evaluated,
   so nothing in it can fail. Every other substitution is *reached*, and rule 1 applies to it in full.
4. **Invariance.** Whether a program is admitted, and its answer sets, do not change when its
   variables are renamed consistently, when the literals of a body are written in another order, when
   the sides of an equality are exchanged, or when the grounder chooses another literal to bind a
   variable. A dependence of this kind is a defect, whatever the program.
5. **A stated limit.** A substitution whose body depends on the candidate interpretation is reached.
   A program can therefore be refused for an instance that is true in no answer set. This is a
   refusal, never a wrong answer, and the manual states it.
6. **Options not taken.**
   - (a) for every failure: omitting an instance whose value exists loses an atom of an answer set
     without a refusal.
   - (c) integers without a bound: it would remove the second kind of failure entirely. The owner
     ruled it out of scope for now: the input language of zetesis is that of clingo 5.8.3, whose
     integers are bounded. clingo 6 has unbounded integers; whether that dialect comes in a later
     version of zetesis or in a successor project is open.
   - (d) refusal at use: keep a failing instance marked and end the run only if a candidate satisfies
     its body. It is sound and refuses fewer programs, but a refusal then depends on how far the
     search went, and a run that stops after its first answers may not meet it.

## Consequences

- The manual's policy becomes a decision that reviews and tests can cite.
- The fourth program of the table is a defect under rule 3, and so is every program whose admission
  follows the binding plan's choice of producer. Fixing them changes refusals into answers; no
  admitted program changes its answer sets.
- Rule 4 is a property that tests state directly: one program, its renamings, its body permutations
  and its equalities reversed, with one expected result.
- zetesis keeps a deliberate difference from clingo: clingo wraps where zetesis refuses. The input
  language is clingo 5.8.3's in syntax and in the meaning of programs; a wrapped value is not what a
  program means.
- The limit of rule 5 stays while the input language is that of clingo 5.8.3.
- By the clarification of rule 1, a remainder by -1 at the least integer is admitted with the value
  0, as clingo gives it. zetesis's own evaluators follow it in 0.10.0; the evaluator of themelios
  follows with the themelios work that precedes the next pin.

## 0.9.0 compatibility

Not breaking. The published 0.9.0 release is untouched ([0008](0008-preserve-0.9.0.md)). In 0.10.0,
programs that 0.9.0 refuses under the fourth row's pattern are admitted with the answer sets clingo
gives; this is listed in the changelog as a fix.

## Implementation notes

- The aggregate-guard case of rule 3 belongs to the grounding element of the quality pass
  ([0012](0012-cleanup-and-optimization.md)): a test first, from the table's third and fourth rows.
- The binding plan's part of rule 4 is in work on the branch that fixes the plan's dependence on
  variable names; its tests cover renaming, body order and the sides of an equality.
- The manual's section is revised to cite this ruling and to state rules 3 to 5 in one place.
- The language coverage checklist gains a row for rule 4.

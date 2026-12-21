# Differences from main

This page lists the deliberate differences between the 0.10.0 line
and `main` that are not part of a work package.

## clingo 5.8.3 is the oracle

- `main` pins clingo 5.8.2. The 0.10.0 line pins clingo 5.8.3
  (`#59`, integration commit `74eb47aa2`).
- Ruling 0009 names clingo 5.8.3, pinned exactly, as the primary
  reference.
- Owner direction of 2026-12-11: 0.10.0 standardizes on clingo
  5.8.3, also where no user-facing behavior differs. A clingo
  point release is not a blocker.
- Consequence: the oracle stage of a `main`-based branch refuses
  clingo 5.8.3. On a host with only 5.8.3, that stage is reported
  as not run, not as a failure.
- Recorded oracle results that name clingo 5.8.2 are evidence.
  They are not rewritten.

## A wrong answer of 0.9.0 is fixed here only

- 0.9.0 and `main` derive instances outside a variable's range when
  a rule binds variables by ranges and relates them by an arithmetic
  equality whose result is another ranged variable.
  `p(X,Y,Z) :- X=1..2, Y=1..2, Z=0..2, X+Y=Z.` gives `p(1,1,2)`,
  `p(1,2,3)`, `p(2,1,3)` and `p(2,2,4)`; clingo 5.8.3 gives `p(1,1,2)`.
  Products and quotients err alike. `Z=X+Y` and the same rule over
  facts are right.
- The fault is in code of 2026-11-30 (`2b39d5ce3`), an ancestor of
  `v0.9.0`.
- Owner direction of 2026-12-19: the fix is in 0.10.0. There is no
  0.9.1 for it, and the 0.9.0 release is untouched
  ([0008](../rulings/0008-preserve-0.9.0.md)).
- The changelog lists the fix under 0.10.0.

## A second wrong answer of 0.9.0 is fixed here

- 0.9.0 and `main` compare two values in the catalog's storage
  order, not in term order, where a rule reads its own head
  predicate, its body otherwise holds only positive atoms with
  variable arguments, and `<`, `<=`, `>` or `>=` relates two
  variables. The orders differ only when neither value is a number,
  `#inf` or `#sup`.
  `edge(a,b). edge(b,"s"). reach(X,Y) :- edge(X,Y).
  reach(X,Z) :- reach(X,Y), edge(Y,Z), X < Z.` loses `reach(a,"s")`,
  which clingo 5.8.3 derives.
- The fault is in code of 2026-11-20 (`d5ef744a8`), an ancestor of
  `v0.9.0` and not of `v0.8.0`.
- The fix is on the 0.10.0 line (`d6912a546`), and the changelog
  lists it under 0.10.0. The 0.9.0 release is untouched
  ([0008](../rulings/0008-preserve-0.9.0.md)). No 0.9.1 is planned
  for it; that follows the direction given for the first fault and
  is not yet confirmed for this one.

## A remainder by -1 has the value 0

- 0.9.0 and `main` refuse `X \ Y` at the least 32-bit integer and
  `-1` as an overflow wherever their scalar evaluator computes it.
  The 0.10.0 line gives it the value 0 on every route, as
  clingo does: the clarification of 2026-12-19 in
  [ruling 0019](../rulings/0019-arithmetic-failures-in-a-rule.md).
  The division at that pair is still refused.
- The pinned themelios still refuses that remainder. zetesis's own
  evaluators do not use it for a program's arithmetic. Two readers
  do: an argument of the query library, and a contract claim of the
  corpus. The first follows when themelios changes and the pin
  moves.

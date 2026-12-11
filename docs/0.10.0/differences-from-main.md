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

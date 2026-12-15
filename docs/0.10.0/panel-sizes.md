# The sizes of the batch `panel`

The batch `panel` times unsatisfiable cases of families whose size is a
constant. The owner ruled on 2026-12-14 that each size is set by
measurement: for each family, the smallest size that zetesis 0.9.0 decides
in 1 to 10 seconds, and one size above. This note records the measurement.

The figures here chose the sizes. They are not baselines: the machine was
in use during part of the run, and the bench takes its baselines fresh.

## How it was measured

- Binary: `zetesis` built in release mode at the tag `v0.9.0`
  (`55672e5df`); SHA-256 of the binary begins `9313d10c7b729ba0`.
- Command: `zetesis solve --count FILE`, default threads (14 on the machine used).
- Each size was run three times with a limit of 60 seconds. The table gives
  the median, in seconds of wall time. "over 60" is a run cut at the limit;
  such a size was run once.
- Sizes were changed by the `#const` line of the family's small case.

## Results

| Family | Sizes measured (median seconds) | In the batch |
| --- | --- | --- |
| Pigeonhole, choice encoding (`pigeonhole` variant 01) | n=10: 0.21; n=11: 2.05; n=12: 22.74 | 11, 12 |
| Tseitin on the grid (`tseitin` variant 01) | n=5: 0.05; n=6: 21.84 | 5, 6 |
| Tseitin on the complete graph (variant 01) | n=8: 1.36; n=9: over 60 | 8, 9 |
| Tseitin on the wall of bricks, counted (variant 01) | n=6: 0.35; n=8: over 60 | 6, 8 |
| Tseitin on the wall of bricks, in clauses (variant 03) | n=6: 0.34; n=8: over 60 | 6, 8 |
| Chain of exclusive ors, defined (`xor-chain` variant 01) | n=21: 1.35; 22: 2.71; 23: 5.11; 24: 10.77; 26: 41.16 | 21, 22 |
| Chain of exclusive ors, counted (variant 02) | n=21: 1.27; 22: 2.39; 23: 5.01; 24: 9.51; 26: 40.47 | 21, 22 |
| Chain of exclusive ors, in clauses (variant 03) | n=21: 1.35; 22: 2.71; 23: 5.09; 24: 10.82; 26: 41.56 | 21, 22 |
| Tours of an odd rectangle, not tight (`hamiltonian-cycle` variant 01) | 7 by 9: 8.15; 7 by 11: over 60; 5 by 13: 3.31; 5 by 15: 41.07 | 7 by 9, 7 by 11 |
| Tours of an odd rectangle, tight (variant 02) | 5 by 7: 9.07; 5 by 9: over 60 | 5 by 7, 5 by 9 |

## Where the rule did not fit

- Three Tseitin families have no size in the window: the grid and the two
  walls go from under half a second to over 20 seconds in one step, and the
  wall's side is even. The batch takes the largest size under the window
  and the next above.
- For five families the size above is past 60 seconds for 0.9.0 at 14
  threads.
- Two pigeonhole encodings (variants 02 and 03) take 0.02 seconds or less at
  every size up to 15, the largest tried. They are not in the batch.
- The mixture of parity and ordinary clauses (`standalone/parity` variant
  02) is satisfiable and its time does not grow steadily with its size
  (p=17: 1.36; p=23: 36.65). It is a standalone program with one size, so it
  is not in the batch.

## The batch `large` is another measurement

Membership of `large` is not taken from the figures above. It is decided by
the corpus runner on the current code at its default of one solver worker
thread, with the batch's deadline of 60 seconds. On 2026-12-14 that run left
seven cases of this batch without a verdict: the five above, 12 pigeons, and
Tseitin on the grid of side 6. With four worker threads the runner decided
the last two.

## What clingo does on the same cases

clingo 5.8.3 was run once on each case of the batch, to confirm
`UNSATISFIABLE`, with a limit of 300 seconds. It confirmed 18 of the 20. It did
not finish 12 pigeons or Tseitin on 9 vertices; both are unsatisfiable by the
argument in their headers, and the oracle gate accepts for them a search
that is cut at its time limit.
clingo took 16 seconds for 11 pigeons, 22 seconds for Tseitin on 8
vertices and 15 seconds for the 5 by 9 rectangle of the tight encoding, and
under 2 seconds for every other case. The 7 by 11 rectangle of the encoding
that is not tight, which 0.9.0 does not decide in 60 seconds, took clingo
0.04 seconds.

The family that is not tight does not measure the learning of loops. On
the 7 by 9 rectangle 0.9.0 visits about seven million regions and starts no
reduct query, by its own statistics, and clingo records no loop lemma. The
case is hard before any candidate is built. A family whose difficulty is in
its loops is not in this batch.

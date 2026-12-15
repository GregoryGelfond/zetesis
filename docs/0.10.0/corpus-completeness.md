# Corpus completeness: a proposal for rule 10 of ruling 0018

Status: proposed to the owner on 2026-12-14; nothing here is decided. Readers
are assumed to know [ruling 0018](../rulings/0018-an-asp-corpus-in-kr-domains-form.md),
the [corpus runner](corpus-runner.md) and the [bench proposal](bench.md).

## 1. The question

Rule 10 of ruling 0018 is headed "Complete, and kept complete". The ruling
marks most of it open: the owner's cleanup of 2026-12-12 left its panels,
occurrences, `external` and `unresolved` workloads and qualified status "to be
revisited separately". This note proposes what the rule says instead.

## 2. What rule 10 was written for

The rule was drafted when the index was to be the one map from every published
measurement to a program. Each row of each recorded panel was an *occurrence*,
keyed by release record, panel and position. The index was to map occurrences
to ids, to mark a workload whose bytes were not in the tree `external` or
`unresolved`, and to block the 0.9.0 comparison baseline on an unresolved one.

## 3. What changed since

- The index is a registry only: ids, program paths, origins, aliases and
  retirements. It holds no digests, no panels and no run records.
- The corpus holds no program that is built at run time, so a generated cell
  of an old panel has no counterpart to map to.
- The old panels' families were written again as corpus problems under clear
  names, with new encodings, new instances and new sizes. A new program is not
  the workload an old row ran, and its time is not comparable with that row's.
- The bench takes fresh baselines on corpus ids. A report names the batch, the
  commit, each case's id and the SHA-256 of the bytes it read.
- The batch `comprehensive` lists every registered program, and a test holds
  it to the registry.

## 4. The state, measured

The 0.9.0 case record (`docs/book/reference/cpu-0.9.0-cases.json`) has 1,676
rows in 21 panels. A row is one measurement; the rows are 419 panel
positions, each measured four times (two modes, at one worker and at 14). An
occurrence in the sense of rule 10 is a position, so the record holds 419 of
them, beside the release's unscheduled entries, which this note did not count.

The positions name 365 cases, counted within each panel. A case name is
counted as known to the registry when it equals an id, a program path or an
alias of a live or retired entry, with or without its `.lp`:

| Panels | Case names | Known to the registry |
| --- | --- | --- |
| corpus95, public supplement, scalability21, Vaelii exact | 129 | 129 |
| typed65, root6, series22 | 49 | 20 |
| The other 14 | 187 | 0 |
| All | 365 | 149 |

The match is by name only. It does not say that a known program has the
bytes that ran, and it does not find a program that was written again under
another name. Of the 216 names that are not known, the families of these
panels are in the corpus as new problems: the horizon panel (the batch
`planning`), the two family-crossing panels and the five-crosser cases
(`bridge-crossing`), the Vaelii-shaped panel (the graph problems), and the
pigeonhole, Tseitin and parity cases of the remaining panels (the problems
`pigeonhole`, `tseitin`, `xor-chain` and `parity`). The generated cells of
`series22` and `typed65` and the arithmetic schedule panels were not examined
for this note.

Of those 216 names, 8 end the path of a file in the tag `v0.9.0`. The others
were inputs outside the repository, such as the supplied Vaelii artifacts,
or were built when the panel ran.

Under rule 10 as written, each of the 419 positions would need an occurrence
entry, and most would end as `external` or `unresolved`.

## 5. The proposal

Replace the open part of rule 10 with these six statements.

1. **One id for each program.** Every runnable program under `corpus/` has
   one id and every id names one program. `zetesis-corpus check` refuses
   otherwise. This is the rule as it stands.
2. **One batch holds every id.** Every live id is in the batch
   `comprehensive`. `check` refuses a registry and a batch that disagree.
   Today a test of the `zetesis-corpus` crate holds this; the refusal moves
   into `check`, so that the rule has one place.
3. **A batch names live ids only.** `check` refuses otherwise. As it stands.
4. **A record names what it ran.** A corpus run or a benchmark report made
   from 0.10.0 on names its batch, its commit, each case's id and the SHA-256
   of the bytes read. Nothing else identifies a workload.
5. **Published records are history.** A record published before 0.10.0 stays
   as published. The index does not map its positions. An old path or name
   resolves through `aliases` and `retired` where the registry has one. There
   is no occurrence table, no `external` or `unresolved` state and no
   qualified status.
6. **No old workload blocks the baseline.** The fresh baseline of
   [ruling 0009](../rulings/0009-performance-mandate.md) is taken on corpus
   ids through the bench. A 0.9.0 workload without a counterpart in the
   corpus is a sentence in the checkpoint report, not a state of the index.

## 6. What it costs

- A position of a 0.9.0 table can no longer be followed to a program by a
  tool. A reader follows it by hand: through an alias where the registry has
  one, or to a file of the tag `v0.9.0` where the tag holds it. For most of
  the 216 names above neither exists: the input was never in the repository,
  and it can be recovered only from the artifact it came from, if that is
  kept. Rule 10 as written would record that fact for each one; this
  proposal records it once, here.
- A comparison of 0.10.0 with a published 0.9.0 figure is not supported by
  the corpus. The bench runs the 0.9.0 binary on today's corpus when such a
  comparison is wanted, which compares like with like.

## 7. For the owner to decide

Ruled on 2026-12-15: the owner accepted the recommendation in each item.
Rule 10 of [ruling 0018](../rulings/0018-an-asp-corpus-in-kr-domains-form.md)
now states the six statements of section 5.

1. Whether the occurrence table, `external`, `unresolved` and qualified
   status are dropped (statements 5 and 6). Recommended: yes.
2. Whether `check` takes over the test of `comprehensive` (statement 2).
   Recommended: yes.
3. Whether the manual gets one table, written once by hand, that names for
   each 0.9.0 panel the corpus problem or batch that took its place, or says
   that none did. Recommended: yes, in the 0.10.0 release notes, when the
   generated cells and the arithmetic panels have been examined.

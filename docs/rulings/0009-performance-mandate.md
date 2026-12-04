# 0009 Performance mandate against clingo

**Status:** Confirmed with amendments. The goal and the statement that it binds all performance work are the
owner's. The measurement definition, the size classes and the milestone thresholds are confirmed, with the
amendments in the second Decision block: clingo 5.8.3 is the primary reference, clingo 6 is a second reference
on the identical-syntax set, and work is CPU first, then GPU, with the GPU target set against zetesis's own
CPU performance.

**Date:** 2026-12-04

## Decision

Card: none (typed)
Asked: none (typed)
Picked, 8:51 AM America/Chicago: "let's also pass to the zetesis agent that the mandate here is to not only close the gap with clingo on the cases where we lose, but to try to make zetesis win against clingo by as wide a margin as possible - 100x is a good target and we seem to do that on some cases, but I'd like to make the wins "massive" on every level"
Meaning: operationalization by Zetesis Architect, offered for the owner's confirmation: close every loss
against clingo, then win by the widest margin, with 100× as the target and wins massive at every level.
The measurement definition, size classes and milestone thresholds in this ruling are that
operationalization.

Card: "Confirm 0009's measurement, size classes and milestones?", 2026-12-04 10:47 AM America/Chicago
Asked: Confirm 0009's measurement, size classes and milestones? Options: "Confirm, and add clingo 6 as a second
reference" / "Confirm as written (clingo 5.8.2 only)" / "Walk me through it first"
Picked, typed (no option chosen): "clingo 6 can be a second reference but it's input language is different, so we should aim for clingo 5.8.3 in reality. We should target CPU first, then GPU with the GPU work being aimed at completely surpassing the CPU performance of zetesis (and therefore clingo as well). Does this make asense? When it comes to clingo 5.8.X vs. clingo 6 we can use both on those programs where the syntax is identical."
Meaning: operationalization by Zetesis Architect: the measurement, size classes and milestones are confirmed,
with three amendments. The primary reference is clingo 5.8.3, pinned exactly; the pin has not changed yet and
moves with this ruling's first action 2, the fresh baseline. clingo 6 is a second reference, pinned to an
exact version Forge records, and is used only on the identical-syntax set, whose membership is determined
mechanically and recorded in the corpus manifest. Scope is CPU first; the milestones apply to the CPU path;
GPU comes second and must surpass zetesis's own CPU performance on the same panels and metric (and therefore
clingo's), measured per size class, regardless of which GPU backend is used.

## Context

### What the repository measured

The only complete per-case comparison against clingo is the 0.9.0 release capture: **21 panels, 419 scheduled
positions, 414 workload identities**, zetesis 0.9.0 on CPU at one and fourteen workers against
single-threaded clingo. Sources:

- Summary and tables: [`docs/book/reference/cpu-0.9.0-release.md`](../book/reference/cpu-0.9.0-release.md)
  (score table `28–33`, comparable sums `40–45`, every panel `113–154`, selected cases `165–190`, unavailable
  cases `197–204`, accounting costs `246–264`).
- Every record: [`observations/cpu-0.9.0-release-cases.json`](../book/reference/observations/cpu-0.9.0-release-cases.json),
  one JSON line, so cases are cited below by `rows[].position_id` (panel, a zero-based index).
- **When and where.** Captured 2026-11-29 from 7:11 PM to 10:04 PM America/Chicago (`measurement.full_corpus_capture_window`,
  01:11–04:04 UTC on 2026-11-30), on the owner's macOS host (an Apple M4 Pro is recorded for the Metal
  qualification, `cpu-0.9.0-release.md:311`; the host's OS version is "not attested", `cpu-0.9.0-release.md:86`). One timing sample and one
  separate RSS sample per case, no warmup, a 24 GiB native memory allowance. These are **the owner's Mac, not
  the box**.
- The earlier development screen (`cpu-0.9.0.md`, 2026-11-25 and 26) states clingo 5.8.2 (`cpu-0.9.0.md:5`). The release
  record gives only the clingo executable's SHA-256 (`36b7424fe275f3070e1533bb1c1ed5be52a84a6fbeea8b5f773a8814b1ec61d1`,
  `cpu-0.9.0-release.md:94`), not a version string. Those figures stay as dated history under the version actually
  used ([0008](0008-preserve-0.9.0.md)).
- The repository's live pin today is still clingo 5.8.2 (`scripts/check.sh:108–109`). It has not moved to 5.8.3.
  Moving the pin is a Forge action that lands with this ruling's first action 2.
- **No fresh baseline was run for this ruling.** The per-case data above exists and is current for 0.9.0. A new
  run needs the out-of-tree panel inputs ([0002](0002-corpus-consolidation.md)) and would not fit the time
  available. Action 2 below makes a fresh, attested baseline against clingo 5.8.3, with the clingo 6
  identical-syntax subset, the first measurement action.

### The score, and what the data says beyond it

`cpu-0.9.0-release.md:28–33`, identities, 5% band (a win is under 95% of clingo's seconds, a loss over 105%):

| Zetesis workers | Wins | Within 5% | Losses | Unavailable | Total |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 263 | 11 | 114 | 26 | 414 |
| 14 | 265 | 12 | 111 | 26 | 414 |

Summed seconds over the 393 comparable positions: 307.76 zetesis against 243.30 clingo at one worker, 142.14
against 242.23 at fourteen (`40–45`). Sums hide the shape; the following are **derived by this ruling from
`rows[]`** (388 comparable identities, speedup `S = clingo seconds / zetesis seconds`) and are not stated in the
release record:

| Derived measure | 1 worker | 14 workers |
| --- | ---: | ---: |
| Geometric mean of `S` | 1.30 | 1.39 |
| Identities with `S >= 100` | 10 | 10 |
| Identities with `S >= 10` | 19 | 24 |
| Losses of 10× or more (`S <= 0.1`) | 13 | 6 |
| Losses of 2× or more (`S <= 0.5`) | 68 | 58 |
| Geometric mean of the zetesis/clingo RSS ratio | 2.11 (250 of 388 above 2×) | not computed |

- **The 100× wins are in one panel.** All ten identities at `S >= 100` are in `ar51-w14`, the largest `16-ar51-w14:007`
  (clingo 55.69 s, zetesis 0.009 s, 6161×). The mandate's "we do that on some cases" is true, and rare.
- **Most of the corpus is below a speedup that can be large.** 322 of the 388 comparable identities take clingo under
  50 ms. The fastest zetesis process in the record is 3.14 ms and the fastest clingo 5.88 ms, both mostly process
  startup (`optimal-pairs.lp` and `sum-gap-family.lp`, about 3.2 ms and 6.1 ms at fourteen workers, `cpu-0.9.0-release.md:297–303`). On those cases `S` cannot approach 100.
- **Where `S` can be large (clingo at least 1 s):** 21 identities at one worker, geometric mean `S` 18.7, eight at
  100× or more and five below 1; 20 at fourteen workers, geometric mean 41.6, eight at 100× or more, three below 1.

### The current losing cases

Source for every row: `observations/cpu-0.9.0-release-cases.json`, `rows[]` with the given `position_id`
(one-worker row; its fourteen-worker twin has `workers: 14`), captured 2026-11-29 on the owner's Mac. Times are
`n = 1`. Case names are the file's basenames; the recorded paths are machine-local and in some panels
(`guerin`, `horizon`, `reported-default-120s`, `reported-workloads`) point at files that are not in the repository.
The table lists the 37 of the 114 one-worker losses at 4× or worse; the rest are 1.1× to 4× and are summarized by
cluster below. Selected rows also appear in `cpu-0.9.0-release.md`: `five_crosser_light_mode_b_plan` at `167–168`
and `263–264`, `integrated.lp` at `173–174`, `sg1k`, `closure10k` and `agg10k` at `185–190`.

| Position id | Case | t1 zetesis / clingo s | t1 ratio | t14 ratio | RSS ratio (t1) |
|---|---|---:|---:|---:|---:|
| `18-guerin:000` | `guerin/bin-packing.lp` | 2.504 / 0.009 | 273.9× | 50.6× | 2.1× |
| `19-horizon:030` | `s_crossing-n11.lp` | 4.780 / 0.024 | 196.2× | 23.3× | 3.0× |
| `06-reported-workloads-w14:000` | `s_crossing.lp` | 4.806 / 0.028 | 174.7× | 21.5× | 3.0× |
| `19-horizon:031` | `s_crossing-n13.lp` | 52.426 / 0.330 | 158.9× | 18.0× | 3.2× |
| `19-horizon:034` | `s_crossing-n9.lp` | 0.495 / 0.018 | 27.0× | 6.3× | 2.7× |
| `15-series22-w14:011` | `chain-2000.lp` | 0.261 / 0.012 | 21.2× | 21.9× | 2.6× |
| `19-horizon:010` | `five_crosser_b-h7.lp` | 37.388 / 2.630 | 14.2× | 5.7× | 6.7× |
| `18-guerin:010` | `guerin/max-flow.lp` | 1.102 / 0.078 | 14.1× | 7.5× | 5.6× |
| `01-reported-default-120s:001` | `five_crosser_light_mode_b_plan.lp` | 34.757 / 2.580 | 13.5× | 6.1× | 6.5× |
| `19-horizon:018` | `integrated-h11.lp` | 10.410 / 0.890 | 11.7× | 2.7× | 5.8× |
| `19-horizon:021` | `integrated-h9.lp` | 10.244 / 0.878 | 11.7× | 2.1× | 5.8× |
| `21-vaelii-exact-11:008` | `cover60.lp` | 0.641 / 0.064 | 10.1× | 14.8× | 2.5× |
| `19-horizon:008` | `five_crosser_a-h7.lp` | 0.259 / 0.026 | 10.0× | 9.4× | 4.9× |
| `03-corpus95-w14:094` | `integrated.lp` | 8.576 / 0.864 | 9.9× | 1.9× | 6.0× |
| `01-reported-default-120s:000` | `five_crosser_light_mode_a_verify_v2.lp` | 0.257 / 0.026 | 9.9× | 9.1× | 5.0× |
| `19-horizon:011` | `five_crosser_b-h9.lp` | 80.352 / 9.300 | 8.6× | 6.4× | 4.4× |
| `19-horizon:019` | `integrated-h5.lp` | 0.468 / 0.056 | 8.3× | 4.3× | 4.8× |
| `15-series22-w14:010` | `chain-1000.lp` | 0.074 / 0.009 | 8.0× | 8.2× | 2.1× |
| `08-family-variants-w14:001` | `family_crossing_mode_a_observation.lp` | 0.108 / 0.014 | 7.8× | 7.1× | 3.7× |
| `19-horizon:020` | `integrated-h7.lp` | 2.335 / 0.335 | 7.0× | 2.2× | 5.8× |
| `12-typed65-w14:006` | `two_qbf.lp` | 0.070 / 0.011 | 6.5× | 4.4× | 2.7× |
| `19-horizon:009` | `five_crosser_b-h5.lp` | 6.341 / 1.036 | 6.1× | 2.5× | 5.4× |
| `19-horizon:033` | `s_crossing-n7.lp` | 0.095 / 0.017 | 5.7× | 3.6× | 2.6× |
| `19-horizon:040` | `vanilla_b-h5.lp` | 0.121 / 0.021 | 5.6× | 8.0× | 3.2× |
| `19-horizon:023` | `logistics-2p-h16.lp` | 0.154 / 0.030 | 5.1× | 5.4× | 2.7× |
| `07-arithmetic-schedule-w14:005` | `S3-h399-d80.lp` | 1.203 / 0.249 | 4.8× | 5.2× | 3.5× |
| `12-typed65-w14:004` | `two_qbf.lp` | 0.044 / 0.009 | 4.8× | 3.3× | 2.5× |
| `07-arithmetic-schedule-w14:002` | `S3-h100-d20.lp` | 0.089 / 0.020 | 4.5× | 4.8× | 3.2× |
| `19-horizon:041` | `vanilla_b-h7.lp` | 1.813 / 0.403 | 4.5× | 1.3× | 3.9× |
| `19-horizon:035` | `sokoban-2stone-h12.lp` | 0.061 / 0.014 | 4.3× | 1.6× | 2.5× |
| `19-horizon:012` | `gripper-4-h12.lp` | 1.462 / 0.344 | 4.2× | 3.5× | 2.9× |
| `04-public-supplement-w14:007` | `two_qbf.lp` | 0.046 / 0.011 | 4.2× | 3.0× | 2.6× |
| `12-typed65-w14:031` | `strategic_companies.lp` | 0.064 / 0.015 | 4.2× | 5.4× | 2.3× |
| `07-arithmetic-schedule-w14:003` | `S3-h99-d20.lp` | 0.077 / 0.018 | 4.2× | 4.1× | 2.6× |
| `12-typed65-w14:026` | `two_qbf_pigeonhole.lp` | 0.052 / 0.012 | 4.2× | 3.1× | 2.4× |
| `05-sigma-larger5-w14:003` | `pigeonhole7.lp` | 0.107 / 0.026 | 4.1× | 2.7× | 2.4× |
| `19-horizon:015` | `gripper-6-h12.lp` | 2.250 / 0.548 | 4.1× | 2.4× | 2.7× |

**Not comparable, and not wins.** 26 positions per worker count are unavailable (`cpu-0.9.0-release.md:197–204`).
Under this ruling the zetesis-side ones are losses of unknown size until measured:

| Position id | Case | What happened |
| --- | --- | --- |
| `19-horizon:016` | `gripper-6-h16.lp` | Zetesis timed out; clingo took 10.29 s |
| `19-horizon:017` | `gripper-6-h20.lp` | Zetesis timed out; clingo hit the output capture cap |
| `21-vaelii-exact-11:010` | `pigeonhole13.lp` | Both timed out |
| `19-horizon:004`, `19-horizon:027` | `blocks-4-h10.lp`, `planning-h20.lp` | Zetesis's answers exceeded the measurement normalizer's ceilings (clingo took 0.19 s and 0.89 s); neither agreement nor mismatch was established |
| 16 positions in `16-ar51-w14:008` to `:029` | `program.lp` | Clingo timed out, so zetesis has no comparison; it is not counted as a win |

Also: five positions hit capture caps for both solvers, and `guerin/knapsack` and `guerin/wolf-goat-cabbage` are
unscheduled because clingo timed out at 30 s historically (`cpu-0.9.0-release.md:205–226`).
The handoff's timeout list (`HANDOFF-CODEX.md:108–112`, 2026-11-20) is stale: in the release capture
`five_crosser_light_mode_b_plan` completes in 34.76 s and `integrated.lp` in 8.58 s at one worker.

**Other recorded gaps** (not in `rows[]`): fact-path memory and time per fact against clingo 5.8.2 at 16,000 to
64,000 facts: 11.7× to 28.8× marginal RSS and 2.5× to 9.6× time on `bare`, `fcmp`, `frange` and `wide`
(`docs/design/columnar-fact-relations.md:36–50`, a design note's table, last changed 2026-11-19, not a 0.9.0 case record;
the stages that address it are implemented with acceptance still pending, `21–27`). The 0.9.0 accounting repairs cost time
on `sg1k` (0.3209 s to 0.4422 s at one worker, `cpu-0.9.0-release.md:246`), `closure10k` and `agg10k`.

## Ruling

1. **The goal.** Close every loss against clingo, then win by the widest margin: 100× is the target, and the
   wins are to be "massive" at every level. The goal binds all performance work.
2. **Measurement (what a result means).** Tracked results are measured as 0.9.0's were, with these definitions:
   - **Subject.** Zetesis's CPU build, release profile (fat LTO, one codegen unit), Rust 1.97.1
     (`rust-toolchain.toml`), built `--no-default-features --features front` ([0000](0000-standing-rulings.md) O3), run
     through `solve` at `--threads 1` (**t1**) and at the host's core count (**tN**; N = 14 on the owner's Mac,
     recorded for any other host).
   - **Primary reference.** clingo 5.8.3, pinned exactly, single-threaded. Today `scripts/check.sh` still requires
     5.8.2 (`check.sh:108–109`); the pin moves to 5.8.3 with action 2 and is not treated as already changed. A run
     records `clingo --version` and the executable's SHA-256. Flags are those the harness uses: `--models=0 --outf=2`
     for clingo (`crates/zetesis-validation/src/corpus_comparison/runner.rs:107–108`; `selected/run.rs:249–250`),
     and for zetesis `--threads`, `--memory`, `--time-limit` and `--stats` where read (`runner.rs:222–239`). The
     0.9.0 capture and its figures stay as dated history under the version actually used
     ([0008](0008-preserve-0.9.0.md)).
   - **Second reference.** clingo 6, pinned to an exact version Forge records when the pin is introduced, used
     only on the identical-syntax set. A program is in that set if and only if both pinned clingos accept the
     unchanged text and produce the same answer-set verdicts (the same models or optimum, or the same UNSAT)
     under the corpus differential. Membership is recorded per program in the `validation/corpus` manifest of
     [0002](0002-corpus-consolidation.md) as the single source, for example a `references` field, and is
     regenerated by the checker, not chosen by hand. Programs outside the set compare against 5.8.3 only.
     Reports never mix the two references in one aggregate: each figure names its reference.
   - **Harness.** `zetesis-bench run` with the corpus manifest and panels of [0002](0002-corpus-consolidation.md);
     the case-comparison and qualification machinery of `zetesis-validation`. A time counts only after zetesis's
     answers qualify against clingo's complete family, including every optimum tie and cost
     (`docs/book/reference/benchmarking.md`, introduction).
   - **Time.** Wall seconds of a fresh process: spawn, solve, output and reap. Comparison hashing is excluded
     (the 0.9.0 `time_scope`). **Peak RSS** is a separate fresh sample (`RUSAGE_CHILDREN`, the 0.9.0 `rss_scope`).
   - **Samples.** A screen is one timing and one RSS sample per case, labelled as such (0.9.0's practice). A claim of a
     win, a loss or a regression uses three rounds, the median, and retains every round (as the 0.9.0 focused
     comparison did, `cpu-0.9.0-release.md:228–264`).
   - **Answers verified.** A case is *available* only when qualification, timing and memory all pass for both solvers.
     A capture-limit or normalization refusal is *unavailable*, never a win; the baseline run raises the measurement
     capacities (`--native-atoms`, `--native-value-nodes`) so the two normalization refusals above become comparable.
   - **Timeouts.** Each panel's process budget is recorded in the manifest. A zetesis timeout while clingo finishes is a
     **loss** and counts against the no-timeout gate ([0000](0000-standing-rulings.md) S2). A clingo timeout while
     zetesis finishes is a win bounded below by `budget / zetesis seconds`. Cases where either side timed out are
     excluded from geometric means and reported by name in their own table. Both timing out is unresolved and listed.
   - **Metrics, per case** `S_t = clingo seconds / zetesis seconds` at t1 and tN, and `R = zetesis RSS / clingo RSS`,
     always against one named reference. **Aggregates:** losses (outside the 5% band) and their tiers (any, 2× or
     worse, 10× or worse), wins by tier (2×, 10×, 100×), the geometric mean of `S` and of `R` per size class, and
     the unavailable list. A 5.8.3 table and a clingo 6 table are never added together or averaged as one figure.
   - **Size classes**, from the primary reference's time on the case, because `S` cannot be large where that
     clingo's whole run is startup: **L** at least 1 s; **M** from 50 ms to under 1 s; **S** under 50 ms. The
     0.9.0 class counts above are from that capture and are not restated against 5.8.3 until the fresh baseline.
3. **Targets**, to be tracked each release and on each performance change:

   | Milestone | Condition | 0.9.0 baseline (derived above) |
   | --- | --- | --- |
   | M1 | No loss of 10× or more, at t1 and tN | 13 at t1, 6 at tN |
   | M2 | No loss of 2× or more | 68 at t1, 58 at tN |
   | M3 | No loss outside the 5% band, and no timeout where clingo finishes | 114 at t1, 111 at tN; 3 native timeouts |
   | M4 | Class S: zetesis at or below clingo, no loss | 322 identities in the class |
   | M5 | Class M: `S >= 10` on every case | not computed |
   | M6 | Class L: `S >= 100` on every case at tN, and geometric mean `S >= 100` at t1 | geometric mean 18.7 at t1, 41.6 at tN; 8 of 21 at 100× |
   | M7 | Memory: `R` never above the 0.9.0 value by more than 25% on any case; geometric mean `R <= 1` as the goal | geometric mean 2.11 |

   Class S cannot reach 100×. Its target is to never lose and to sit at the startup floor. Wins are **not** bought with
   loss of correctness, the 0.9.0 resource limits, or timeouts elsewhere. These milestones apply to the CPU path,
   against the primary reference.
4. **Scope and order.** CPU first, then GPU. The milestones above are CPU milestones. GPU work comes second, and
   its target is to surpass zetesis's own CPU performance on the same panels and the same metric (and therefore
   clingo's), measured per size class. The goal is backend-neutral: it holds whatever GPU backend is used (see
   [0007](0007-macos-coverage.md#open-items), which records a related direction to explore). A size class where
   the GPU path cannot surpass the CPU path is a finding brought back to the owner, not quietly accepted. CPU
   timings are not GPU claims. Linux/Vulkan qualification of the present backend remains deferred
   (`cpu-0.9.0-release.md:312–314`) until GPU work begins.
5. **Plans.** Each cluster of losses below has a plan tied to its design notes and an accept criterion. A plan is
   a hypothesis. It is replaced when a measurement shows another root cause, and the record says so.

### Plans by cluster

Counts are one-worker losses from `rows[]`, 2026-11-29.

**C1. Search on long-horizon planning** (`horizon`: 25 of 35 comparable are losses; `reported-default-120s`,
`reported-workloads`, `corpus95` `integrated.lp`, `family-variants`). Worst: `s_crossing-n11` 196× and `-n13` 159× (the `reported-workloads` `s_crossing.lp` is 175×, with the same
decisions as `n11`); `five_crosser_b-h7` 14×. *Evidence in the rows:* `five_crosser_b-h7` takes 1,663 decisions and 1.15 × 10¹⁰ work units
(about 6.9 million per decision); `s_crossing-n13` 1.32 million decisions and 1.40 × 10¹⁰; `integrated-h11` 4,641
decisions and 2.43 × 10⁹; conflict learning attempted 768 and certified none in these runs. The handoff attributes
57% of planning time to `close_events` (`HANDOFF-CODEX.md:79`, owner's branch, 2026-11-20, not reproducible from
the tree) and records that learning "has not yet paid for itself" (`105–107`). Fourteen workers help (the same rows
fall to 2–23×) but do not close it, so the gap is at one worker ([0000](0000-standing-rulings.md) S1).
*Plan:* (a) attribute grounding, propagation and search per case from the retained statistics and a profile;
(b) make closure incremental: event-driven worklists with packed events and advisors
(`HANDOFF-CODEX.md:79`, `131`) inside the algebra layer; (c) only then reduced reasons and learning, under the O1
gate. Related notes: [region-worker-engagement](../design/region-worker-engagement.md). *Accept:* per case, t1 wall
at or below clingo's with answers qualified, no new timeout, t1 and tN receipts equal ([0000](0000-standing-rulings.md) O2),
and no regression elsewhere in the panel.

**C2. Grounding, preparation and per-fact cost** (`vaelii`: 14 of 15 losses at 1.3×–3.0×; `series22`: 8 of 20, worst
`chain-2000` 21×, `chain-1000` 8×; `arithmetic-schedule`: 4 of 6 at 3.6×–4.8×; `five_crosser_a-h7` and `mode_a_verify`
with 0 search decisions at 10×; `usaSP1` 2.2×). *Evidence:* these cases do almost no search (`S3-h399-d80` and
`five_crosser_a-h7` record 0 decisions) so the time is preparation. RSS is 2.6×–10× clingo's on the 10k-fact programs
(`dag10k-facts` 101 against 10 MiB, `arith10k` 103 against 11, `sg1k` 123 against 47). `chain-N` is super-linear for zetesis:
0.074 s at 1000 to 0.261 s at 2000 (3.5×, exponent about 1.8) while clingo goes 0.0092 s to 0.0123 s; the ratio grows
with N. *Plan:* finish the accepted designs rather than start new ones: [columnar fact relations](../design/columnar-fact-relations.md)
(Stage 2 combined acceptance and Stage 3a, status at `21–27`), the open parts of [fact path](../design/fact-path.md)
(one admission per door), [grounding without repeated work](../design/grounding-without-repeated-work.md) (shared local
join plans), [numeric argument domains](../design/numeric-argument-domains.md) and
[body-atom identity](../design/body-atom-identity.md); then recover the 0.9.0 accounting cost on `sg1k`, `closure10k`
and `agg10k`. Start with `chain-N` (a scale law with an in-tree reproducer). *Accept:* re-measure the per-fact table at
`columnar-fact-relations.md:38–45` with the note's own protocol (per-stage table `440–442`, acceptance `596–609`), time and RSS per fact falling at each
stage and the RSS ratio below 2× as the proposed target; `chain-2000` over `chain-1000` time ratio near 2 (linear);
each listed case at or below clingo's time.

**C3. Combinatorial search without learning** (`guerin/bin-packing` 274× at t1 and 51× at t14, `guerin/max-flow` 14×,
`cover60` 10× at t1 and 15× at t14, `pigeonhole7`/`8` 2.5×–4.1×; native timeouts `gripper-6-h16`, `gripper-6-h20`,
`pigeonhole13`). *Evidence:* `bin-packing` makes 462,968 decisions and visits 925,937 regions in 2.50 s with no
conflicts learned, where clingo needs 9 ms; `cover60` 511,860 decisions with none learned; `cover60` is slower at
t14 than at t1 (0.986 s against 0.641 s). The solver searches regions with propagation that does not prune enough.
*Plan:* stay inside the standing rules ([0000](0000-standing-rulings.md) S6, S7: no SAT/CDNL migration, no
encoding-specific shortcuts). Candidate generation may learn sound consequences of the program composed from the algebra
primitives and kept out of membership certificates (`AGENTS.md`, semantic foundation). Use size-specialized algebra
leaves with a Lean refinement proof before default-on. Compare decisions and conflicts with clingo's `--stats` on each
case first, to see whether the gap is propagation strength or search order. The Guerin inputs are not in the tree
([0002](0002-corpus-consolidation.md)), so they come first. *Accept:* `bin-packing`, `max-flow` and `cover60` at or below
clingo at t1; the three native timeouts gone; `cover60` no slower at t14 than at t1; the learning gate O1 met.

**C4. Fixed per-solve cost on small programs** (`typed65`: 26 of 65 losses, `two_qbf` 2×–6.5×, `strategic_companies` 3×–4× at its worst;
`public-supplement` 6 of 12; `sigma-larger5` 4 of 5, `pigeonhole7` 4.1×; `draw_poker` 3.2×). *Evidence:* these run 8–70 ms
(`draw_poker` 330 ms) with a few hundred decisions and 1–18 million work units (`public-supplement` `two_qbf`: 619
decisions, 15 regions, 46 ms against clingo's 10.7 ms) beside a 3.1 ms process floor. *Plan:* attribute the per-solve fixed cost
(formula admission, grounding, session start, residual setup) with the existing phase and stage timings
(`SolvePhase`, `StageTimings`) and cut it, without touching search. *Accept:* each case in class S or M at or below
clingo's time; the phase timings show the fixed cost.

**C5. Memory** (every cluster; geometric mean `R` 2.11; `five_crosser_b-h7` 1,349 MiB against 203, `five_crosser_b-h9`
1,654 against 374, `integrated.lp` 146 against 25, `usaSP1` 167 against 22). *Plan:* C2 covers fact-heavy
memory; for planning, measure retained region and learned-row storage per decision with the named storage receipts
(not RSS, per the 0.9.0 notes) and cut the largest consumers. *Accept:* M7, and the per-fact RSS ratio of C2.

**C6. Measurement gaps** (the 26 unavailable per worker, the two unscheduled Guerin contracts). *Plan:* the baseline run
([0002](0002-corpus-consolidation.md) inputs, raised normalization capacities, recorded `clingo --version`) makes the
two normalization refusals comparable, records zetesis's own result on the 16 `ar51` positions where clingo times out,
and keeps `knapsack` and `wolf-goat-cabbage` as unscheduled until a contract exists. *Accept:* no zetesis-side
unavailable case remains.

### Interaction with the standing rulings ([0000](0000-standing-rulings.md))

- **Amended by this ruling:** S4 ("beat or tie clingo ... a loss within 10× is acceptable while clear wins outnumber
  such losses"). 0000 proposes replacing it with a pointer to this ruling. Every one of the 114 one-worker losses in the 0.9.0
  record is now a gap, and the 10× tolerance is retired. S2 ("no timeouts") is amended to count a timeout as a loss and to make the
  no-timeout condition part of the default-on gate here. S9's method (one change at a time against a common base,
  answers verified) becomes the measurement section's sampling rule.
- **Bears on, unchanged:** S6 (no SAT/CDNL migration, no encoding-specific shortcuts) bounds how the target may be met,
  and a program-specific special case that makes one case fast without a general argument is out. S7 (size-specialized
  algebra with a Lean proof before default-on) is the sanctioned route to some of C3. S1 (win at one worker first,
  report t1 and tN) is the primary column here. O1 (a mode is not enabled unless it wins at t1 with no timeouts) is the
  gate for any learning work in C1 and C3. O2 (t1 and tN receipts agree) is an acceptance criterion for every
  parallel change. S8 (single-shot at the full horizon) names C1.

## Consequences

- A performance change is judged by this ruling's metrics, with its baseline, host, tool identities and named
  reference recorded. A claim without them is not a claim. Figures against clingo 6 are reported only for the
  identical-syntax set and are never mixed with 5.8.3 aggregates.
- The 0.9.0 loss counts remain dated history. Milestones are re-scored on the 5.8.3 baseline produced by action 2.
- GPU results are judged against zetesis CPU, per size class, only after the CPU path. A class that cannot beat
  CPU is brought back to the owner.
- Loss tiers and size classes replace the 10× tolerance. Closing 114 losses is a long program, not a release gate; M1 to M3
  are the ordered milestones.
- Out-of-tree panels must come into the corpus ([0002](0002-corpus-consolidation.md)) before their losses can be worked.
- A change may speed one class while worsening another. The per-class geometric means and the per-case regression rule
  (M7 and 0008's "no new loss") stop that from hiding.

## 0.9.0 compatibility

Not breaking, by construction. Performance work lands on `main` for post-0.9 releases and never touches the `v0.9.0`
tag or its artifacts ([0008](0008-preserve-0.9.0.md)). It must keep outputs byte-identical on the CPU corpus and add no
timeout, loss or storage refusal at the 0.9.0 resource limits. Where an optimization changes a public accounting
receipt (work or byte counters, which are part of the public contract; the 0.9.0 notes say they have changed under
unchanged limits), that is an API-visible change and follows 0008's staging, not a silent speedup.

## Implementation notes

First concrete actions for Forge, in order, each a scoped pull request:

1. **Make the panels reproducible.** [0002](0002-corpus-consolidation.md) Stage A: the corpus index with ids, and the
   Guerin, `horizon`, `reported-default` and `ar51` inputs in the tree (or `external` entries with hashes). *Accept:*
   every panel in `cpu-0.9.0-release-cases.json` can be selected by id from a checkout, and `corpus check` passes in
   `scripts/check.sh portable`.
2. **Metrics plus a fresh baseline against clingo 5.8.3, with the clingo 6 identical-syntax subset.** Extend
   `zetesis-bench compare` and the report to emit the metrics of Ruling 2 (size classes, loss tiers, geometric
   means of `S` and `R`, timeouts tally, unavailable list, each figure naming its reference) from saved runs.
   Move the live primary pin from 5.8.2 to 5.8.3 in `scripts/check.sh:108–109`, and in the other live
   requirement sites: CONTRIBUTING (`373`), `docs/book/reference/validation.md:88`,
   `crates/zetesis-clingo-support/src/lib.rs` (`VERSION`, `26`), and
   `crates/zetesis-validation/src/performance/scalability.rs:104`. Leave dated 0.9.0 records, fixture captures,
   and the vendored `validation/upstream/clingo-5.8.2/` tree as history.
   Pin clingo 6 to an exact version, recorded beside the 5.8.3 pin. Have the checker write identical-syntax
   membership into the [0002](0002-corpus-consolidation.md) corpus manifest (a `references` field, regenerated,
   not hand-edited). Then record a fresh baseline on the owner's Mac against 5.8.3, and against the pinned
   clingo 6 on the identical-syntax subset, with attested host, `clingo --version`, executable hashes, and
   raised normalization capacities, and add a Linux baseline from the box, labelled with its own hardware.
   *Accept:* feeding the 0.9.0 JSON still reproduces the 114 and 111 loss counts as dated history; the new
   5.8.3 baseline states every identity this ruling requires; every figure names its reference; no aggregate
   mixes the two references; programs outside the identical-syntax set have no clingo 6 comparison.
3. **`chain-N` scale law (C2).** Profile `series22` `chain-1000` and `chain-2000`, find the super-linear step and fix it.
   *Accept:* the `chain-2000` over `chain-1000` time ratio is near 2, both cases at or below clingo's time, outputs
   byte-identical, t1 and tN receipts equal, and no case in `series22` slower than its 0.9.0 value.
4. **Per-solve fixed cost on the small cases (C4).** Attribute and cut the fixed phases on the `typed65`, `public-supplement`
   and `sigma-larger5` losses. *Accept:* those cases at or below clingo's time or inside the 5% band; no regression
   in the oracle gate; phase timings recorded.
5. **Planning at one worker (C1), after 1 and 2.** Starting with `s_crossing-n11` and `five_crosser_b-h7`, attribute then
   make `close_events` incremental. *Accept:* t1 `S` at least 1 on the two cases with no new timeout; the O1 gate
   respected; receipts equal at t1 and tN; the other `horizon` cases do not slow.

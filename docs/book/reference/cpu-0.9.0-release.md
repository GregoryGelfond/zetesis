# 0.9.0 release accounting candidate: CPU comparison
<!-- A dated record: its commands keep the spellings of the binaries it records. -->

This record measures the **0.9.0 accounting candidate**, with **Full conflict
cores as the default** and **root-search experiments excluded**. It includes
all **21 panels, 419 scheduled positions and 414 workload identities** at one
and fourteen Zetesis workers, against single-threaded clingo. Five positions
repeat identities already present elsewhere. Two further historical contracts
remain unscheduled. This is a complete account of the selected corpus, not a
claim that all inputs passed or that every program is faster.

The [public case record](observations/cpu-0.9.0-release-cases.json) retains all
**838 position/worker records**, including every unavailable decision, aliases,
unscheduled contracts, source/tool hashes and per-case observations. It also
retains the separate three-round focused and explicit-Minimized readings.
The earlier [Used development comparison](cpu-0.9.0.md) and its
[case data](cpu-0.9.0-cases.json) remain historical evidence for
source `8021e2932`; they do not measure these later accounting repairs.

## Whole-corpus score

A win means Zetesis took less than 95% of clingo's seconds; a loss means more
than 105%; the inclusive middle is the **5% band**. These are descriptive
single-sample classifications, not statistical equivalence. A comparison is
available only when all six native/reference qualification, timing and memory
phases pass. An unavailable case is not silently counted as a loss or a win.

| Population | Zetesis workers | Wins | Within 5% | Losses | Unavailable | Total |
|---|---:|---:|---:|---:|---:|---:|
| Unique identities | 1 | 263 | 11 | 114 | 26 | 414 |
| Unique identities | 14 | 265 | 12 | 111 | 26 | 414 |
| Scheduled positions, including five repeats | 1 | 268 | 11 | 114 | 26 | 419 |
| Scheduled positions, including five repeats | 14 | 270 | 12 | 111 | 26 | 419 |

There are **393 comparable positions / 388 comparable identities** per worker
count. Deduplication retains the original corpus95 positions, never whichever
repeat happens to look better. The two unscheduled contracts are additional
to the 414 scheduled identities, not part of the unavailable count.

| Comparable population | Workers | Cases | Zetesis summed seconds | clingo summed seconds |
|---|---:|---:|---:|---:|
| positions | 1 | 393 | 307.758088 | 243.295957 |
| identities | 1 | 388 | 307.628094 | 242.794970 |
| positions | 14 | 393 | 142.140836 | 242.227826 |
| identities | 14 | 388 | 142.043087 | 241.725662 |

These sums describe the comparable subset only. They are neither the elapsed
campaign duration nor a complete-corpus total with missing cases filled in.

## Measurement contract and identities

The 42 full-corpus campaigns were captured **30 November 2026,
01:11:54–04:04:48 UTC** (29 November, 19:11:54–22:04:48 in America/Chicago).
This is the first-launch to last-completion envelope, including pauses, not
summed solver time. Exact timestamps and the event-ledger hash are retained
in the public JSON.

Each full-corpus case has **one timing sample and one separate peak-RSS sample**,
with zero warmups. Seconds cover fresh process spawn, capture and reap,
including native JSON/statistics and reference JSON; comparison hashing is
excluded. No cold-cache condition is claimed. RSS uses the separate helper's
child resource usage, excludes that helper, can include usage propagated by
waited descendants, and is neither simultaneous process-tree RSS nor device
memory. For a case with n=1, **median [max] repeats that one observation**.

The benchmark checks complete selected displays, symbol/model multiplicities,
final optimum ties and costs under each retained contract. Hidden reference interpretations are unavailable.
Within each campaign, successfully normalized native qualification, timing and
separate-memory observations are checked against that workload’s first accepted
native census, including full atoms, shown values, multiplicities and costs.
Each campaign here has one native profile; t1 and t14 are separate campaigns.
No additional cross-worker full-native-family comparison is claimed. The
reported grounding-receipt comparison below is separate. The requested worker
count is a cap, not proof that every worker executed useful work. Source
preparation honors the same host-thread cap: the coordinator participates with
at most one fewer pool worker than requested. At t1, grounding is serial and
spawns no source worker pool. Logical task partitioning and charged receipts
are independent of that worker count. Input-derived panel names ending
`w14` are retained identifiers even in the t1 capture.

The CPU build uses Rust 1.97.1, fat LTO and one codegen unit, without default
features. Automatic grounding/checking and the unchanged 24 GiB native memory
allowance are used. Per-panel process/cooperative deadlines are retained in the
JSON; no larger allowance or retry replaces a failed observation. The same
frozen clingo executable supplies the one-worker controls. The captured CPU
host's precise OS version is not attested in this compact record; current-host
inspection must not be substituted for retained measurement metadata.

| Identity | Digest or Git identity |
|---|---|
| Used ancestry | `fb6e087175e9302b3fcae26692fde3a6b8222d0f` (Git commit) |
| Frozen accounting source manifest | `38c4c14bd8ebd28a19b3dfeda96e94ee3fe16aa3aa32618c933b7582df3e2ce6` |
| Measured Zetesis CPU executable | `706665ba9f8166c8d47dfd7502b4b73fca9eb6fae219ed4dca13fb3bbadef298` |
| Measured clingo executable | `36b7424fe275f3070e1533bb1c1ed5be52a84a6fbeea8b5f773a8814b1ec61d1` |
| Retained benchmark executable | `0097f4dcb0bd778c576a34d4bbdb2446eacbbb6da378c3ff33c012d621a40fb4` |

The source manifest identifies Used plus the approved native work/control,
residual membership, source-emission/cache and scoped-Meter repairs. A later
documentation-only overlay does not claim to be a different measured binary.
The older benchmark executable reports version 0.8.0; its hash above identifies
the retained measurement tool, distinct from the measured Zetesis 0.9.0 binary.

## Every panel

Times below are **sums of the one-sample times for all-six-phase-pass positions
in that panel**. Memory is the **median [maximum] across those case RSS
observations**, not a median of repeated runs of one input. The comparable
column gives that distribution's case count; other positions remain in the
public record. Five repeated positions remain in this panel table.

| Panel | Workers | Comparable / scheduled | Zetesis total s | clingo total s | Zetesis RSS MiB, cases median [max] | clingo RSS MiB, cases median [max] |
|---|---:|---:|---:|---:|---:|---:|
| reported-default-120s | 1 | 2 / 2 | 35.013825 | 2.605759 | 713.30 [1374.33] | 111.07 [211.72] |
| reported-default-120s | 14 | 2 / 2 | 16.140753 | 2.636435 | 849.84 [1647.47] | 107.05 [203.67] |
| usa-plus-queens-w14 | 1 | 2 / 2 | 1.542818 | 2.107539 | 89.16 [167.33] | 18.14 [21.61] |
| usa-plus-queens-w14 | 14 | 2 / 2 | 1.063673 | 2.090274 | 194.55 [376.41] | 17.38 [20.36] |
| corpus95-w14 | 1 | 95 / 95 | 9.080661 | 1.889132 | 11.23 [146.25] | 5.45 [24.56] |
| corpus95-w14 | 14 | 95 / 95 | 2.183799 | 1.883531 | 11.41 [300.62] | 5.45 [24.67] |
| public-supplement-w14 | 1 | 12 / 12 | 1.318147 | 22.289393 | 12.86 [63.88] | 5.67 [190.61] |
| public-supplement-w14 | 14 | 12 / 12 | 1.165750 | 22.269528 | 15.27 [77.98] | 5.67 [166.22] |
| sigma-larger5-w14 | 1 | 5 / 5 | 0.541087 | 0.397102 | 21.92 [29.80] | 9.31 [13.23] |
| sigma-larger5-w14 | 14 | 5 / 5 | 0.394523 | 0.395547 | 61.97 [123.22] | 9.31 [12.23] |
| reported-workloads-w14 | 1 | 3 / 3 | 4.977900 | 1.986435 | 23.12 [32.98] | 7.64 [9.62] |
| reported-workloads-w14 | 14 | 3 / 3 | 0.760547 | 1.962136 | 33.25 [37.91] | 7.64 [8.95] |
| arithmetic-schedule-w14 | 1 | 6 / 6 | 2.801767 | 0.692025 | 26.23 [319.83] | 9.00 [67.09] |
| arithmetic-schedule-w14 | 14 | 6 / 6 | 2.748694 | 0.649153 | 26.41 [317.34] | 9.00 [61.05] |
| family-variants-w14 | 1 | 2 / 2 | 3.195783 | 11.014656 | 41.37 [55.75] | 14.34 [21.38] |
| family-variants-w14 | 14 | 2 / 2 | 0.581685 | 11.203222 | 43.91 [59.50] | 14.48 [21.64] |
| family-components-w14 | 1 | 2 / 2 | 0.041059 | 0.021385 | 17.74 [21.62] | 6.17 [6.78] |
| family-components-w14 | 14 | 2 / 2 | 0.039661 | 0.021452 | 18.05 [22.06] | 6.17 [6.78] |
| inner-heavy18-w14 | 1 | 18 / 18 | 0.313747 | 0.387753 | 13.62 [18.16] | 6.10 [7.69] |
| inner-heavy18-w14 | 14 | 18 / 18 | 0.245499 | 0.387390 | 13.72 [18.91] | 6.10 [7.16] |
| arithmetic-defaults-w14 | 1 | 8 / 8 | 0.089579 | 0.092683 | 10.59 [11.70] | 5.35 [5.56] |
| arithmetic-defaults-w14 | 14 | 8 / 8 | 0.087161 | 0.094605 | 11.23 [12.55] | 5.35 [5.56] |
| typed65-w14 | 1 | 65 / 65 | 0.871115 | 0.545418 | 11.12 [20.30] | 5.38 [7.66] |
| typed65-w14 | 14 | 65 / 65 | 0.826825 | 0.535040 | 11.14 [45.53] | 5.38 [7.66] |
| scalability21-w14 | 1 | 21 / 21 | 0.608548 | 0.727821 | 10.69 [16.66] | 5.58 [19.47] |
| scalability21-w14 | 14 | 21 / 21 | 0.478664 | 0.752991 | 11.84 [18.83] | 5.58 [21.42] |
| root6-w14 | 1 | 6 / 6 | 0.019310 | 0.036967 | 8.90 [9.84] | 4.95 [5.06] |
| root6-w14 | 14 | 6 / 6 | 0.019417 | 0.037102 | 9.16 [10.06] | 4.91 [5.02] |
| series22-w14 | 1 | 22 / 22 | 0.856410 | 0.877046 | 10.85 [29.12] | 5.43 [19.38] |
| series22-w14 | 14 | 22 / 22 | 0.711191 | 0.884448 | 11.70 [29.48] | 5.43 [19.38] |
| ar51-w14 | 1 | 35 / 51 | 0.308646 | 122.728463 | 11.20 [17.41] | 5.94 [27.72] |
| ar51-w14 | 14 | 35 / 51 | 0.263829 | 120.670367 | 11.50 [18.83] | 5.94 [27.22] |
| vaelii | 1 | 15 / 15 | 2.290635 | 7.105861 | 78.38 [125.31] | 10.48 [47.30] |
| vaelii | 14 | 15 / 15 | 1.829140 | 7.074327 | 78.78 [126.50] | 10.69 [47.30] |
| guerin | 1 | 28 / 29 | 6.526818 | 13.111219 | 10.47 [149.89] | 5.31 [53.98] |
| guerin | 14 | 28 / 29 | 2.386548 | 13.002712 | 10.60 [197.45] | 5.31 [55.36] |
| horizon | 1 | 35 / 43 | 217.670253 | 39.774901 | 18.58 [1654.19] | 6.97 [374.42] |
| horizon | 14 | 35 / 43 | 95.285874 | 40.341710 | 25.62 [1926.83] | 6.97 [321.69] |
| wgc-n7-repaired | 1 | 1 / 1 | 0.007731 | 0.007705 | 11.42 [11.42] | 5.52 [5.52] |
| wgc-n7-repaired | 14 | 1 / 1 | 0.006216 | 0.007736 | 12.27 [12.27] | 5.52 [5.52] |
| vaelii-exact-11 | 1 | 10 / 11 | 19.682248 | 14.896694 | 9.86 [23.84] | 5.11 [29.12] |
| vaelii-exact-11 | 14 | 10 / 11 | 14.921387 | 15.328122 | 9.93 [67.02] | 5.11 [28.12] |

## Concrete case pairs

These selected cases show both favorable and unfavorable results, including
planning, arithmetic, Poker, quantified programs and wide Mastermind. The
complete record is the JSON, not this illustration. Times and RSS here are
**n=1 per solver/case/worker**, not medians of repeated timings.

| Case (panel / index) | Workers | Zetesis s | clingo s | Zetesis RSS MiB, median [max], n=1 | clingo RSS MiB, median [max], n=1 |
|---|---:|---:|---:|---:|---:|
| five_crosser_light_mode_a_verify_v2.lp (reported-default-120s / 0) | 1 | 0.257044 | 0.025967 | 52.27 [52.27] | 10.42 [10.42] |
| five_crosser_light_mode_a_verify_v2.lp (reported-default-120s / 0) | 14 | 0.237226 | 0.026015 | 52.22 [52.22] | 10.42 [10.42] |
| five_crosser_light_mode_b_plan.lp (reported-default-120s / 1) | 1 | 34.756781 | 2.579792 | 1374.33 [1374.33] | 211.72 [211.72] |
| five_crosser_light_mode_b_plan.lp (reported-default-120s / 1) | 14 | 15.903526 | 2.610420 | 1647.47 [1647.47] | 203.67 [203.67] |
| usaSP1.lp (usa-plus-queens-w14 / 0) | 1 | 1.076603 | 0.491449 | 167.33 [167.33] | 21.61 [21.61] |
| usaSP1.lp (usa-plus-queens-w14 / 0) | 14 | 0.953137 | 0.488103 | 376.41 [376.41] | 20.36 [20.36] |
| queens-n12.lp (usa-plus-queens-w14 / 1) | 1 | 0.466215 | 1.616090 | 10.98 [10.98] | 14.67 [14.67] |
| queens-n12.lp (usa-plus-queens-w14 / 1) | 14 | 0.110536 | 1.602171 | 12.70 [12.70] | 14.39 [14.39] |
| integrated.lp (corpus95-w14 / 94) | 1 | 8.576282 | 0.863774 | 146.25 [146.25] | 24.56 [24.56] |
| integrated.lp (corpus95-w14 / 94) | 14 | 1.660171 | 0.874921 | 300.62 [300.62] | 24.67 [24.67] |
| draw_poker_tests.lp (public-supplement-w14 / 4) | 1 | 0.330485 | 0.104195 | 63.88 [63.88] | 28.44 [28.44] |
| draw_poker_tests.lp (public-supplement-w14 / 4) | 14 | 0.269645 | 0.101183 | 77.98 [77.98] | 28.44 [28.44] |
| two_qbf.lp (public-supplement-w14 / 7) | 1 | 0.045572 | 0.010745 | 17.77 [17.77] | 6.91 [6.91] |
| two_qbf.lp (public-supplement-w14 / 7) | 14 | 0.032139 | 0.010804 | 31.70 [31.70] | 6.91 [6.91] |
| two_qbf_tseitin.lp (public-supplement-w14 / 10) | 1 | 0.018388 | 0.009214 | 14.83 [14.83] | 6.20 [6.20] |
| two_qbf_tseitin.lp (public-supplement-w14 / 10) | 14 | 0.018422 | 0.009268 | 17.77 [17.77] | 6.20 [6.20] |
| mm-68-examples.lp (public-supplement-w14 / 11) | 1 | 0.865909 | 22.101901 | 30.28 [30.28] | 190.61 [190.61] |
| mm-68-examples.lp (public-supplement-w14 / 11) | 14 | 0.781501 | 22.084759 | 31.17 [31.17] | 166.22 [166.22] |
| einstein-riddle.lp (scalability21-w14 / 20) | 1 | 0.017073 | 0.034730 | 16.16 [16.16] | 19.47 [19.47] |
| einstein-riddle.lp (scalability21-w14 / 20) | 14 | 0.013955 | 0.037853 | 17.30 [17.30] | 19.47 [19.47] |
| sg1k.lp (vaelii / 11) | 1 | 0.455715 | 0.217122 | 123.00 [123.00] | 47.30 [47.30] |
| sg1k.lp (vaelii / 11) | 14 | 0.446805 | 0.210499 | 126.50 [126.50] | 47.30 [47.30] |
| closure10k.lp (vaelii / 4) | 1 | 0.235301 | 0.106572 | 123.77 [123.77] | 23.09 [23.09] |
| closure10k.lp (vaelii / 4) | 14 | 0.233417 | 0.106441 | 120.84 [120.84] | 23.09 [23.09] |
| agg10k.lp (vaelii / 0) | 1 | 0.305235 | 0.102930 | 125.31 [125.31] | 32.70 [32.70] |
| agg10k.lp (vaelii / 0) | 14 | 0.304750 | 0.102747 | 125.44 [125.44] | 32.86 [32.86] |

## Unavailable and unscheduled cases

The same **26 positions and phase decisions** are unavailable at both worker
counts. Their raw qualification outcomes were reviewed separately from timing:

| Qualification boundary | Cases at each worker count |
|---|---:|
| Reference timeout; native comparison unavailable | 16 |
| Both output captures exceeded their cap | 5 |
| Native answer normalization limit; reference passed | 2 |
| Native timeout; reference passed | 1 |
| Native timeout; reference output capture cap | 1 |
| Both timed out during qualification | 1 |

The two `invalid_report` labels in the canonical record are bounded answer
normalization refusals, not malformed solver JSON: `blocks-4-h10.lp` reported
29,838 exhausted models before the normalizer's ValueNodes ceiling 8,388,608
refused 8,388,610; `planning-h20.lp` reported 184,756 exhausted models before
its Atoms ceiling 4,194,304 refused 4,194,366. Both solver outputs exited zero,
but normalization stopped before the qualified family comparison. **Neither
agreement nor a mismatch was established for those cells.** Their native timing
and RSS remain unavailable. Other cells with reference-only measurements also
stay outside paired totals; the available reference values remain in the JSON.

`guerin/knapsack` and `guerin/wolf-goat-cabbage` are the **two unscheduled
contracts**: historical reference runs timed out at 30 seconds, leaving no
retained SAT/UNSAT contract. Their original source is preserved; no answer,
count, optimum or current timing is fabricated.

Reported grounding scope, work/outcomes and logical-byte receipts agree for
all **393 available t1/t14 position pairs**, representing 388 identities.
There are 26 gaps. `source_evaluation` is populated in 33 pairs and absent in
both workers in 360 pairs; matched absence does not mean zero work. Clock
fields are excluded. This is not a proof of exhaustive schedule determinism
or equality of search work across all executions.

## Matched accounting costs: three rounds

A separate **12-case focused comparison** uses three rounds at t1/t14 for six
frozen arms. All 180 campaigns and 432 case/arm/worker/round cells pass their
six phases. This section's seconds are **three-round medians** and its RSS is
**median [max], n=3**; it must not be pooled with the full-corpus n=1 screen.
Every focused case and all readings remain in the public JSON.

The combined repairs cost more time on **sg1k, closure10k and agg10k** at both
worker counts. In interpreting the arms, compare **emission + residual with
residual** to observe the incremental source-accounting change; it is not a
pure independent emission build. Native and residual compare against Used
base. The Meter-scope control here runs **Full**, so it observes shared
all-mode layout/build effects, not active Minimized deletion probes. Effects
from separate arms are not additive contributions to the combined time.

| Case | Workers | Used base s | Native repair s | Residual s | Emission + residual s | Meter scope, Full s | Combined s | clingo s |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| sg1k.lp | 1 | 0.320931 | 0.313175 | 0.324898 | 0.433357 | 0.317590 | 0.442228 | 0.210258 |
| sg1k.lp | 14 | 0.313539 | 0.313748 | 0.324823 | 0.437780 | 0.313664 | 0.436265 | 0.212534 |
| closure10k.lp | 1 | 0.195096 | 0.195455 | 0.197513 | 0.238091 | 0.195157 | 0.235762 | 0.109610 |
| closure10k.lp | 14 | 0.192151 | 0.196733 | 0.191739 | 0.235916 | 0.193304 | 0.232885 | 0.105127 |
| agg10k.lp | 1 | 0.261107 | 0.258433 | 0.269137 | 0.299582 | 0.261519 | 0.316893 | 0.107332 |
| agg10k.lp | 14 | 0.257293 | 0.260024 | 0.259898 | 0.302892 | 0.257551 | 0.301223 | 0.099809 |
| five_crosser_light_mode_b_plan.lp | 1 | 36.676291 | 36.786166 | 36.457232 | 33.646434 | 34.595414 | 33.841763 | 2.546830 |
| five_crosser_light_mode_b_plan.lp | 14 | 16.766410 | 15.637056 | 16.459907 | 16.753310 | 17.403593 | 17.636735 | 2.654204 |

| Case | Workers | Used base RSS MiB | Combined RSS MiB |
|---|---:|---:|---:|
| sg1k.lp | 1 | 120.94 [120.97] | 120.67 [120.72] |
| sg1k.lp | 14 | 121.38 [123.23] | 120.88 [123.95] |
| closure10k.lp | 1 | 121.17 [121.19] | 120.44 [122.56] |
| closure10k.lp | 14 | 121.45 [121.48] | 120.61 [120.73] |
| agg10k.lp | 1 | 124.22 [128.75] | 125.34 [125.45] |
| agg10k.lp | 14 | 124.48 [124.48] | 125.59 [125.62] |
| five_crosser_light_mode_b_plan.lp | 1 | 1351.81 [1366.30] | 1360.98 [1368.19] |
| five_crosser_light_mode_b_plan.lp | 14 | 1635.03 [1678.58] | 1640.14 [1663.02] |

The planner varies materially between rounds. Used base t1 is
35.005338, 36.676291, 40.310238 seconds; combined t1 is
33.841763, 41.301112, 33.343508 seconds. At t14, base is
15.353887, 16.766410, 17.885873 seconds and combined is
17.636735, 18.654571, 16.208139 seconds. Its lower combined t1 median is not
claimed as a stable speed gain; the combined t14 median is higher. These
repairs establish accounting behavior and carry measured costs, not a
universal performance improvement.

## Explicit Minimized controls

The separate seven-case Minimized selection has **18 campaigns / 126 cells**,
all six phases passing. Discovery is exercised in every arm/worker/round on
`sum-gap-family.lp`; statistics report one certified attempt and zero shrinks.
There is no dedicated public probe-call counter: zero shrinks does not show
whether deletion probes ran. **This is not a demonstrated nonzero
deletion-probe workload.** Library tests separately establish probe/shrink
behavior and exact settlement. Full remains the default.

Seconds below are medians of three readings; RSS is **median [max] MiB, n=3**.
The JSON retains every arm's timings, reference controls and RSS readings.

| Case | Workers | Used base s | Scoped-Meter s | Combined s | clingo s | Base RSS MiB | Combined RSS MiB |
|---|---:|---:|---:|---:|---:|---:|---:|
| hidden-exclusion.lp | 1 | 0.003225 | 0.003259 | 0.003205 | 0.006167 | 8.77 [8.81] | 8.80 [8.81] |
| hidden-exclusion.lp | 14 | 0.003231 | 0.003268 | 0.003261 | 0.006159 | 9.06 [9.14] | 9.03 [9.08] |
| hidden-positive-cycle.lp | 1 | 0.003174 | 0.003180 | 0.003161 | 0.006155 | 6.33 [6.33] | 6.27 [6.28] |
| hidden-positive-cycle.lp | 14 | 0.003169 | 0.003207 | 0.003197 | 0.006203 | 6.75 [6.77] | 6.66 [6.69] |
| hidden-inconsistent.lp | 1 | 0.003250 | 0.003231 | 0.003228 | 0.006225 | 6.69 [6.70] | 6.67 [6.70] |
| hidden-inconsistent.lp | 14 | 0.003248 | 0.003280 | 0.003242 | 0.006212 | 7.12 [7.16] | 7.06 [7.11] |
| optimal-pairs.lp | 1 | 0.003206 | 0.003201 | 0.003178 | 0.006153 | 9.75 [9.83] | 9.77 [9.81] |
| optimal-pairs.lp | 14 | 0.003190 | 0.003192 | 0.003201 | 0.006139 | 10.09 [10.09] | 9.91 [9.92] |
| optimal-priorities.lp | 1 | 0.003275 | 0.003252 | 0.003255 | 0.006190 | 9.69 [9.73] | 9.86 [9.89] |
| optimal-priorities.lp | 14 | 0.003237 | 0.003270 | 0.003237 | 0.006187 | 9.94 [9.95] | 9.97 [10.03] |
| optimal-single.lp | 1 | 0.003187 | 0.003174 | 0.003183 | 0.006161 | 9.41 [9.45] | 9.58 [9.62] |
| optimal-single.lp | 14 | 0.003198 | 0.003219 | 0.003194 | 0.006154 | 9.67 [9.69] | 9.73 [9.77] |
| sum-gap-family.lp | 1 | 0.003218 | 0.003226 | 0.003230 | 0.006187 | 9.64 [9.64] | 9.81 [9.83] |
| sum-gap-family.lp | 14 | 0.003204 | 0.003251 | 0.003208 | 0.006178 | 9.84 [9.88] | 9.78 [9.80] |

## Qualification and remaining scope

The frozen source passes the maintained macOS portable, coverage, oracle,
proof and book checks. Workspace all-feature coverage is **94.132743%**;
independent CPU solver/API/CLI coverage is **91.952473%**, each above its
unchanged 91% floor. Those coverage populations are not merged. Physical
Metal qualification passes **59 selected tests in 11 groups**, with an
Apple M4 Pro / Metal adapter recorded. **The CPU times above are not GPU
performance claims. Linux/Vulkan qualification is explicitly deferred, not
passed.**

Deterministic scheduling and the original Gripper scaling campaign,
relation-size join ordering, and exact attribution/reduction of the historical
sg1k RSS increase are deferred beyond 0.9.0 with their evidence retained.
They are not reported as completed. Full remains default, Used remains opt-in,
and root-search experiments remain excluded. See the
[historical development report](cpu-0.9.0.md) for the earlier Full/Used
comparison and the [source accounting contracts](../architecture/source-pipeline.md) for
accounting scope and exclusions.

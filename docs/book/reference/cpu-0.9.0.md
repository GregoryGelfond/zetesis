# Historical CPU screen of the 0.9.0 development base

<!-- A dated record: its commands keep the spellings of the binaries it records. -->

This record summarizes the November 25–26, 2026 full-corpus screen of the Used-core branch at `8021e2932`, using the default Full conflict-core mode and optional Used mode. Zetesis runs on the CPU with one or fourteen workers; clingo 5.8.2 uses one worker in the same commands. Complete enumeration and all optimal ties were requested. Every completed comparison passed its declared oracle contract. Censored and unscheduled cases remain visible below.

The screen contains **21 panels, 419 scheduled positions and 414 distinct workload identities**. Five repeated positions represent three identities. Two additional historical contracts were unscheduled, making 416 cataloged identities. This covers the entire prepared corpus, including the 95-case panel; it is not a result from that panel alone.

Each cell has **one timing sample and one separate peak-RSS sample**. Timings are seconds and totals are sums across cases. They are not repeated-run medians or statistical significance estimates. RSS median [maximum] summarizes the distribution across cases, each measured once. The separate three-round subset is labeled below.

The Used-base integration source is `fb6e08717`. Between the measured full-corpus executable and that base, `e14cdfd7c` removed an inert queue-hook call; the remaining differences are tests, lint-reason strings and documentation. The later inlining observation at `1401e88b6` maps to that Used base and covers a smaller population. The subsequent native-control and residual-accounting repairs are outside both source bindings. Neither record measures the repaired release candidate or replaces its source-specific qualification.

## Full-corpus timing score

A win means Zetesis took less than 0.95 times clingo's seconds; a loss means more than 1.05 times; otherwise the pair is within 5%. This descriptive band does not establish repeatability. Counts below use all 419 scheduled positions; missing timing pairs are censored, never counted as wins.

| Mode | Zetesis workers | Wins | Within 5% | Losses | Timing censored | Valid timing pairs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Full | 1 | 270 | 10 | 114 | 25 | 394 |
| Full | 14 | 265 | 17 | 111 | 26 | 393 |
| Used | 1 | 271 | 9 | 113 | 26 | 393 |
| Used | 14 | 267 | 12 | 114 | 26 | 393 |

The five duplicate positions are all wins in these samples. Counting each of the 414 identities only at its first scheduled occurrence gives:

| Mode | Workers | Wins | Within 5% | Losses | Timing censored |
| --- | ---: | ---: | ---: | ---: | ---: |
| Full | 1 | 265 | 10 | 114 | 25 |
| Full | 14 | 260 | 17 | 111 | 26 |
| Used | 1 | 266 | 9 | 113 | 26 |
| Used | 14 | 262 | 12 | 114 | 26 |

Do not compare the 419-position counts directly to older reports that used 414 deduplicated identities. Workload identity includes the workload contract; it does not simply mean a distinct source file.

On the **393 positions with valid timing in all four mode/worker combinations**, the totals are:

| Mode | Workers | Zetesis total seconds | In-command clingo total seconds |
| --- | ---: | ---: | ---: |
| Full | 1 | 326.269 | 251.110 |
| Full | 14 | 152.260 | 243.989 |
| Used | 1 | 348.484 | 253.938 |
| Used | 14 | 154.520 | 257.614 |

The one-worker Full arm also completed the timed gripper-6-h16 sample in 101.168 seconds against clingo's 11.376 seconds, while its separate memory run failed in the harness. Including that additional timing pair gives **427.437 versus 262.485 seconds over 394 positions**. It is retained in the scorecard but excluded from the common-393 timing and RSS tables. Its missing memory value is not replaced with zero.

The majority of scheduled positions were faster than clingo in this screen, while slower cases dominate the one-worker total. At fourteen workers Full's common-position total was lower than clingo's. These observations do not imply uniform wins. Restricting attention to pairs where either solver took at least 50 ms leaves Full with 38 wins and 60 losses at one worker, and 41 wins and 45 losses at fourteen workers; none of those pairs fell within 5%.

## Peak resident memory

All entries use the same 393 positions with paired memory samples. Values are MiB, median across cases [maximum across cases], not named-capacity receipts and not repeated-run medians.

| Mode | Workers | Zetesis RSS MiB | In-command clingo RSS MiB |
| --- | ---: | ---: | ---: |
| Full | 1 | 11.23 [1628.94] | 5.80 [451.16] |
| Full | 14 | 11.70 [1904.66] | 5.77 [359.78] |
| Used | 1 | 11.34 [1587.94] | 5.81 [328.91] |
| Used | 14 | 11.78 [1767.47] | 5.78 [307.33] |

## Every panel

The following table uses the same common-393 positions as the aggregate timing table. Each seconds entry is Zetesis Full / clingo; omitted timing positions remain in the scheduled count. All 419 positions, every mode/worker sample, phase decisions, individual seconds and peak-RSS values are in [the complete case data](cpu-0.9.0-cases.json). Null means unavailable, never zero.

| Panel | Scheduled | Common timed | One-worker seconds | Fourteen-worker seconds |
| --- | ---: | ---: | ---: | ---: |
| 01-reported-default-120s | 2 | 2 | 40.438 / 2.717 | 26.310 / 2.584 |
| 02-usa-plus-queens-w14 | 2 | 2 | 1.753 / 2.332 | 1.321 / 2.373 |
| 03-corpus95-w14 | 95 | 95 | 12.138 / 2.100 | 2.315 / 1.951 |
| 04-public-supplement-w14 | 12 | 12 | 1.489 / 25.710 | 1.182 / 22.751 |
| 05-sigma-larger5-w14 | 5 | 5 | 0.592 / 0.439 | 0.397 / 0.401 |
| 06-reported-workloads-w14 | 3 | 3 | 5.774 / 2.513 | 0.753 / 2.029 |
| 07-arithmetic-schedule-w14 | 6 | 6 | 3.126 / 0.876 | 2.768 / 0.628 |
| 08-family-variants-w14 | 2 | 2 | 4.411 / 12.711 | 0.641 / 11.407 |
| 09-family-components-w14 | 2 | 2 | 0.046 / 0.022 | 0.041 / 0.020 |
| 10-inner-heavy18-w14 | 18 | 18 | 0.347 / 0.431 | 0.253 / 0.387 |
| 11-arithmetic-defaults-w14 | 8 | 8 | 0.103 / 0.101 | 0.087 / 0.094 |
| 12-typed65-w14 | 65 | 65 | 0.994 / 0.599 | 0.849 / 0.520 |
| 13-scalability21-w14 | 21 | 21 | 0.705 / 0.822 | 0.476 / 0.756 |
| 14-root6-w14 | 6 | 6 | 0.023 / 0.050 | 0.019 / 0.037 |
| 15-series22-w14 | 22 | 22 | 0.822 / 1.011 | 0.551 / 0.921 |
| 16-ar51-w14 | 51 | 35 | 0.302 / 120.434 | 0.265 / 121.196 |
| 17-vaelii | 15 | 15 | 2.024 / 6.989 | 1.575 / 7.070 |
| 18-guerin | 29 | 28 | 6.505 / 13.161 | 2.400 / 13.135 |
| 19-horizon | 43 | 35 | 224.769 / 42.221 | 95.130 / 40.361 |
| 20-wgc-n7-repaired | 1 | 1 | 0.009 / 0.009 | 0.006 / 0.009 |
| 21-vaelii-exact-11 | 11 | 10 | 19.896 / 15.862 | 14.919 / 15.361 |

The five extra occurrences are: scalability21's n-queens variant-02, send-money and task-allocation variant-04 larger-mix, plus series22's send-money and the same task-allocation instance. Their first occurrences are in corpus95. The prepared additions include a repaired WGC n7 fixture; it is a separate contract from the historical unscheduled WGC case.

## Censoring and unscheduled contracts

For every mode/worker arm, 16 ar51 positions lacked a complete clingo reference, five positions hit capture ceilings, and two horizon positions exceeded harness decoder ceilings. These are qualification limits, not solver-unsatisfiability results. Three more positions timed out in each arm except Full at one worker, where two timed out and gripper-6-h16 supplied the successful timing but failed memory sample described above. Thus every arm has 393 positions with all required phases passing; the one-worker Full timing score has one additional valid pair.

The decoder ceilings concern 4,194,366 atoms against the 4,194,304 bound and 8,388,610 value nodes against the 8,388,608 bound. Capture and memory failures remain recorded as such. No deadline or other censored cell is imputed a winning or losing duration.

Two historical identities were not scheduled: `guerin/knapsack` and `guerin/wolf-goat-cabbage`. Their retained historical clingo runs timed out after 30 seconds, leaving no SAT/UNSAT contract to use. Their sources were preserved; the scorecard does not fabricate an optimum, count or completion for them. They are additional to the 419 scheduled positions, not part of its censoring column.

## Repeated subset and retained gains

A separate paired confirmation compared K, the earlier A–D candidate (`35debe6ce`) and the inlined/live-counter candidate (`8021e2932`), each Full and Used, in three rotated rounds. All 36 commands passed. It covered four selected one-worker cases and eight selected fourteen-worker cases, not the full corpus. Seven fourteen-worker commands began after the 600-second load-wait cap with load above 2; that limitation remains attached to this record.

These are genuine three-round medians for the Full arms; each clingo column comes from the same head-Full commands. The earlier candidate is not the released 0.8.0 baseline.

| Workers | Selected case | Earlier Full median s | Head Full median s | In-command clingo median s |
| --- | --- | ---: | ---: | ---: |
| 1 | vaelii-artifacts/cumulative/inputs/vaelii/naf10k.lp | 0.100712 | 0.100629 | 0.046985 |
| 1 | comparison-inputs/family-variants-w14/family_crossing_mode_a_observation.lp | 0.111037 | 0.107907 | 0.012364 |
| 1 | comparison-inputs/sigma-larger5-w14/parity24.lp | 0.075867 | 0.074314 | 0.046861 |
| 1 | vaelii-artifacts/learning/planning/horizon-variants/five_crosser_a-h7.lp | 0.252069 | 0.255178 | 0.021388 |
| 14 | comparison-inputs/family-variants-w14/family_crossing_mode_a_observation.lp | 0.112824 | 0.110947 | 0.013868 |
| 14 | vaelii-artifacts/cumulative/inputs/vaelii/queens12.lp | 0.148122 | 0.121222 | 6.476428 |
| 14 | vaelii-artifacts/cumulative/inputs/vaelii/sg1k.lp | 0.330736 | 0.324901 | 0.193176 |
| 14 | vaelii-artifacts/cumulative/inputs/vaelii/stratrec10k.lp | 0.150191 | 0.146491 | 0.065215 |
| 14 | vaelii-artifacts/cumulative/inputs/vaelii/dag10k-facts.lp | 0.120731 | 0.122011 | 0.068307 |
| 14 | comparison-inputs/usa-plus-queens-w14/queens-n12.lp | 0.127192 | 0.105838 | 1.757247 |
| 14 | examples/vaelii-exact/cover90.lp | 15.996230 | 13.944536 | 15.803419 |
| 14 | vaelii-artifacts/roadmap/guerin/instances/nqueens-n10.lp | 1.103663 | 0.948390 | 12.107749 |

This subset confirms useful gains such as nqueens-n10 and queens12 after the live-counter/inlining repairs, while retaining the slower cases. It does not establish the same gain across the complete corpus. The later Used-base forced-inlining observation is separately documented in the [observations reference](observations/README.md): 14 counted repository programs, three one-worker rounds, measured at `1401e88b6`; its accepted aggregate reduction and load-gate exception belong to that record. Do not splice its medians into the single-sample corpus table.

Used remains optional and Full remains the default. Used certified more cores in the recorded campaign, but there is no demonstrated general repayment of its capture cost. Planning work can vary between runs of the same executable because small-region admission depends on elapsed time. The cross-date corpus comparison against earlier candidate arms was a screen; the in-command clingo control itself shifted. No blanket final-tip improvement over 0.8.0 follows from these tables.

## Reproduction and evidence identity

Host context retained with this source identifies an **Apple M4 Pro on macOS**: the contemporaneous `hardware-metal-06` qualification at `8021e2932` names that adapter, and the Used-core ledger records the same machine. The corpus captures do not separately attest the model or retain an exact macOS release/build. That limitation is preserved here; neither the operating-system version nor other hardware details are filled from the current host. These CPU results do not measure Metal execution. This historical screen establishes no Linux/Vulkan result or Metal qualification for later accounting repairs.

The full-corpus record is `corpus-03`, captured November 25–26, 2026: 84 commands, 21 panels × two modes × two worker counts. Native CPU build: Rust/Cargo 1.97.1, fat LTO, one codegen unit, no default features, native SHA-256 `35a0302871107ed9c46b672be4e4808364f79b839e3f31c29f5f1b329ca0a7af`. The source is `8021e293205a11e100c32cd9e282dc41e09f8e4c`; the executable's still-0.8.0 version string is not source identity. clingo 5.8.2 SHA-256 is `36b7424fe275f3070e1533bb1c1ed5be52a84a6fbeea8b5f773a8814b1ec61d1`; zetesis-bench SHA-256 is `0097f4dcb0bd778c576a34d4bbdb2446eacbbb6da378c3ff33c012d621a40fb4`.

Commands used CPU, auto grounder/oracle, one or fourteen native workers, one clingo worker, zero warmups, one timing repetition, one memory run, and a 24 GiB named-capacity allowance. Used explicitly requested its mode and 1 MiB event allowance; Full omitted those flags. The finite plan preserves per-panel timeout and capture limits. AC and low-load launch checks were recorded. The prepared workload-plan SHA-256 is `5e237d4e27a2300bec6199472dbbfa06210779cc5e7d812fea04bb3806101ae5`; input-seal file SHA-256 is `5752166aa56061b022937da2ecdd64b7e6312a76646f73d7c3e435febbfd7a0c`.

The published case appendix is a compact derivation of retained report cells, preserving all 1,676 scheduled arm/worker records. It is not the raw process captures, all answer models or a self-contained input archive. Declared displayed-family agreement for `#show` programs does not independently establish hidden-atom identity. Separate full-native reconstruction and maintained oracle evidence retain their own scopes. Nothing here is a new measurement, GPU qualification, or claim that all cataloged inputs completed.

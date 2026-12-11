# Code survey at 0e2888fc: macOS addendum

This addendum repeats two of the [survey](survey-0012.md)'s measurements on
macOS and records the ones the survey's review asked for. The dryer and udeps runs read
the source at `0e2888fc689474799bf32d4a052b5100801feb8c`, in a clean detached
checkout. Host: Apple M4 Pro, macOS 27.2 (Darwin 27.2.0), arm64.
Linux was not run for this addendum.

## Dryer pairs at 0.82 and 0.80

Dryer 0.1.0, git `ad371d460854b937039410d2c3889a4da94a753a`, Python 3.12.16,
tree-sitter 0.27.0, tree-sitter-language-pack 1.29.0: the survey's versions.
With tree-sitter-language-pack 2.x, dryer stops at import on every file
(`cannot import name 'download'`), so the pack version is part of the tool's
identity. Each crate was a separate run, as in the survey:

```sh
dryer --root <scratch>/<threshold>/<crate> \
  --min-lines 10 --threshold <threshold> --format edn \
  crates/<crate>
```

Every run exited 0. The 0.82 runs took 90 s in all
(2026-12-10T23:07:00Z to 23:08:30Z), the 0.80 runs 86 s.

| Threshold | Pairs |
| --- | ---: |
| 0.82 | 323 |
| 0.80 | 398 |

At 0.82 the pairs, their spans and their scores to two places equal the
survey's 323 rows exactly, so the survey's dryer result holds on macOS.

At 0.80 the 323 pairs recur and 75 are new. By the survey's rule, a pair
with a tests-module file on both sides is a fixture; 32 new pairs are
fixtures, and 43 are open. The open pairs by crate: `zetesis-themelios` 16,
`zetesis-validation` 7, `zetesis-cli` 6, `zetesis-core` 6,
`zetesis-ferraris` 4, `zetesis-stable` 2, `zetesis-telemetry` 1,
`zetesis-wgpu` 1.

The survey's 68 AMBIGUOUS pairs and these 43 open pairs, 111 in all, are
not classified here. They are classified at the start of the 0.10.0 cleanup
work package, where each verdict decides a keep or a merge.

| Score | Class | Left | Right |
| --- | --- | --- | --- |
| 0.82 | fixture | `crates/zetesis-core/src/catalog/constructor/tests.rs:91-104` | `crates/zetesis-core/src/catalog/constructor/tests.rs:239-248` |
| 0.82 | fixture | `crates/zetesis-ferraris/src/regions/circular/tests.rs:103-114` | `crates/zetesis-ferraris/src/regions/circular/tests.rs:161-173` |
| 0.82 | fixture | `crates/zetesis-ferraris/src/theory/extremum_tests.rs:213-234` | `crates/zetesis-ferraris/src/theory/extremum_tests.rs:236-257` |
| 0.82 | fixture | `crates/zetesis-solve/src/model_construction/tests.rs:74-96` | `crates/zetesis-solve/src/model_construction/tests.rs:98-120` |
| 0.82 | fixture | `crates/zetesis-themelios/src/formula_support/expression_keys/tests.rs:140-156` | `crates/zetesis-themelios/src/formula_support/expression_keys/tests.rs:212-223` |
| 0.82 | open | `crates/zetesis-cli/src/driver.rs:475-498` | `crates/zetesis-cli/src/driver.rs:678-701` |
| 0.82 | open | `crates/zetesis-cli/src/driver.rs:567-590` | `crates/zetesis-cli/src/driver.rs:678-701` |
| 0.82 | open | `crates/zetesis-cli/src/options.rs:426-439` | `crates/zetesis-cli/src/options.rs:441-463` |
| 0.82 | open | `crates/zetesis-core/src/catalog/registry.rs:123-138` | `crates/zetesis-core/src/catalog/storage.rs:156-177` |
| 0.82 | open | `crates/zetesis-core/src/catalog/registry.rs:123-138` | `crates/zetesis-core/src/model.rs:516-535` |
| 0.82 | open | `crates/zetesis-core/src/catalog/storage.rs:156-177` | `crates/zetesis-core/src/relation.rs:143-166` |
| 0.82 | open | `crates/zetesis-ferraris/src/regions.rs:649-664` | `crates/zetesis-ferraris/src/regions.rs:741-751` |
| 0.82 | open | `crates/zetesis-themelios/src/formula_support/components.rs:540-549` | `crates/zetesis-themelios/src/formula_support/components/patterns.rs:267-276` |
| 0.82 | open | `crates/zetesis-themelios/src/formula_support/row_blocks/witness_rows.rs:435-457` | `crates/zetesis-themelios/src/formula_support/row_blocks/witness_rows.rs:619-643` |
| 0.81 | fixture | `crates/zetesis-cli/src/output/tests.rs:26-49` | `crates/zetesis-cli/src/output/tests.rs:51-108` |
| 0.81 | fixture | `crates/zetesis-core/src/catalog/constructor/tests.rs:205-220` | `crates/zetesis-core/src/catalog/constructor/tests.rs:222-237` |
| 0.81 | fixture | `crates/zetesis-core/src/catalog/terms/tests.rs:343-368` | `crates/zetesis-core/src/catalog/terms/tests.rs:513-533` |
| 0.81 | fixture | `crates/zetesis-ferraris/src/regions/circular/tests.rs:60-71` | `crates/zetesis-ferraris/src/regions/circular/tests.rs:189-206` |
| 0.81 | fixture | `crates/zetesis-ferraris/src/regions/founded/local/tests.rs:342-353` | `crates/zetesis-ferraris/src/regions/founded/local/tests.rs:355-373` |
| 0.81 | fixture | `crates/zetesis-stable/src/ferraris/certified/tests.rs:58-76` | `crates/zetesis-stable/src/ferraris/certified/tests.rs:78-93` |
| 0.81 | fixture | `crates/zetesis-themelios/src/formula_support/certain/tests.rs:539-551` | `crates/zetesis-themelios/src/formula_support/certain/tests.rs:553-564` |
| 0.81 | fixture | `crates/zetesis-themelios/src/formula_support/expression_keys/tests.rs:212-223` | `crates/zetesis-themelios/src/formula_support/expression_keys/tests.rs:238-257` |
| 0.81 | fixture | `crates/zetesis-themelios/src/formula_support/expression_keys/tests.rs:94-112` | `crates/zetesis-themelios/src/formula_support/expression_keys/tests.rs:212-223` |
| 0.81 | fixture | `crates/zetesis-themelios/src/formula_support/local_plans/tests.rs:69-121` | `crates/zetesis-themelios/src/formula_support/local_plans/tests.rs:214-255` |
| 0.81 | fixture | `crates/zetesis-themelios/src/formula_support/range_selection/tests.rs:161-173` | `crates/zetesis-themelios/src/formula_support/range_selection/tests.rs:255-265` |
| 0.81 | fixture | `crates/zetesis-themelios/src/parsed_source/tests.rs:26-44` | `crates/zetesis-themelios/src/parsed_source/tests.rs:46-62` |
| 0.81 | fixture | `crates/zetesis-themelios/src/scalar_arithmetic/expression_tests.rs:141-159` | `crates/zetesis-themelios/src/scalar_arithmetic/expression_tests.rs:178-198` |
| 0.81 | fixture | `crates/zetesis-validation/src/curated/tests.rs:268-278` | `crates/zetesis-validation/src/curated/tests.rs:280-290` |
| 0.81 | fixture | `crates/zetesis-validation/src/curated/tests.rs:268-278` | `crates/zetesis-validation/src/curated/tests.rs:304-314` |
| 0.81 | fixture | `crates/zetesis-validation/src/curated/tests.rs:280-290` | `crates/zetesis-validation/src/curated/tests.rs:292-302` |
| 0.81 | fixture | `crates/zetesis-validation/src/curated/tests.rs:292-302` | `crates/zetesis-validation/src/curated/tests.rs:304-314` |
| 0.81 | fixture | `crates/zetesis-wgpu/src/tight/update/tests.rs:814-834` | `crates/zetesis-wgpu/src/tight/update/tests.rs:884-909` |
| 0.81 | open | `crates/zetesis-cli/src/output.rs:628-639` | `crates/zetesis-cli/src/output.rs:641-654` |
| 0.81 | open | `crates/zetesis-cli/src/output.rs:641-654` | `crates/zetesis-cli/src/output.rs:970-993` |
| 0.81 | open | `crates/zetesis-cli/src/output/arithmetic.rs:70-80` | `crates/zetesis-cli/src/output/handovers.rs:9-18` |
| 0.81 | open | `crates/zetesis-core/src/catalog/registry.rs:421-439` | `crates/zetesis-core/src/catalog/registry.rs:985-998` |
| 0.81 | open | `crates/zetesis-core/src/catalog/registry.rs:441-452` | `crates/zetesis-core/src/catalog/registry.rs:999-1010` |
| 0.81 | open | `crates/zetesis-ferraris/src/regions/arithmetic/cardinality_runtime.rs:51-81` | `crates/zetesis-ferraris/src/regions/arithmetic/parity/runtime.rs:49-75` |
| 0.81 | open | `crates/zetesis-ferraris/src/regions/ledger/row.rs:183-211` | `crates/zetesis-ferraris/src/regions/ledger/row.rs:213-240` |
| 0.81 | open | `crates/zetesis-stable/src/ferraris/region_proposals.rs:344-369` | `crates/zetesis-stable/src/ferraris/regions.rs:898-920` |
| 0.81 | open | `crates/zetesis-themelios/src/fact_expansion.rs:149-161` | `crates/zetesis-themelios/src/fact_expansion.rs:163-175` |
| 0.81 | open | `crates/zetesis-themelios/src/formula_analysis.rs:257-270` | `crates/zetesis-themelios/src/formula_weak.rs:106-116` |
| 0.81 | open | `crates/zetesis-themelios/src/formula_factor/testing.rs:47-64` | `crates/zetesis-themelios/src/formula_ground/producer/testing.rs:77-98` |
| 0.81 | open | `crates/zetesis-themelios/src/formula_ground/cache.rs:48-62` | `crates/zetesis-themelios/src/formula_support/buffer.rs:12-25` |
| 0.81 | open | `crates/zetesis-themelios/src/formula_source_activity/model_query.rs:154-169` | `crates/zetesis-themelios/src/formula_terminal/partition/workspace.rs:91-106` |
| 0.81 | open | `crates/zetesis-themelios/src/formula_support/components.rs:378-387` | `crates/zetesis-themelios/src/formula_support/components/patterns.rs:164-177` |
| 0.81 | open | `crates/zetesis-themelios/src/formula_support/computation/atoms.rs:56-76` | `crates/zetesis-themelios/src/formula_support/computation/atoms.rs:221-238` |
| 0.81 | open | `crates/zetesis-themelios/src/formula_support/computation/atoms.rs:86-104` | `crates/zetesis-themelios/src/formula_support/computation/atoms.rs:221-238` |
| 0.81 | open | `crates/zetesis-themelios/src/formula_support/evaluation.rs:49-66` | `crates/zetesis-themelios/src/formula_support/evaluation.rs:68-85` |
| 0.81 | open | `crates/zetesis-themelios/src/grounding_observer.rs:98-107` | `crates/zetesis-themelios/src/grounding_observer.rs:109-122` |
| 0.81 | open | `crates/zetesis-validation/src/performance/capture.rs:17-30` | `crates/zetesis-validation/src/performance/capture.rs:42-55` |
| 0.80 | fixture | `crates/zetesis-cli/src/failure/tests.rs:195-207` | `crates/zetesis-cli/src/failure/tests.rs:224-235` |
| 0.80 | fixture | `crates/zetesis-core/src/template/catalog/selection/tests.rs:119-133` | `crates/zetesis-core/src/template/catalog/selection/tests.rs:185-196` |
| 0.80 | fixture | `crates/zetesis-ferraris/src/regions/reason_hooks/tests.rs:179-199` | `crates/zetesis-ferraris/src/regions/reason_hooks/tests.rs:201-221` |
| 0.80 | fixture | `crates/zetesis-stable/src/ferraris/region_proposals/tests.rs:712-730` | `crates/zetesis-stable/src/ferraris/region_proposals/tests.rs:781-796` |
| 0.80 | fixture | `crates/zetesis-themelios/src/formula_ground/arithmetic/certified/tests.rs:120-138` | `crates/zetesis-themelios/src/formula_ground/arithmetic/certified/tests.rs:414-427` |
| 0.80 | fixture | `crates/zetesis-themelios/src/formula_source_activity/parallel/tests.rs:230-244` | `crates/zetesis-themelios/src/formula_source_activity/parallel/tests.rs:372-387` |
| 0.80 | fixture | `crates/zetesis-themelios/src/formula_support/expression_keys/tests.rs:201-210` | `crates/zetesis-themelios/src/formula_support/expression_keys/tests.rs:238-257` |
| 0.80 | fixture | `crates/zetesis-themelios/src/formula_support/relations/append/assigned/tests.rs:13-37` | `crates/zetesis-themelios/src/formula_support/relations/append/assigned/tests.rs:68-91` |
| 0.80 | fixture | `crates/zetesis-wgpu/src/formula_graph/tests.rs:664-673` | `crates/zetesis-wgpu/src/formula_graph/tests.rs:675-684` |
| 0.80 | open | `crates/zetesis-core/src/atom_lookup/selected.rs:80-104` | `crates/zetesis-core/src/catalog/terms.rs:73-83` |
| 0.80 | open | `crates/zetesis-ferraris/src/aggregate.rs:233-262` | `crates/zetesis-ferraris/src/tight.rs:122-136` |
| 0.80 | open | `crates/zetesis-stable/src/ferraris/batch.rs:248-260` | `crates/zetesis-stable/src/ferraris/regions.rs:255-265` |
| 0.80 | open | `crates/zetesis-telemetry/src/lib.rs:32-41` | `crates/zetesis-telemetry/src/lib.rs:76-87` |
| 0.80 | open | `crates/zetesis-themelios/src/formula_factor/testing.rs:70-84` | `crates/zetesis-themelios/src/formula_ground/producer/testing.rs:104-119` |
| 0.80 | open | `crates/zetesis-themelios/src/formula_hybrid/consequences/partition_tests.rs:22-33` | `crates/zetesis-themelios/src/formula_support/accounting.rs:376-386` |
| 0.80 | open | `crates/zetesis-themelios/src/formula_support/relations/append/assigned.rs:189-221` | `crates/zetesis-themelios/src/formula_support/relations/append/assigned.rs:485-512` |
| 0.80 | open | `crates/zetesis-themelios/src/grounding_observer/profile.rs:44-56` | `crates/zetesis-themelios/src/grounding_observer/profile.rs:102-115` |
| 0.80 | open | `crates/zetesis-validation/src/backend_check/record.rs:43-58` | `crates/zetesis-validation/src/performance/config.rs:106-116` |
| 0.80 | open | `crates/zetesis-validation/src/backend_check/record.rs:43-58` | `crates/zetesis-validation/src/performance/families.rs:112-132` |
| 0.80 | open | `crates/zetesis-validation/src/backend_check/record.rs:43-58` | `crates/zetesis-validation/src/performance/matrix/record.rs:60-83` |
| 0.80 | open | `crates/zetesis-validation/src/performance/config.rs:106-116` | `crates/zetesis-validation/src/performance/families.rs:112-132` |
| 0.80 | open | `crates/zetesis-validation/src/performance/config.rs:106-116` | `crates/zetesis-validation/src/performance/matrix/record.rs:60-83` |
| 0.80 | open | `crates/zetesis-validation/src/performance/families.rs:112-132` | `crates/zetesis-validation/src/performance/matrix/record.rs:60-83` |
| 0.80 | open | `crates/zetesis-wgpu/src/adapter.rs:22-33` | `crates/zetesis-wgpu/src/adapter.rs:56-66` |

## Unused dependencies

cargo-udeps 0.1.61, with the toolchain named explicitly:
`nightly-2026-12-04` (rustc 1.102.0-nightly, commit `5989b83b`, LLVM 23.1.7),
the survey's nightly.

```sh
CARGO_TARGET_DIR=<scratch>/target-udeps \
  cargo +nightly-2026-12-04 udeps --locked --workspace \
  --all-targets --all-features
```

It exited 1 after a 14 s build (2026-12-10T23:06:08Z to 23:06:22Z), with the
survey's one finding and no other:

```text
unused dependencies:
`zetesis-wgpu v0.9.0 (crates/zetesis-wgpu)`
└─── dev-dependencies
     └─── "zetesis-test-support"
```

The checkout path in the first line is shortened here. Stderr has 552
lines; its `warning` and `error` lines, counted with `sort | uniq -c`, equal
the survey's 16 distinct lines with the same counts.

## Full check, target size and CRAP

These measurements read the WP-00 head, `41ee08cbc`, not `0e2888fc`. That
head changes no crate source, `Cargo.toml` or `Cargo.lock` relative to the
0.10.0 integration head `678f57353`. `scripts/check.sh full` ran in split
form, with `cargo clean` between proofs and coverage:

| Step | Exit | Seconds | `target/` after (GiB) |
| --- | ---: | ---: | ---: |
| portable | 0 | 699 | 19.3 |
| book | 0 | 32 | 21.0 |
| oracle | 0 | 117 | (rerun alone) |
| proofs | 0 | 37 | 21.0 |
| `cargo clean` | 0 | 5 | 0 |
| coverage | 0 | 1434 | 15.8 |
| compatibility report | 0 | 170 | (before coverage) |

These are sizes at points of a split run, not the size an uninterrupted
`check.sh full` leaves. The cleaning before coverage removes the portable and
book artifacts, so no figure here is that size, and none can serve as the
macOS denominator for ruling 0012 §8's per-pull-request comparison. That
figure is not yet measured on this host.

The 0.10.0 work on this Mac holds `target/` under 20 GiB as a host-local
limit; ruling 0012 sets no fixed cap. The book step took `target/` to
21.0 GiB, over that local limit, so a run here needs another `cargo clean`
between portable and book to stay under it.

Coverage, with cargo-llvm-cov 0.8.7:

| Population | Regions | Functions | Lines |
| --- | ---: | ---: | ---: |
| workspace | 89.64% | 89.97% | 92.42% |
| CPU-only solver, API and CLI | 89.13% | 93.27% | 91.94% |

CRAP: crapper 0.1.0 (`fdd0c013`) over an LCOV export of the workspace
population, with the coverage gate's ignore pattern. crapper scores any file
absent from the LCOV as 0 percent covered, so it was given the LCOV's own 909
files. Of 11,894 functions, 198 score above 30:

| Crate | Functions over 30 |
| --- | ---: |
| `zetesis_ferraris` | 54 |
| `zetesis_themelios` | 54 |
| `zetesis_wgpu` | 28 |
| `zetesis_cli` | 15 |
| `zetesis_validation` | 9 |
| `zetesis_algebra` | 8 |
| `zetesis_core` | 8 |
| `zetesis_solve` | 8 |
| `zetesis_domain` | 4 |
| `zetesis_bench` | 2 |
| `zetesis_engine` | 2 |
| `zetesis_maintenance` | 2 |
| `zetesis_objective` | 2 |
| `zetesis_stable` | 2 |

About 30 of the 198 are GPU device functions, at 0 percent in this CPU
population; their scores wait for device coverage. The 198 functions are
classified with the dryer pairs at the start of the cleanup work package.

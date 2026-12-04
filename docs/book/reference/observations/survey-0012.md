# Code survey at 0e2888fc

<!-- A dated record: its commands keep the spellings of the binaries it records. -->

This file is the observation required by ruling 0012, Ruling 3. It records
what the named commands printed. It does not choose a cleanup.

The measured source is `0e2888fc689474799bf32d4a052b5100801feb8c`.
The host for every command below, unless a section names another, is
`cursor`, Linux 6.12.115+, x86_64, Ubuntu 24.04.5 LTS.

## Dryer pairs

Dryer 0.1.0, git `ad371d460854b937039410d2c3889a4da94a753a`,
Python 3.12.3, tree-sitter 0.27.0, tree-sitter-language-pack 1.29.0.
The script is `/home/ubuntu/survey-tools/dryer/dryer`.
Each crate was a separate run, because a whole-tree run had previously
stopped at the 15-minute limit. The command, with `<crate>` the directory
name under `crates/`, was:

```sh
/home/ubuntu/survey-tools/dryer/dryer \
  --root /tmp/dryer-0012/roots/<crate> \
  --min-lines 10 --threshold 0.82 --format edn \
  /agent/repos/zetesis/crates/<crate>
```

`--min-lines 10` keeps a form only when its span is at least 10 lines, so
both sides of a reported pair have at least 10 lines. The threshold is
dryer's default, 0.82. Every run exited 0. The source SHA above is the
checkout those runs read. Started 2026-12-04T19:47:04Z, finished
2026-12-04T19:49:23Z.

| Crate | Exit | Seconds | Pairs |
| --- | ---: | ---: | ---: |
| `zetesis` | 0 | 1 | 0 |
| `zetesis-algebra` | 0 | 2 | 10 |
| `zetesis-backend` | 0 | 0 | 1 |
| `zetesis-bench` | 0 | 0 | 0 |
| `zetesis-cli` | 0 | 1 | 10 |
| `zetesis-clingo-support` | 0 | 0 | 0 |
| `zetesis-core` | 0 | 9 | 20 |
| `zetesis-domain` | 0 | 0 | 1 |
| `zetesis-engine` | 0 | 1 | 0 |
| `zetesis-ferraris` | 0 | 30 | 45 |
| `zetesis-maintenance` | 0 | 0 | 1 |
| `zetesis-objective` | 0 | 1 | 1 |
| `zetesis-presentation` | 0 | 0 | 0 |
| `zetesis-reference-support` | 0 | 0 | 1 |
| `zetesis-solve` | 0 | 3 | 10 |
| `zetesis-stable` | 0 | 4 | 12 |
| `zetesis-telemetry` | 0 | 0 | 1 |
| `zetesis-test-support` | 0 | 0 | 0 |
| `zetesis-themelios` | 0 | 120 | 156 |
| `zetesis-theory-support` | 0 | 0 | 0 |
| `zetesis-validation` | 0 | 4 | 40 |
| `zetesis-wgpu` | 0 | 2 | 14 |

Pairs at 10 lines or more: 323.
Class counts: mechanism 60, fixture 180,
argued parallel 15, AMBIGUOUS 68.
A tests-module file (`tests.rs` or `*_tests.rs`) on both sides is a fixture:
dryer skips `mod tests` inside a file and does not skip a tests module whose
`mod tests` declaration sits in the parent. Other classes name what the two
spans do. AMBIGUOUS is a pair this survey does not classify; Zetesis Architect
classifies those.

| Score | Class | Left | Right | Reason |
| ---: | --- | --- | --- | --- |
| 1.00 | AMBIGUOUS | `crates/zetesis-algebra/src/operators/template.rs:202-216` (15) | `crates/zetesis-algebra/src/operators/template.rs:281-290` (10) | with_remainder records a remainder-zero test and with_abs records an absolute-value test, so the shared check-slots-then-push shape does not identify one operation. |
| 1.00 | AMBIGUOUS | `crates/zetesis-algebra/src/operators/template.rs:218-237` (20) | `crates/zetesis-algebra/src/operators/template.rs:239-258` (20) | with_quotient records an integer-quotient test and with_plus records an addition test, so the shared three-slot builder shape does not identify one operation. |
| 1.00 | AMBIGUOUS | `crates/zetesis-algebra/src/operators/template.rs:218-237` (20) | `crates/zetesis-algebra/src/operators/template.rs:260-279` (20) | with_quotient records a quotient test and with_times records a product test, so the shared three-slot builder shape does not identify one operation. |
| 1.00 | AMBIGUOUS | `crates/zetesis-algebra/src/operators/template.rs:239-258` (20) | `crates/zetesis-algebra/src/operators/template.rs:260-279` (20) | with_plus records an addition test and with_times records a product test, so the shared three-slot builder shape does not identify one operation. |
| 0.92 | mechanism | `crates/zetesis-algebra/src/cancellation.rs:388-413` (26) | `crates/zetesis-algebra/src/cancellation.rs:415-441` (27) | Both perform a checked addition of a recorded total and an increment against a ceiling through check_sum_as, differing by width (u128 versus usize) and error type (MeterWorkError versus MeterCountError). |
| 0.92 | mechanism | `crates/zetesis-algebra/src/cancellation.rs:388-413` (26) | `crates/zetesis-algebra/src/cancellation.rs:443-472` (30) | Both perform a u128 checked addition of a recorded total and an increment against a ceiling through check_sum_as, differing by error type (MeterWorkError versus MeterWideCountError). |
| 0.92 | mechanism | `crates/zetesis-algebra/src/cancellation.rs:415-441` (27) | `crates/zetesis-algebra/src/cancellation.rs:443-472` (30) | Both perform a checked addition of a named-count total and an increment against a ceiling through check_sum_as, differing by width (usize versus u128) and error type (MeterCountError versus MeterWideCountError). |
| 0.87 | AMBIGUOUS | `crates/zetesis-algebra/src/walk/frontier.rs:483-510` (28) | `crates/zetesis-algebra/src/walk/frontier.rs:512-537` (26) | requeue and requeue_oldest share the reservation prefix, but one pushes the region at the back of the deque and the other at the front, which is a different placement. |
| 0.85 | fixture | `crates/zetesis-algebra/src/cancellation/slot/tests.rs:19-28` (10) | `crates/zetesis-algebra/src/cancellation/slot/tests.rs:30-39` (10) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.84 | fixture | `crates/zetesis-algebra/src/operators/tests.rs:221-244` (24) | `crates/zetesis-algebra/src/operators/tests.rs:246-268` (23) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.86 | fixture | `crates/zetesis-backend/src/tests.rs:220-231` (12) | `crates/zetesis-backend/src/tests.rs:233-243` (11) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.88 | mechanism | `crates/zetesis-cli/src/driver.rs:649-676` (28) | `crates/zetesis-cli/src/driver.rs:703-730` (28) | Both run the view-session pipeline of start, phase recorder, admit, optional count stop, progress statistics, and finalize, differing by admitting a source string versus a source bundle. |
| 0.87 | mechanism | `crates/zetesis-cli/src/driver.rs:475-498` (24) | `crates/zetesis-cli/src/driver.rs:567-590` (24) | Both wrap a solve diagnostics sink and run the writer path with default execution resources, differing by a source string versus a source bundle. |
| 0.87 | AMBIGUOUS | `crates/zetesis-cli/src/output/arithmetic.rs:6-37` (32) | `crates/zetesis-cli/src/output/arithmetic.rs:39-68` (30) | parity and cardinality print different JSON fields for ParityStatistics and CardinalityStatistics, so the shared printer shape is not one operation. |
| 0.86 | mechanism | `crates/zetesis-cli/src/driver.rs:500-517` (18) | `crates/zetesis-cli/src/driver.rs:592-609` (18) | Both construct a builtin renderer and delegate to the renderer path, differing by a source string versus a source bundle. |
| 0.86 | mechanism | `crates/zetesis-cli/src/driver.rs:611-647` (37) | `crates/zetesis-cli/src/driver.rs:678-701` (24) | Both wrap a solve diagnostics sink and run the renderer path with default execution resources, differing by a source string versus a source bundle. |
| 0.85 | AMBIGUOUS | `crates/zetesis-cli/src/output.rs:916-931` (16) | `crates/zetesis-cli/src/output.rs:1117-1132` (16) | constraint_refutation_statistics prints constraint-refutation counts and frontier_statistics prints region-frontier capacities, so the shared null-or-object printer shape is not one operation. |
| 0.85 | fixture | `crates/zetesis-cli/src/stage_timing/tests.rs:33-49` (17) | `crates/zetesis-cli/src/stage_timing/tests.rs:51-61` (11) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.84 | AMBIGUOUS | `crates/zetesis-cli/src/output.rs:641-654` (14) | `crates/zetesis-cli/src/output.rs:1117-1132` (16) | model_construction_statistics prints model-construction counters and frontier_statistics prints region-frontier capacities, so the shared printer shape is not one operation. |
| 0.84 | AMBIGUOUS | `crates/zetesis-cli/src/output/arithmetic.rs:70-80` (11) | `crates/zetesis-cli/src/output/handovers.rs:89-103` (15) | phases prints PreparationWork phase counters and start_totals prints ResidualReasonSearch totals, so the shared field-printer shape is not one operation. |
| 0.83 | fixture | `crates/zetesis-cli/src/output/tests.rs:12-24` (13) | `crates/zetesis-cli/src/output/tests.rs:110-143` (34) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | AMBIGUOUS | `crates/zetesis-core/examples/atom_interning.rs:335-352` (18) | `crates/zetesis-core/examples/atom_lookup.rs:342-359` (18) | The atom_interning and atom_lookup example mains share --check parsing and a CSV loop, but they write different headers and run different workloads, and neither is a test. |
| 1.00 | fixture | `crates/zetesis-core/src/argument_unification/tests.rs:23-40` (18) | `crates/zetesis-core/src/argument_unification/tests.rs:42-59` (18) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | mechanism | `crates/zetesis-core/src/relation.rs:574-584` (11) | `crates/zetesis-core/src/table/accounting.rs:224-234` (11) | Both return a limit error when an observed amount exceeds a ceiling, differing by error type (relation Failure versus table Cause) and the resource enum. |
| 1.00 | AMBIGUOUS | `crates/zetesis-core/src/retention.rs:58-73` (16) | `crates/zetesis-core/src/retention.rs:75-90` (16) | admit and replace both call prepare, but one passes false to add an entry and the other passes true to replace the retained family. |
| 0.95 | mechanism | `crates/zetesis-core/src/template.rs:46-58` (13) | `crates/zetesis-core/src/value.rs:206-221` (16) | Both arity-check a predicate application and store the predicate with its argument vector, differing by type (Term pattern versus Value atom). |
| 0.90 | AMBIGUOUS | `crates/zetesis-core/src/relation/catalog.rs:108-119` (12) | `crates/zetesis-core/src/relation/catalog.rs:121-136` (16) | Catalog::new and Catalog::interned both call with_ids, but one passes false for dense equality ids and the other passes true to use vocabulary term identities. |
| 0.89 | fixture | `crates/zetesis-core/src/catalog/storage/derived/tests.rs:49-66` (18) | `crates/zetesis-core/src/catalog/storage/derived/tests.rs:68-84` (17) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.87 | AMBIGUOUS | `crates/zetesis-core/src/catalog/storage/budget.rs:95-112` (18) | `crates/zetesis-core/src/catalog/storage/budget.rs:123-138` (16) | reserve_rows and reserve share the budgeted try_reserve_exact tail, but one sizes the target with chain_capacity and the other with target_capacity. |
| 0.87 | argued parallel | `crates/zetesis-core/src/catalog/registry.rs:123-138` (16) | `crates/zetesis-core/src/value.rs:287-296` (10) | Both are Display::fmt, which the language requires once per type, on registry Failure and ConstructionError. |
| 0.86 | AMBIGUOUS | `crates/zetesis-core/src/template/catalog/components.rs:144-167` (24) | `crates/zetesis-core/src/template/catalog/components.rs:169-192` (24) | append_pattern_with and append_filter_with share the metadata begin/complete transaction, but one appends a pattern and the other a filter. |
| 0.85 | AMBIGUOUS | `crates/zetesis-core/src/catalog/storage/assigned.rs:24-58` (35) | `crates/zetesis-core/src/catalog/storage/lookup.rs:146-176` (31) | construct_assigned_with interns a gathered node and find_constructed_with looks one up after an extra budget.check, so the shared slot walk is not one operation. |
| 0.84 | fixture | `crates/zetesis-core/src/catalog/constructor/tests.rs:106-119` (14) | `crates/zetesis-core/src/catalog/constructor/tests.rs:205-220` (16) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.84 | fixture | `crates/zetesis-core/src/catalog/registry/terms/prepared/tests.rs:209-246` (38) | `crates/zetesis-core/src/catalog/registry/terms/prepared/tests.rs:482-520` (39) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.84 | mechanism | `crates/zetesis-core/src/catalog/registry.rs:327-339` (13) | `crates/zetesis-core/src/catalog/registry.rs:801-813` (13) | Both forward a key query to Lookup::find, differing by owner: AtomRegistry calls self.find and AtomAppender calls self.lookup().find. |
| 0.83 | fixture | `crates/zetesis-core/src/relation/tests.rs:611-627` (17) | `crates/zetesis-core/src/relation/tests.rs:629-645` (17) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.83 | AMBIGUOUS | `crates/zetesis-core/src/catalog/storage/control.rs:108-123` (16) | `crates/zetesis-core/src/catalog/storage/control.rs:125-142` (18) | Work::reserve and Work::reserve_rows share the step and overflow prefix, but one calls budget::reserve and the other budget::reserve_rows, which use different growth rules. |
| 0.83 | argued parallel | `crates/zetesis-core/src/model.rs:516-535` (20) | `crates/zetesis-core/src/value.rs:287-296` (10) | Both are Display::fmt, which the language requires once per type, on ModelError and ConstructionError. |
| 0.83 | argued parallel | `crates/zetesis-core/src/catalog/storage.rs:156-177` (22) | `crates/zetesis-core/src/value.rs:287-296` (10) | Both are Display::fmt, which the language requires once per type, on catalog Fault and ConstructionError. |
| 0.82 | mechanism | `crates/zetesis-core/src/catalog/registry.rs:310-325` (16) | `crates/zetesis-core/src/catalog/registry.rs:815-830` (16) | Both forward a signed-atom query to Lookup::find, differing by owner: AtomRegistry calls self.find and AtomAppender calls self.lookup().find. |
| 0.82 | argued parallel | `crates/zetesis-core/src/catalog/storage.rs:156-177` (22) | `crates/zetesis-core/src/model.rs:516-535` (20) | Both are Display::fmt, which the language requires once per type, on catalog Fault and ModelError. |
| 0.87 | fixture | `crates/zetesis-domain/src/numeric/integer/tests.rs:306-331` (26) | `crates/zetesis-domain/src/numeric/integer/tests.rs:333-355` (23) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | mechanism | `crates/zetesis-ferraris/src/positive.rs:202-213` (12) | `crates/zetesis-ferraris/src/stratified.rs:194-205` (12) | Both return the result of the type's accounted compilation. |
| 1.00 | mechanism | `crates/zetesis-ferraris/src/positive.rs:308-318` (11) | `crates/zetesis-ferraris/src/stratified.rs:290-300` (11) | Both charge one meter unit and map a stop or work limit into the plan's work error. |
| 1.00 | mechanism | `crates/zetesis-ferraris/src/positive.rs:320-335` (16) | `crates/zetesis-ferraris/src/stratified.rs:302-317` (16) | Both admit one dependency through Meter::check_count and map a count limit or overflow into the plan error. |
| 1.00 | mechanism | `crates/zetesis-ferraris/src/positive.rs:347-356` (10) | `crates/zetesis-ferraris/src/stratified.rs:329-338` (10) | Both poll the meter and reserve a vector under the byte ceiling. |
| 1.00 | fixture | `crates/zetesis-ferraris/src/positive/tests.rs:487-498` (12) | `crates/zetesis-ferraris/src/stratified/tests.rs:485-496` (12) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | mechanism | `crates/zetesis-ferraris/src/regions.rs:683-692` (10) | `crates/zetesis-ferraris/src/regions.rs:711-720` (10) | Both checked-add the attempts, certified, declined, and shrunk counters, returning None on overflow. |
| 1.00 | AMBIGUOUS | `crates/zetesis-ferraris/src/regions/thresholds/connectives.rs:154-166` (13) | `crates/zetesis-ferraris/src/regions/thresholds/connectives.rs:168-180` (13) | rows_at_with returns the row ids at a cone-node anchor and chains_with returns the chain ids at a native-row anchor, so the shared find_with is two lookups. |
| 1.00 | fixture | `crates/zetesis-ferraris/src/tight/evaluate/update_tests.rs:153-162` (10) | `crates/zetesis-ferraris/src/tight/evaluate/weighted_update_tests.rs:11-20` (10) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.96 | mechanism | `crates/zetesis-ferraris/src/regions.rs:2319-2339` (21) | `crates/zetesis-ferraris/src/regions.rs:2374-2390` (17) | Both seed a class ledger by preparing the owner, marking matches dirty, seeding from the store, refunding work, and returning the charged attempt. |
| 0.96 | mechanism | `crates/zetesis-ferraris/src/regions.rs:2341-2360` (20) | `crates/zetesis-ferraris/src/regions.rs:2392-2407` (16) | Both deliver a class ledger by preparing the owner, delivering to the store, refunding work, and returning the charged attempt. |
| 0.95 | fixture | `crates/zetesis-ferraris/src/extremum_cut/tests.rs:56-74` (19) | `crates/zetesis-ferraris/src/extremum_cut/tests.rs:76-94` (19) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.94 | fixture | `crates/zetesis-ferraris/src/regions/thresholds/capacity/tests.rs:110-128` (19) | `crates/zetesis-ferraris/src/regions/thresholds/capacity/tests.rs:130-149` (20) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.94 | AMBIGUOUS | `crates/zetesis-ferraris/src/regions/arithmetic/cardinality_source.rs:348-399` (52) | `crates/zetesis-ferraris/src/regions/arithmetic/cardinality_source.rs:433-464` (32) | asserted_threshold classifies a threshold through one or two False consequents as Lower, Upper, or Lower, while constraint_threshold classifies a threshold or one negation as Upper or Lower. |
| 0.93 | fixture | `crates/zetesis-ferraris/src/regions/founded/local/tests.rs:355-373` (19) | `crates/zetesis-ferraris/src/regions/founded/local/tests.rs:375-394` (20) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.90 | mechanism | `crates/zetesis-ferraris/src/positive.rs:202-213` (12) | `crates/zetesis-ferraris/src/tight/compile.rs:27-53` (27) | Both return the result of the type's accounted compilation. |
| 0.90 | mechanism | `crates/zetesis-ferraris/src/stratified.rs:194-205` (12) | `crates/zetesis-ferraris/src/tight/compile.rs:27-53` (27) | Both return the result of the type's accounted compilation. |
| 0.90 | fixture | `crates/zetesis-ferraris/src/regions/arithmetic/frozen/tests.rs:1351-1379` (29) | `crates/zetesis-ferraris/src/regions/arithmetic/frozen/tests.rs:1464-1490` (27) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.89 | AMBIGUOUS | `crates/zetesis-ferraris/src/regions/arithmetic/cardinality_source.rs:401-431` (31) | `crates/zetesis-ferraris/src/regions/arithmetic/source.rs:150-169` (20) | double_negative peels two False-consequent implications and returns the inner node, while constraint_body authenticates one False consequent and returns its unread body. |
| 0.89 | argued parallel | `crates/zetesis-ferraris/src/regions/reason_hooks.rs:178-189` (12) | `crates/zetesis-ferraris/src/regions/reason_hooks.rs:315-325` (11) | Hooks requires reason once for NoLog and once for Probe. |
| 0.89 | argued parallel | `crates/zetesis-ferraris/src/regions.rs:1532-1582` (51) | `crates/zetesis-ferraris/src/regions.rs:1584-1631` (48) | Compile-fail comments at both functions state that frozen knowledge cannot enter candidate narrowing and candidate knowledge cannot enter a reduct query. |
| 0.89 | mechanism | `crates/zetesis-ferraris/src/regions.rs:1633-1663` (31) | `crates/zetesis-ferraris/src/regions.rs:1690-1711` (22) | Both turn the subject into a context and narrow with SplitSelection::Choose under the caller's meter. |
| 0.88 | mechanism | `crates/zetesis-ferraris/src/positive.rs:215-259` (45) | `crates/zetesis-ferraris/src/stratified.rs:207-242` (36) | Both meter compile::build, record the charged work and retained interpretation bytes, and return the attempt. |
| 0.87 | AMBIGUOUS | `crates/zetesis-ferraris/src/regions/ledger.rs:934-986` (53) | `crates/zetesis-ferraris/src/regions/ledger.rs:1002-1054` (53) | Both retain a refutation row and tally attempts, but capture_conflict returns before that when the conflict core is Used and the two record Source::Conflict and Source::Bound. |
| 0.87 | fixture | `crates/zetesis-ferraris/src/regions/thresholds/connectives/tests.rs:129-140` (12) | `crates/zetesis-ferraris/src/regions/thresholds/frozen_tests.rs:53-65` (13) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.87 | AMBIGUOUS | `crates/zetesis-ferraris/src/regions/reasons.rs:331-347` (17) | `crates/zetesis-ferraris/src/regions/reasons.rs:366-379` (14) | rule publishes premises through rule_with and replace_rule replaces a fact through replace_with, so the shared premise loop is two proof updates. |
| 0.87 | argued parallel | `crates/zetesis-ferraris/src/positive.rs:100-122` (23) | `crates/zetesis-ferraris/src/stratified.rs:97-127` (31) | Display requires fmt once for PositiveError and once for StratifiedError. |
| 0.86 | AMBIGUOUS | `crates/zetesis-ferraris/src/regions/arithmetic/source.rs:171-182` (12) | `crates/zetesis-ferraris/src/regions/arithmetic/source.rs:184-196` (13) | clause reads a signed clause up to MAX_SUPPORT and positive_pair_clause reads at most two positive literals, so the shared read_clause call uses different limits and a polarity filter. |
| 0.85 | fixture | `crates/zetesis-ferraris/src/regions/reason_hooks/tests.rs:16-34` (19) | `crates/zetesis-ferraris/src/regions/reason_hooks/tests.rs:36-53` (18) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.85 | fixture | `crates/zetesis-ferraris/src/regions/arithmetic/parity/runtime/tests.rs:363-380` (18) | `crates/zetesis-ferraris/src/regions/arithmetic/parity/runtime/tests.rs:382-404` (23) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.84 | mechanism | `crates/zetesis-ferraris/src/regions.rs:1665-1688` (24) | `crates/zetesis-ferraris/src/regions.rs:1713-1734` (22) | Both propagate with SplitSelection::Defer under the caller's meter. |
| 0.84 | fixture | `crates/zetesis-ferraris/src/frozen_positive/tests.rs:327-349` (23) | `crates/zetesis-ferraris/src/frozen_positive/tests.rs:466-503` (38) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.84 | AMBIGUOUS | `crates/zetesis-ferraris/src/regions.rs:2319-2339` (21) | `crates/zetesis-ferraris/src/regions.rs:2341-2360` (20) | seed_learning loads store rows into the explanation tier and marks matches dirty, while deliver_learning sends that tier's rows back to the store. |
| 0.84 | AMBIGUOUS | `crates/zetesis-ferraris/src/regions.rs:2374-2390` (17) | `crates/zetesis-ferraris/src/regions.rs:2392-2407` (16) | seed_bound_learning loads the bound ledger from the store and marks matches dirty, while deliver_bound_learning sends that ledger back to the store. |
| 0.84 | fixture | `crates/zetesis-ferraris/src/frozen_positive/tests.rs:312-325` (14) | `crates/zetesis-ferraris/src/frozen_positive/tests.rs:383-395` (13) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.84 | argued parallel | `crates/zetesis-ferraris/src/positive.rs:100-122` (23) | `crates/zetesis-ferraris/src/tight.rs:122-136` (15) | Display requires fmt once for PositiveError and once for TightError. |
| 0.84 | argued parallel | `crates/zetesis-ferraris/src/stratified.rs:97-127` (31) | `crates/zetesis-ferraris/src/tight.rs:122-136` (15) | Display requires fmt once for StratifiedError and once for TightError. |
| 0.83 | fixture | `crates/zetesis-ferraris/src/regions/arithmetic/frozen/tests.rs:1264-1293` (30) | `crates/zetesis-ferraris/src/regions/arithmetic/frozen/tests.rs:1295-1324` (30) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.83 | fixture | `crates/zetesis-ferraris/src/regions/founded/local/tests.rs:342-353` (12) | `crates/zetesis-ferraris/src/regions/founded/local/tests.rs:375-394` (20) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.83 | fixture | `crates/zetesis-ferraris/src/regions/arithmetic/snapshot/tests.rs:129-153` (25) | `crates/zetesis-ferraris/src/regions/arithmetic/snapshot/tests.rs:155-172` (18) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.83 | fixture | `crates/zetesis-ferraris/src/regions/arithmetic/snapshot/tests.rs:129-153` (25) | `crates/zetesis-ferraris/src/regions/arithmetic/snapshot/tests.rs:174-198` (25) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.83 | fixture | `crates/zetesis-ferraris/src/regions/circular/tests.rs:131-144` (14) | `crates/zetesis-ferraris/src/regions/circular/tests.rs:146-159` (14) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.83 | AMBIGUOUS | `crates/zetesis-ferraris/src/regions.rs:1117-1180` (64) | `crates/zetesis-ferraris/src/regions/preference.rs:170-208` (39) | preferred_atom_reserved ranks by shortened chains and unknown parents, while preferred_atom_with_secondary_reserved ranks by choice marks and two unknown-parent counts. |
| 0.82 | AMBIGUOUS | `crates/zetesis-ferraris/src/regions.rs:2319-2339` (21) | `crates/zetesis-ferraris/src/regions.rs:2392-2407` (16) | seed_learning loads explanation rows from the store, while deliver_bound_learning sends bound-ledger rows back to the store. |
| 0.82 | AMBIGUOUS | `crates/zetesis-ferraris/src/regions.rs:2341-2360` (20) | `crates/zetesis-ferraris/src/regions.rs:2374-2390` (17) | deliver_learning sends explanation rows to the store, while seed_bound_learning loads bound-ledger rows from the store. |
| 0.82 | AMBIGUOUS | `crates/zetesis-ferraris/src/regions.rs:1633-1663` (31) | `crates/zetesis-ferraris/src/regions.rs:1665-1688` (24) | narrow_known_reserved narrows with SplitSelection::Choose and propagate_known_reserved closes knowledge with SplitSelection::Defer. |
| 0.92 | fixture | `crates/zetesis-maintenance/src/files/tests.rs:5-26` (22) | `crates/zetesis-maintenance/src/files/tests.rs:28-54` (27) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.86 | mechanism | `crates/zetesis-objective/src/condition.rs:437-448` (12) | `crates/zetesis-objective/src/program/admission.rs:386-397` (12) | Both map InternFailure<Infallible> onto catalog::Error by the same variant arms, and the condition side wraps that result in ConditionError::Storage. |
| 0.92 | mechanism | `crates/zetesis-reference-support/src/lib.rs:158-170` (13) | `crates/zetesis-reference-support/src/lib.rs:172-181` (10) | Both enumerate answer sets by passing the theory and atom catalog to models, differing by owner type (AdmittedFormula versus AdmittedFormulaBundle). |
| 1.00 | mechanism | `crates/zetesis-solve/src/session.rs:108-128` (21) | `crates/zetesis-solve/src/session.rs:129-149` (21) | Both build a Prepared::Formula session from the owner's theory, catalog, objectives, constraints, metadata, and projection, differing by owner type (AdmittedFormula versus AdmittedFormulaBundle). |
| 0.95 | fixture | `crates/zetesis-solve/src/formula_queue/batching/tests.rs:142-152` (11) | `crates/zetesis-solve/src/formula_queue/batching/tests.rs:154-163` (10) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.92 | AMBIGUOUS | `crates/zetesis-solve/src/world_view/fold.rs:190-218` (29) | `crates/zetesis-solve/src/world_view/fold.rs:220-236` (17) | known and possible both call decide on a literal, but known uses Membership::All and possible uses Membership::Any, which decide different epistemic questions. |
| 0.91 | fixture | `crates/zetesis-solve/src/semantic_outcome.rs:321-335` (15) | `crates/zetesis-solve/src/semantic_outcome.rs:385-395` (11) | Both are #[test] functions in semantic_outcome's count_tests module. |
| 0.87 | mechanism | `crates/zetesis-solve/src/grounding.rs:56-81` (26) | `crates/zetesis-solve/src/grounding.rs:83-105` (23) | Both try source admission when the config is source-compatible and otherwise ground the prepared input, differing by formula versus bundle types and by ground_formula versus ground_bundle. |
| 0.85 | AMBIGUOUS | `crates/zetesis-solve/src/resources.rs:226-235` (10) | `crates/zetesis-solve/src/resources.rs:275-287` (13) | core_limits and objective_admission both fill an AdmissionLimits value from cells and bytes shares, but the fields and share factors differ. |
| 0.84 | fixture | `crates/zetesis-solve/src/phase_timing/tests.rs:136-177` (42) | `crates/zetesis-solve/src/phase_timing/tests.rs:259-279` (21) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.83 | fixture | `crates/zetesis-solve/src/formula_queue/batching/tests.rs:131-140` (10) | `crates/zetesis-solve/src/formula_queue/batching/tests.rs:142-152` (11) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.83 | fixture | `crates/zetesis-solve/src/formula_queue/batching/tests.rs:131-140` (10) | `crates/zetesis-solve/src/formula_queue/batching/tests.rs:154-163` (10) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.82 | fixture | `crates/zetesis-solve/src/formula_queue/lookahead_tests.rs:461-481` (21) | `crates/zetesis-solve/src/formula_queue/lookahead_tests.rs:521-538` (18) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | mechanism | `crates/zetesis-stable/src/ferraris/original_index.rs:227-236` (10) | `crates/zetesis-stable/src/reduct.rs:362-371` (10) | Both reject a byte requirement that exceeds the limit, returning a storage-incomplete error. |
| 1.00 | mechanism | `crates/zetesis-stable/src/ferraris/parallel_regions.rs:484-508` (25) | `crates/zetesis-stable/src/ferraris/parallel_regions.rs:530-551` (22) | Both add the attempts, certified, declined, and shrunk deltas when the learning snapshot changes. |
| 1.00 | mechanism | `crates/zetesis-stable/src/ferraris/parallel_regions.rs:510-528` (19) | `crates/zetesis-stable/src/ferraris/parallel_regions.rs:553-568` (16) | Both add the worker totals for attempts, certified, declined, and shrunk onto the coordinator snapshot. |
| 1.00 | mechanism | `crates/zetesis-stable/src/ferraris/region_proposals.rs:371-387` (17) | `crates/zetesis-stable/src/ferraris/regions.rs:922-938` (17) | Both commit Bound::tightened onto restrictions.bound after preparation and charges succeed. |
| 1.00 | fixture | `crates/zetesis-stable/src/ferraris/regions/subjects/tests.rs:77-87` (11) | `crates/zetesis-stable/src/ferraris/regions/tests.rs:64-74` (11) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.94 | AMBIGUOUS | `crates/zetesis-stable/src/ferraris/batch.rs:499-520` (22) | `crates/zetesis-stable/src/ferraris/batch.rs:522-552` (31) | next_batch_with_completion runs checked_batch under OriginalCheck::Independent and next_batch_with_joint_completion runs it under OriginalCheck::Joint, which the docs give different satisfaction obligations. |
| 0.92 | fixture | `crates/zetesis-stable/src/ferraris/region_proposals/tests.rs:296-312` (17) | `crates/zetesis-stable/src/ferraris/region_proposals/tests.rs:314-329` (16) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.88 | fixture | `crates/zetesis-stable/src/ferraris/region_proposals/tests.rs:515-534` (20) | `crates/zetesis-stable/src/ferraris/region_proposals/tests.rs:564-577` (14) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.87 | fixture | `crates/zetesis-stable/src/budget/shared_budget/tests.rs:359-371` (13) | `crates/zetesis-stable/src/budget/shared_budget/tests.rs:373-384` (12) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.86 | AMBIGUOUS | `crates/zetesis-stable/src/ferraris/parallel_regions.rs:403-445` (43) | `crates/zetesis-stable/src/ferraris/parallel_regions.rs:570-581` (12) | add_support_explanations adds support-explanation counter deltas, while add_learning_occupancy raises occupancy row counts and adds evictions. |
| 0.86 | fixture | `crates/zetesis-stable/src/ferraris/region_proposals/tests.rs:732-746` (15) | `crates/zetesis-stable/src/ferraris/region_proposals/tests.rs:781-796` (16) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.85 | fixture | `crates/zetesis-stable/src/ferraris/conditions/tests.rs:26-84` (59) | `crates/zetesis-stable/src/ferraris/conditions/tests.rs:243-300` (58) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.90 | fixture | `crates/zetesis-telemetry/src/tests.rs:17-45` (29) | `crates/zetesis-telemetry/src/tests.rs:47-69` (23) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | argued parallel | `crates/zetesis-themelios/src/expansion.rs:71-82` (12) | `crates/zetesis-themelios/src/observation.rs:55-66` (12) | Each is the Default::default method the language requires once for its own limits type. |
| 1.00 | fixture | `crates/zetesis-themelios/src/extended/kept_tests.rs:115-125` (11) | `crates/zetesis-themelios/src/extended/kept_tests.rs:127-137` (11) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | mechanism | `crates/zetesis-themelios/src/formula.rs:736-749` (14) | `crates/zetesis-themelios/src/formula.rs:910-923` (14) | Both return the full source analysis by calling full_analysis on the compiled analysis. |
| 1.00 | mechanism | `crates/zetesis-themelios/src/formula/preparation.rs:97-111` (15) | `crates/zetesis-themelios/src/formula/preparation.rs:570-584` (15) | Both return the full source analysis by calling full_analysis on the prepared program analysis. |
| 1.00 | mechanism | `crates/zetesis-themelios/src/formula/preparation.rs:162-171` (10) | `crates/zetesis-themelios/src/formula/preparation.rs:635-644` (10) | Both store the join and worker grounding options on the preparation and return self. |
| 1.00 | mechanism | `crates/zetesis-themelios/src/formula_binding_guard.rs:336-348` (13) | `crates/zetesis-themelios/src/formula_binding_guard/envelope.rs:339-349` (11) | Both close optional i64 endpoints into an i32 interval and use (1, 0) when the domain is empty. |
| 1.00 | mechanism | `crates/zetesis-themelios/src/formula_binding_plan/expanded.rs:394-406` (13) | `crates/zetesis-themelios/src/formula_support/queries/expression_keys.rs:821-833` (13) | Both push one value into a buffer with the computation context's limits, counters, and location. |
| 1.00 | fixture | `crates/zetesis-themelios/src/formula_factor/arithmetic/tests.rs:22-33` (12) | `crates/zetesis-themelios/src/formula_factor/witnesses.rs:20-31` (12) | Both are test-only helpers that build an Interpretation from compiled atoms selected by a bit mask. |
| 1.00 | fixture | `crates/zetesis-themelios/src/formula_factor/arithmetic/tests.rs:22-33` (12) | `crates/zetesis-themelios/src/formula_ground/grouped_exclusions/tests.rs:20-31` (12) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | fixture | `crates/zetesis-themelios/src/formula_factor/testing.rs:86-97` (12) | `crates/zetesis-themelios/src/formula_ground/producer/testing.rs:121-132` (12) | Both are #[test] functions that check the reference-control flag is restored after the scoped action unwinds. |
| 1.00 | fixture | `crates/zetesis-themelios/src/formula_factor/witnesses.rs:20-31` (12) | `crates/zetesis-themelios/src/formula_ground/grouped_exclusions/tests.rs:20-31` (12) | Both are test-only helpers that build an Interpretation from compiled atoms selected by a bit mask. |
| 1.00 | fixture | `crates/zetesis-themelios/src/formula_factor/witnesses.rs:278-289` (12) | `crates/zetesis-themelios/src/formula_factor/witnesses.rs:291-302` (12) | Both are #[test] functions that assert expected same_truth counts for one witness-factoring source. |
| 1.00 | fixture | `crates/zetesis-themelios/src/formula_factor/witnesses.rs:371-391` (21) | `crates/zetesis-themelios/src/formula_factor/witnesses.rs:393-413` (21) | Both are #[test] functions that compare parallel and serial witness-factoring counts for one source. |
| 1.00 | AMBIGUOUS | `crates/zetesis-themelios/src/formula_ground.rs:1468-1478` (11) | `crates/zetesis-themelios/src/formula_ground.rs:1487-1497` (11) | node_bound returns the purpose's node ceiling and operand_bound returns its operand ceiling, so the shared match is not one check. |
| 1.00 | AMBIGUOUS | `crates/zetesis-themelios/src/formula_ground.rs:1468-1478` (11) | `crates/zetesis-themelios/src/formula_ground.rs:1498-1508` (11) | node_bound returns the purpose's node ceiling and atom_bound returns its atom ceiling, so the shared match is not one check. |
| 1.00 | AMBIGUOUS | `crates/zetesis-themelios/src/formula_ground.rs:1487-1497` (11) | `crates/zetesis-themelios/src/formula_ground.rs:1498-1508` (11) | operand_bound returns the purpose's operand ceiling and atom_bound returns its atom ceiling, so the shared match is not one check. |
| 1.00 | fixture | `crates/zetesis-themelios/src/formula_ground/algebra_join/accounting_tests.rs:122-135` (14) | `crates/zetesis-themelios/src/formula_ground/algebra_join/accounting_tests.rs:259-274` (16) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | fixture | `crates/zetesis-themelios/src/formula_ground/algebra_join/accounting_tests.rs:122-135` (14) | `crates/zetesis-themelios/src/formula_ground/algebra_join/accounting_tests.rs:276-289` (14) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | fixture | `crates/zetesis-themelios/src/formula_ground/algebra_join/accounting_tests.rs:259-274` (16) | `crates/zetesis-themelios/src/formula_ground/algebra_join/accounting_tests.rs:276-289` (14) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | fixture | `crates/zetesis-themelios/src/formula_ground/assignment_families/carrier_reuse.rs:122-132` (11) | `crates/zetesis-themelios/src/formula_ground/assignment_families/reuse.rs:34-44` (11) | Both are #[test] functions that check a list of aggregate sources by calling same_truth. |
| 1.00 | fixture | `crates/zetesis-themelios/src/formula_ground/assignment_families/carrier_reuse.rs:122-132` (11) | `crates/zetesis-themelios/src/formula_ground/assignment_families/reuse.rs:46-56` (11) | Both are #[test] functions that check a list of aggregate sources by calling same_truth. |
| 1.00 | fixture | `crates/zetesis-themelios/src/formula_ground/assignment_families/reuse.rs:12-21` (10) | `crates/zetesis-themelios/src/formula_ground/assignment_families/reuse.rs:23-32` (10) | Both are #[test] functions that check retained-family sources by calling same_truth. |
| 1.00 | fixture | `crates/zetesis-themelios/src/formula_ground/assignment_families/reuse.rs:34-44` (11) | `crates/zetesis-themelios/src/formula_ground/assignment_families/reuse.rs:46-56` (11) | Both are #[test] functions that check retained-family sources by calling same_truth. |
| 1.00 | fixture | `crates/zetesis-themelios/src/formula_ground/fixed_facts/tests.rs:37-49` (13) | `crates/zetesis-themelios/src/formula_ground/pairwise_exclusions/tests.rs:32-44` (13) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | fixture | `crates/zetesis-themelios/src/formula_ground/matched_nodes/tests.rs:347-359` (13) | `crates/zetesis-themelios/src/formula_support/component_plan/tests.rs:626-638` (13) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | fixture | `crates/zetesis-themelios/src/formula_ground/objectives/numeric_rows/tests.rs:133-142` (10) | `crates/zetesis-themelios/src/formula_ground/objectives/numeric_rows/tests.rs:159-168` (10) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | fixture | `crates/zetesis-themelios/src/formula_ground/producer/parallel/tests.rs:167-176` (10) | `crates/zetesis-themelios/src/formula_ground/producer/parallel/tests.rs:396-408` (13) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | fixture | `crates/zetesis-themelios/src/formula_ground/support_guards/alternatives/tests.rs:62-75` (14) | `crates/zetesis-themelios/src/formula_ground/support_guards/tests.rs:54-67` (14) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | fixture | `crates/zetesis-themelios/src/formula_ground/support_guards/alternatives/tests.rs:120-129` (10) | `crates/zetesis-themelios/src/formula_ground/support_guards/nested/tests.rs:80-89` (10) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | fixture | `crates/zetesis-themelios/src/formula_ground/support_guards/alternatives/tests.rs:120-129` (10) | `crates/zetesis-themelios/src/formula_ground/support_guards/tests.rs:381-390` (10) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | fixture | `crates/zetesis-themelios/src/formula_ground/support_guards/nested/tests.rs:80-89` (10) | `crates/zetesis-themelios/src/formula_ground/support_guards/tests.rs:381-390` (10) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | fixture | `crates/zetesis-themelios/src/formula_hybrid/consequences/partition_tests.rs:114-127` (14) | `crates/zetesis-themelios/src/formula_hybrid/consequences/partition_tests.rs:129-142` (14) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | fixture | `crates/zetesis-themelios/src/formula_ir/integer/tests.rs:305-324` (20) | `crates/zetesis-themelios/src/formula_ir/integer/tests.rs:326-346` (21) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | fixture | `crates/zetesis-themelios/src/formula_source_activity/parallel/tests.rs:281-307` (27) | `crates/zetesis-themelios/src/formula_source_activity/retained/tests.rs:237-263` (27) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | fixture | `crates/zetesis-themelios/src/formula_support/certain/tests.rs:400-410` (11) | `crates/zetesis-themelios/src/formula_support/certain/tests.rs:423-433` (11) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | fixture | `crates/zetesis-themelios/src/formula_support/certain/tests.rs:690-702` (13) | `crates/zetesis-themelios/src/formula_support/certain/tests.rs:704-716` (13) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | AMBIGUOUS | `crates/zetesis-themelios/src/formula_support/components.rs:528-537` (10) | `crates/zetesis-themelios/src/formula_support/components/patterns.rs:230-239` (10) | Scalar::get resolves a scalar term and Predicate::get resolves a predicate; charging one work unit and calling resolve is only a shared lookup shape. |
| 1.00 | AMBIGUOUS | `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:14-27` (14) | `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:29-42` (14) | static_predicate resolves a predicate and static_pattern resolves a pattern; calling get on the static component view is only a shared lookup shape. |
| 1.00 | AMBIGUOUS | `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:14-27` (14) | `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:44-57` (14) | static_predicate resolves a predicate and static_filter resolves a filter; calling get on the static component view is only a shared lookup shape. |
| 1.00 | AMBIGUOUS | `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:14-27` (14) | `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:59-72` (14) | static_predicate resolves a predicate and static_term resolves a term; calling get on the static component view is only a shared lookup shape. |
| 1.00 | AMBIGUOUS | `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:14-27` (14) | `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:83-96` (14) | static_predicate resolves a predicate and static_scalar resolves a scalar; calling get on the static component view is only a shared lookup shape. |
| 1.00 | AMBIGUOUS | `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:14-27` (14) | `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:112-125` (14) | static_predicate resolves a predicate and static_constructor resolves a constructor; calling get on the static component view is only a shared lookup shape. |
| 1.00 | AMBIGUOUS | `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:29-42` (14) | `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:44-57` (14) | static_pattern resolves a pattern and static_filter resolves a filter; calling get on the static component view is only a shared lookup shape. |
| 1.00 | AMBIGUOUS | `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:29-42` (14) | `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:59-72` (14) | static_pattern resolves a pattern and static_term resolves a term; calling get on the static component view is only a shared lookup shape. |
| 1.00 | AMBIGUOUS | `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:29-42` (14) | `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:83-96` (14) | static_pattern resolves a pattern and static_scalar resolves a scalar; calling get on the static component view is only a shared lookup shape. |
| 1.00 | AMBIGUOUS | `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:29-42` (14) | `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:112-125` (14) | static_pattern resolves a pattern and static_constructor resolves a constructor; calling get on the static component view is only a shared lookup shape. |
| 1.00 | AMBIGUOUS | `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:44-57` (14) | `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:59-72` (14) | static_filter resolves a filter and static_term resolves a term; calling get on the static component view is only a shared lookup shape. |
| 1.00 | AMBIGUOUS | `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:44-57` (14) | `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:83-96` (14) | static_filter resolves a filter and static_scalar resolves a scalar; calling get on the static component view is only a shared lookup shape. |
| 1.00 | AMBIGUOUS | `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:44-57` (14) | `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:112-125` (14) | static_filter resolves a filter and static_constructor resolves a constructor; calling get on the static component view is only a shared lookup shape. |
| 1.00 | AMBIGUOUS | `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:59-72` (14) | `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:83-96` (14) | static_term resolves a term and static_scalar resolves a scalar; calling get on the static component view is only a shared lookup shape. |
| 1.00 | AMBIGUOUS | `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:59-72` (14) | `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:112-125` (14) | static_term resolves a term and static_constructor resolves a constructor; calling get on the static component view is only a shared lookup shape. |
| 1.00 | AMBIGUOUS | `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:83-96` (14) | `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:112-125` (14) | static_scalar resolves a scalar and static_constructor resolves a constructor; calling get on the static component view is only a shared lookup shape. |
| 1.00 | fixture | `crates/zetesis-themelios/src/formula_support/continuations.rs:197-208` (12) | `crates/zetesis-themelios/src/formula_support/continuations.rs:227-238` (12) | Both are #[test] functions that assert the factored and reference routes report the same overflow statement. |
| 1.00 | fixture | `crates/zetesis-themelios/src/formula_support/expression_memos/domains/tests.rs:121-134` (14) | `crates/zetesis-themelios/src/formula_support/expression_memos/domains/tests.rs:136-151` (16) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | fixture | `crates/zetesis-themelios/src/formula_support/expression_memos/domains/tests.rs:168-184` (17) | `crates/zetesis-themelios/src/formula_support/expression_memos/domains/tests.rs:291-309` (19) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | fixture | `crates/zetesis-themelios/src/formula_support/producers/registration/certain/tests.rs:53-63` (11) | `crates/zetesis-themelios/src/formula_support/producers/registration/certain/tests.rs:105-115` (11) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | fixture | `crates/zetesis-themelios/src/formula_support/producers/registration/certain/tests.rs:53-63` (11) | `crates/zetesis-themelios/src/formula_support/producers/registration/certain/tests.rs:117-128` (12) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | fixture | `crates/zetesis-themelios/src/formula_support/producers/registration/certain/tests.rs:105-115` (11) | `crates/zetesis-themelios/src/formula_support/producers/registration/certain/tests.rs:117-128` (12) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | fixture | `crates/zetesis-themelios/src/formula_support/producers/registration/tests.rs:482-491` (10) | `crates/zetesis-themelios/src/formula_support/producers/registration/tests.rs:698-708` (11) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | fixture | `crates/zetesis-themelios/src/formula_support/producers/registration/tests.rs:482-491` (10) | `crates/zetesis-themelios/src/formula_support/producers/registration/tests.rs:710-720` (11) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | fixture | `crates/zetesis-themelios/src/formula_support/producers/registration/tests.rs:482-491` (10) | `crates/zetesis-themelios/src/formula_support/producers/registration/tests.rs:722-731` (10) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | fixture | `crates/zetesis-themelios/src/formula_support/producers/registration/tests.rs:509-521` (13) | `crates/zetesis-themelios/src/formula_support/producers/registration/tests.rs:581-592` (12) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | fixture | `crates/zetesis-themelios/src/formula_support/producers/registration/tests.rs:594-607` (14) | `crates/zetesis-themelios/src/formula_support/producers/registration/tests.rs:686-696` (11) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | fixture | `crates/zetesis-themelios/src/formula_support/producers/registration/tests.rs:698-708` (11) | `crates/zetesis-themelios/src/formula_support/producers/registration/tests.rs:710-720` (11) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | fixture | `crates/zetesis-themelios/src/formula_support/producers/registration/tests.rs:698-708` (11) | `crates/zetesis-themelios/src/formula_support/producers/registration/tests.rs:722-731` (10) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | fixture | `crates/zetesis-themelios/src/formula_support/producers/registration/tests.rs:710-720` (11) | `crates/zetesis-themelios/src/formula_support/producers/registration/tests.rs:722-731` (10) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | fixture | `crates/zetesis-themelios/src/formula_support/producers/registration/tests.rs:759-770` (12) | `crates/zetesis-themelios/src/formula_support/producers/registration/tests.rs:772-783` (12) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | mechanism | `crates/zetesis-themelios/src/formula_support/queries/expression_keys.rs:394-410` (17) | `crates/zetesis-themelios/src/formula_support/queries/hulls.rs:228-244` (17) | Both drop the snapshot borrow and rebuild the entry with source set to None. |
| 1.00 | fixture | `crates/zetesis-themelios/src/formula_support/row_blocks/cursor_rows/tests.rs:8-22` (15) | `crates/zetesis-themelios/src/formula_support/row_blocks/tests.rs:38-52` (15) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | argued parallel | `crates/zetesis-themelios/src/formula_support/row_blocks/prime.rs:241-260` (20) | `crates/zetesis-themelios/src/formula_support/row_blocks/prime.rs:262-281` (20) | The comment on classify_continuation_body says trailing aggregates are residuals and that support admission keeps using classify_body. |
| 1.00 | mechanism | `crates/zetesis-themelios/src/formula_support/row_blocks/witness_rows.rs:75-91` (17) | `crates/zetesis-themelios/src/formula_support/row_blocks/witness_rows.rs:93-109` (17) | Both build a witness plan by calling with_purpose on the support relations, differing only by the purpose. |
| 1.00 | fixture | `crates/zetesis-themelios/src/formula_support/rows/restriction/evidence.rs:17-27` (11) | `crates/zetesis-themelios/src/formula_support/rows/restriction/evidence.rs:575-585` (11) | Both are test-only BindRestriction methods that permit a row by selecting occurrence 0. |
| 1.00 | fixture | `crates/zetesis-themelios/src/formula_support/rows/restriction/evidence.rs:341-350` (10) | `crates/zetesis-themelios/src/formula_support/rows/restriction/probe_selection.rs:32-41` (10) | Both are test-only BindRestriction methods that panic so the join must call select. |
| 1.00 | fixture | `crates/zetesis-themelios/src/formula_support/structural/tests.rs:24-34` (11) | `crates/zetesis-themelios/src/formula_support/structural/tests.rs:582-592` (11) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | fixture | `crates/zetesis-themelios/src/structural_value/tests.rs:13-36` (24) | `crates/zetesis-themelios/src/structural_value/tests.rs:38-61` (24) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.97 | mechanism | `crates/zetesis-themelios/src/formula_support/queries/expression_keys.rs:354-366` (13) | `crates/zetesis-themelios/src/formula_support/queries/hulls.rs:201-212` (12) | Both retain a workspace cache by clearing snapshot borrows and observing the retained entry capacity. |
| 0.96 | fixture | `crates/zetesis-themelios/src/formula_ground/arithmetic/certified/tests.rs:104-118` (15) | `crates/zetesis-themelios/src/formula_support/range_selection/tests.rs:374-389` (16) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.95 | fixture | `crates/zetesis-themelios/src/formula_ground/matched_nodes/testing.rs:19-32` (14) | `crates/zetesis-themelios/src/formula_support/local_plans/tests.rs:40-53` (14) | Both are test-only helpers that scope a thread-local enabled flag around an action and return the recorded observations. |
| 0.95 | fixture | `crates/zetesis-themelios/src/formula_factor/arithmetic/tests.rs:35-88` (54) | `crates/zetesis-themelios/src/formula_factor/witnesses.rs:33-85` (53) | Both are test-only helpers that compare factored and reference models over the complete atom bit mask. |
| 0.94 | argued parallel | `crates/zetesis-themelios/src/formula_support/parallel_executor.rs:221-232` (12) | `crates/zetesis-themelios/src/formula_support/parallel_executor.rs:234-243` (10) | The comment on run_prime says the A′ path uses the PRIME_GROUPS cap while the positive-flat path keeps run and its TASKS cap. |
| 0.94 | AMBIGUOUS | `crates/zetesis-themelios/src/formula_head_aggregate/validation.rs:161-177` (17) | `crates/zetesis-themelios/src/formula_support/term_table.rs:21-37` (17) | TupleHeads::new builds a tuple-head index and TermTable::new builds a term coordinate table; leasing a header around a Binding is only a shared constructor shape. |
| 0.93 | mechanism | `crates/zetesis-themelios/src/formula_assignment.rs:717-728` (12) | `crates/zetesis-themelios/src/formula_ground/objectives/numeric_rows.rs:238-249` (12) | Both read a term from the computation catalog and map a read error into an assignment failure. |
| 0.93 | fixture | `crates/zetesis-themelios/src/formula_ground/support_guards/alternatives/tests.rs:62-75` (14) | `crates/zetesis-themelios/src/formula_ground/support_guards/nested/tests.rs:52-65` (14) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.93 | fixture | `crates/zetesis-themelios/src/formula_ground/support_guards/nested/tests.rs:52-65` (14) | `crates/zetesis-themelios/src/formula_ground/support_guards/tests.rs:54-67` (14) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.93 | mechanism | `crates/zetesis-themelios/src/formula_guard.rs:184-195` (12) | `crates/zetesis-themelios/src/formula_support/filters.rs:560-570` (11) | Both charge one work unit, read the term, and map a read error into an assignment failure. |
| 0.93 | mechanism | `crates/zetesis-themelios/src/formula_support/storage.rs:385-406` (22) | `crates/zetesis-themelios/src/formula_support/storage.rs:408-426` (19) | Both reserve vector capacity through reserve_with_growth, differing only by whether growth is geometric. |
| 0.92 | fixture | `crates/zetesis-themelios/src/formula_support/expression_keys/tests.rs:212-223` (12) | `crates/zetesis-themelios/src/formula_support/expression_keys/tests.rs:225-236` (12) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.92 | fixture | `crates/zetesis-themelios/src/expansion/tests.rs:225-241` (17) | `crates/zetesis-themelios/src/expansion/tests.rs:243-259` (17) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.92 | fixture | `crates/zetesis-themelios/src/expansion/tests.rs:225-241` (17) | `crates/zetesis-themelios/src/expansion/tests.rs:362-388` (27) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.92 | fixture | `crates/zetesis-themelios/src/formula_factor/arithmetic/testing.rs:71-85` (15) | `crates/zetesis-themelios/src/formula_factor/testing.rs:70-84` (15) | Both are test-only helpers that install route-control state, run an action, and return the recorded counts. |
| 0.92 | mechanism | `crates/zetesis-themelios/src/formula_ground/algebra_join.rs:1437-1449` (13) | `crates/zetesis-themelios/src/formula_ground/algebra_rows.rs:367-379` (13) | Both charge a work amount by calling counters.work once for each unit. |
| 0.92 | mechanism | `crates/zetesis-themelios/src/formula_support/storage.rs:212-221` (10) | `crates/zetesis-themelios/src/formula_support/storage.rs:223-233` (11) | Both replace the leased byte count by calling replace. |
| 0.91 | mechanism | `crates/zetesis-themelios/src/objective_bound.rs:325-350` (26) | `crates/zetesis-themelios/src/objective_bound.rs:352-374` (23) | Both compile an objective bound through bound::compile, differing only by AtMost versus Below. |
| 0.91 | fixture | `crates/zetesis-themelios/src/formula_factor/witnesses.rs:371-391` (21) | `crates/zetesis-themelios/src/formula_factor/witnesses.rs:415-426` (12) | Both are #[test] functions that compare parallel and serial witness-factoring results for one source. |
| 0.91 | fixture | `crates/zetesis-themelios/src/formula_factor/witnesses.rs:393-413` (21) | `crates/zetesis-themelios/src/formula_factor/witnesses.rs:415-426` (12) | Both are #[test] functions that compare parallel and serial witness-factoring results for one source. |
| 0.91 | fixture | `crates/zetesis-themelios/src/formula_support/integer_comparisons/tests.rs:204-217` (14) | `crates/zetesis-themelios/src/formula_support/integer_comparisons/tests.rs:219-232` (14) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.90 | AMBIGUOUS | `crates/zetesis-themelios/src/formula_support/row_blocks/cursor_rows.rs:325-366` (42) | `crates/zetesis-themelios/src/formula_support/row_blocks/cursor_rows.rs:368-396` (29) | admit_emission branches on a generated cursor between positive-atom and prime admission, while admit_producer only admits producer leaves, so the shared checked_rule calls are not one operation. |
| 0.90 | fixture | `crates/zetesis-themelios/src/formula_support/row_blocks/witness_rows/binding/tests.rs:10-25` (16) | `crates/zetesis-themelios/src/formula_support/row_blocks/witness_rows/retained/tests.rs:11-26` (16) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.89 | mechanism | `crates/zetesis-themelios/src/formula_support/components.rs:211-222` (12) | `crates/zetesis-themelios/src/formula_support/computation.rs:127-140` (14) | Both record observed capacity by calling observed on the lease's storage scope. |
| 0.89 | fixture | `crates/zetesis-themelios/src/formula_support/expression_keys/tests.rs:201-210` (10) | `crates/zetesis-themelios/src/formula_support/expression_keys/tests.rs:225-236` (12) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.89 | fixture | `crates/zetesis-themelios/src/expansion/tests.rs:243-259` (17) | `crates/zetesis-themelios/src/expansion/tests.rs:362-388` (27) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.88 | fixture | `crates/zetesis-themelios/src/observation/evaluate/work/tests.rs:32-42` (11) | `crates/zetesis-themelios/src/observation/evaluate/work/tests.rs:44-54` (11) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.88 | fixture | `crates/zetesis-themelios/src/formula_source_activity/parallel/tests.rs:309-343` (35) | `crates/zetesis-themelios/src/formula_source_activity/parallel/tests.rs:452-494` (43) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.88 | fixture | `crates/zetesis-themelios/src/formula_hybrid/consequences/partition_tests.rs:22-33` (12) | `crates/zetesis-themelios/src/formula_support/producers/registration.rs:679-689` (11) | Both are test-only helpers that set a thread-local flag around an action and restore the previous value on drop. |
| 0.88 | fixture | `crates/zetesis-themelios/src/formula_support/rows/restriction.rs:118-128` (11) | `crates/zetesis-themelios/src/formula_support/rows/restriction/evidence.rs:29-40` (12) | Both are test-only restriction doubles that charge one work unit and apply a stored row closure. |
| 0.88 | mechanism | `crates/zetesis-themelios/src/formula_support/storage.rs:262-292` (31) | `crates/zetesis-themelios/src/formula_support/storage.rs:294-321` (28) | Both reserve vector capacity from a computation context, differing only by spare growth versus exact capacity. |
| 0.88 | fixture | `crates/zetesis-themelios/src/formula_support/expression_keys/tests.rs:201-210` (10) | `crates/zetesis-themelios/src/formula_support/expression_keys/tests.rs:212-223` (12) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.88 | fixture | `crates/zetesis-themelios/src/formula_hybrid/consequences/incremental/tests.rs:294-322` (29) | `crates/zetesis-themelios/src/formula_hybrid/consequences/incremental/tests.rs:324-351` (28) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.88 | fixture | `crates/zetesis-themelios/src/formula_ground/producer/parallel/tests.rs:377-394` (18) | `crates/zetesis-themelios/src/formula_ground/producer/parallel/tests.rs:410-419` (10) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.88 | fixture | `crates/zetesis-themelios/src/formula_ground/support_guards/alternatives/tests.rs:303-319` (17) | `crates/zetesis-themelios/src/formula_ground/support_guards/nested/tests.rs:435-451` (17) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.87 | fixture | `crates/zetesis-themelios/src/formula_ir/assignment_plan_tests.rs:71-90` (20) | `crates/zetesis-themelios/src/formula_ir/assignment_plan_tests.rs:161-180` (20) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.87 | AMBIGUOUS | `crates/zetesis-themelios/src/formula_ground/cache.rs:48-62` (15) | `crates/zetesis-themelios/src/formula_ground/cache.rs:216-231` (16) | CoordinateMap::new builds a sorted coordinate map and Contexts::new builds aggregate context rows; leasing and observing a header is only a shared constructor shape. |
| 0.87 | fixture | `crates/zetesis-themelios/src/formula_support/delta/tests.rs:33-43` (11) | `crates/zetesis-themelios/src/formula_support/structural/tests.rs:24-34` (11) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.87 | fixture | `crates/zetesis-themelios/src/formula_support/delta/tests.rs:33-43` (11) | `crates/zetesis-themelios/src/formula_support/structural/tests.rs:582-592` (11) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.87 | fixture | `crates/zetesis-themelios/src/constraint_allowance/tests.rs:23-40` (18) | `crates/zetesis-themelios/src/constraint_allowance/tests.rs:42-63` (22) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.86 | fixture | `crates/zetesis-themelios/src/formula_support/accounting.rs:376-386` (11) | `crates/zetesis-themelios/src/formula_support/producers/registration.rs:679-689` (11) | Both are test-only helpers that set a thread-local flag around an action and restore the previous value on drop. |
| 0.86 | fixture | `crates/zetesis-themelios/src/formula_support/producers/registration.rs:679-689` (11) | `crates/zetesis-themelios/src/test_support.rs:222-234` (13) | Both are test-only helpers that set a thread-local flag around an action and restore the previous value on drop. |
| 0.86 | AMBIGUOUS | `crates/zetesis-themelios/src/formula_support/computation/atoms.rs:56-76` (21) | `crates/zetesis-themelios/src/formula_support/computation/atoms.rs:86-104` (19) | atom admits a pattern through append.assigned and head_block_atom admits it through append.head_block_assigned, so the shared append-owner check is not one operation. |
| 0.86 | fixture | `crates/zetesis-themelios/src/formula_support/producers/registration/components/waves/tests.rs:128-145` (18) | `crates/zetesis-themelios/src/formula_support/producers/registration/components/waves/tests.rs:147-163` (17) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.86 | fixture | `crates/zetesis-themelios/src/formula_source/tests.rs:97-116` (20) | `crates/zetesis-themelios/src/formula_source/tests.rs:118-136` (19) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.86 | fixture | `crates/zetesis-themelios/src/formula_source/tests.rs:97-116` (20) | `crates/zetesis-themelios/src/formula_source/tests.rs:138-152` (15) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.86 | fixture | `crates/zetesis-themelios/src/formula_source/tests.rs:118-136` (19) | `crates/zetesis-themelios/src/formula_source/tests.rs:138-152` (15) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.86 | fixture | `crates/zetesis-themelios/src/parsed_source/tests.rs:83-105` (23) | `crates/zetesis-themelios/src/parsed_source/tests.rs:107-129` (23) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.86 | mechanism | `crates/zetesis-themelios/src/formula_support/row_blocks/cursor_rows/emission.rs:7-33` (27) | `crates/zetesis-themelios/src/formula_support/row_blocks/cursor_rows/producer.rs:8-24` (17) | Both charge one work unit, decline a table join, and prepare cursor rows, differing only by Emission versus Producer. |
| 0.85 | fixture | `crates/zetesis-themelios/src/formula_support/probe_selection/tests.rs:79-93` (15) | `crates/zetesis-themelios/src/formula_support/probe_selection/tests.rs:95-105` (11) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.85 | fixture | `crates/zetesis-themelios/src/formula_source_activity/parallel/tests.rs:207-228` (22) | `crates/zetesis-themelios/src/formula_source_activity/parallel/tests.rs:389-414` (26) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.85 | fixture | `crates/zetesis-themelios/src/formula_support/producers/registration/certain/tests.rs:329-339` (11) | `crates/zetesis-themelios/src/formula_support/producers/registration/certain/tests.rs:341-353` (13) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.85 | AMBIGUOUS | `crates/zetesis-themelios/src/formula_support/keys.rs:27-36` (10) | `crates/zetesis-themelios/src/formula_support/keys.rs:38-47` (10) | covered_family asks covered_inputs for binding coverage with no generated slot, while covered_with_range asks it for one generated index without bindings, so these are different coverage checks. |
| 0.85 | fixture | `crates/zetesis-themelios/src/formula_support/certain/tests.rs:777-788` (12) | `crates/zetesis-themelios/src/formula_support/certain/tests.rs:818-828` (11) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.85 | fixture | `crates/zetesis-themelios/src/formula_support/certain/tests.rs:818-828` (11) | `crates/zetesis-themelios/src/formula_support/certain/tests.rs:939-953` (15) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.85 | fixture | `crates/zetesis-themelios/src/constraint_allowance/tests.rs:42-63` (22) | `crates/zetesis-themelios/src/constraint_allowance/tests.rs:65-94` (30) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.85 | AMBIGUOUS | `crates/zetesis-themelios/src/metadata.rs:178-192` (15) | `crates/zetesis-themelios/src/metadata/selection.rs:94-103` (10) | directives builds a directive occurrence view and view builds a signature view; attaching an expected vocabulary read is only a shared constructor shape. |
| 0.84 | fixture | `crates/zetesis-themelios/src/formula_source_activity/model_query/tests.rs:169-191` (23) | `crates/zetesis-themelios/src/formula_source_activity/model_query/tests.rs:193-215` (23) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.84 | AMBIGUOUS | `crates/zetesis-themelios/src/formula_support/computation/atoms.rs:86-104` (19) | `crates/zetesis-themelios/src/formula_support/computation/atoms.rs:144-164` (21) | head_block_atom admits a head-block pattern and fact_atom admits a fact-block row, so the shared append-owner check is not one operation. |
| 0.84 | fixture | `crates/zetesis-themelios/src/formula_terminal/partition/tests.rs:311-322` (12) | `crates/zetesis-themelios/src/formula_terminal/partition/tests.rs:362-373` (12) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.84 | fixture | `crates/zetesis-themelios/src/formula_ground/matched_nodes/tests.rs:18-28` (11) | `crates/zetesis-themelios/src/formula_support/parallel_executor/tests.rs:107-117` (11) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.83 | fixture | `crates/zetesis-themelios/src/formula_source_activity/parallel/tests.rs:26-56` (31) | `crates/zetesis-themelios/src/formula_source_activity/retained/tests.rs:21-51` (31) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.83 | AMBIGUOUS | `crates/zetesis-themelios/src/expansion.rs:370-382` (13) | `crates/zetesis-themelios/src/expansion.rs:383-395` (13) | check_metadata checks the metadata-statement ceiling and check_constants checks the constant ceiling, so the shared poll-and-check shape is not one operation. |
| 0.83 | mechanism | `crates/zetesis-themelios/src/formula_hybrid/selection.rs:610-620` (11) | `crates/zetesis-themelios/src/formula_support/rows/restriction/evidence.rs:17-27` (11) | Both permit a row by selecting occurrence 0 and mapping RowSelection::permits. |
| 0.83 | mechanism | `crates/zetesis-themelios/src/formula_hybrid/selection.rs:610-620` (11) | `crates/zetesis-themelios/src/formula_support/rows/restriction/evidence.rs:575-585` (11) | Both permit a row by selecting occurrence 0 and mapping RowSelection::permits. |
| 0.83 | mechanism | `crates/zetesis-themelios/src/formula_support/relations.rs:196-223` (28) | `crates/zetesis-themelios/src/formula_support/relations.rs:225-252` (28) | Both charge one work unit, admit one cell per row, reserve that capacity exactly, and mark fact rows open. |
| 0.83 | AMBIGUOUS | `crates/zetesis-themelios/src/formula_support/relations.rs:1050-1078` (29) | `crates/zetesis-themelios/src/formula_support/relations.rs:1094-1121` (28) | lookup_at looks up a canonical atom and lookup_key_at looks up a borrowed key; relation limits and construction-work absorption are only a shared lookup shape. |
| 0.83 | mechanism | `crates/zetesis-themelios/src/formula_support/row_blocks/cursor_rows.rs:79-91` (13) | `crates/zetesis-themelios/src/formula_support/row_blocks/cursor_rows.rs:93-115` (23) | Both prepare cursor rows through prepare_kind, differing only by Support versus Continuation. |
| 0.83 | fixture | `crates/zetesis-themelios/src/formula_support/delta/tests.rs:359-385` (27) | `crates/zetesis-themelios/src/formula_support/delta/tests.rs:387-408` (22) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.83 | fixture | `crates/zetesis-themelios/src/formula_program_check/tests.rs:47-59` (13) | `crates/zetesis-themelios/src/formula_program_check/tests.rs:61-79` (19) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.83 | fixture | `crates/zetesis-themelios/src/formula_factor/arithmetic/testing.rs:71-85` (15) | `crates/zetesis-themelios/src/formula_ground/grouped_exclusions/testing.rs:61-76` (16) | Both are test-only helpers that install route-control state, run an action, and return the recorded counts. |
| 0.83 | fixture | `crates/zetesis-themelios/src/formula_support/expression_keys/tests.rs:140-156` (17) | `crates/zetesis-themelios/src/formula_support/expression_keys/tests.rs:225-236` (12) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.83 | mechanism | `crates/zetesis-themelios/src/formula_support/buffer.rs:90-112` (23) | `crates/zetesis-themelios/src/formula_support/buffer.rs:114-136` (23) | Both reserve added cells, charge their work, and resize the buffer, differing only by whether the header is counted. |
| 0.82 | AMBIGUOUS | `crates/zetesis-themelios/src/formula_support/computation/atoms.rs:56-76` (21) | `crates/zetesis-themelios/src/formula_support/computation/atoms.rs:144-164` (21) | atom admits a pattern through append.assigned and fact_atom admits a fact-block row through append.fact_assigned, so the shared append-owner check is not one operation. |
| 0.82 | fixture | `crates/zetesis-themelios/src/formula_ground/arithmetic/scopes/tests.rs:218-237` (20) | `crates/zetesis-themelios/src/formula_ground/arithmetic/scopes/tests.rs:317-345` (29) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.82 | fixture | `crates/zetesis-themelios/src/formula_hybrid/consequences/incremental/tests.rs:486-512` (27) | `crates/zetesis-themelios/src/formula_hybrid/consequences/incremental/tests.rs:514-554` (41) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.82 | AMBIGUOUS | `crates/zetesis-themelios/src/formula_ground/cache.rs:216-231` (16) | `crates/zetesis-themelios/src/formula_support/buffer.rs:12-25` (14) | Contexts::new builds aggregate context rows and Buffer::new builds a coordinate buffer; leasing and observing a header is only a shared constructor shape. |
| 0.82 | fixture | `crates/zetesis-themelios/src/formula_ground/algebra_join/accounting_tests.rs:122-135` (14) | `crates/zetesis-themelios/src/formula_ground/algebra_join/accounting_tests.rs:291-302` (12) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.82 | fixture | `crates/zetesis-themelios/src/formula_ground/algebra_join/accounting_tests.rs:259-274` (16) | `crates/zetesis-themelios/src/formula_ground/algebra_join/accounting_tests.rs:291-302` (12) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.82 | fixture | `crates/zetesis-themelios/src/formula_ground/algebra_join/accounting_tests.rs:276-289` (14) | `crates/zetesis-themelios/src/formula_ground/algebra_join/accounting_tests.rs:291-302` (12) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.82 | fixture | `crates/zetesis-themelios/src/formula_support/expression_keys/tests.rs:94-112` (19) | `crates/zetesis-themelios/src/formula_support/expression_keys/tests.rs:225-236` (12) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | fixture | `crates/zetesis-validation/examples/release_observations/tests.rs:21-34` (14) | `crates/zetesis-validation/examples/release_observations/tests.rs:36-47` (12) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | fixture | `crates/zetesis-validation/examples/release_observations/tests.rs:21-34` (14) | `crates/zetesis-validation/examples/release_observations/tests.rs:49-60` (12) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | fixture | `crates/zetesis-validation/examples/release_observations/tests.rs:21-34` (14) | `crates/zetesis-validation/examples/release_observations/tests.rs:62-73` (12) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | fixture | `crates/zetesis-validation/examples/release_observations/tests.rs:36-47` (12) | `crates/zetesis-validation/examples/release_observations/tests.rs:49-60` (12) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | fixture | `crates/zetesis-validation/examples/release_observations/tests.rs:36-47` (12) | `crates/zetesis-validation/examples/release_observations/tests.rs:62-73` (12) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | fixture | `crates/zetesis-validation/examples/release_observations/tests.rs:49-60` (12) | `crates/zetesis-validation/examples/release_observations/tests.rs:62-73` (12) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | fixture | `crates/zetesis-validation/src/corpus_comparison/execution/tests.rs:634-646` (13) | `crates/zetesis-validation/src/corpus_comparison/execution/tests.rs:648-660` (13) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | AMBIGUOUS | `crates/zetesis-validation/src/corpus_comparison/record.rs:203-213` (11) | `crates/zetesis-validation/src/corpus_comparison/record.rs:214-224` (11) | gpu_exercised and outer_unsat both count cases by execution status, but they test different statuses (GpuExercised versus OuterUnsatWithoutMembership). |
| 1.00 | fixture | `crates/zetesis-validation/src/curated/tests.rs:268-278` (11) | `crates/zetesis-validation/src/curated/tests.rs:292-302` (11) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | fixture | `crates/zetesis-validation/src/examples/originals/tests.rs:138-148` (11) | `crates/zetesis-validation/src/examples/originals/tests.rs:206-216` (11) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | fixture | `crates/zetesis-validation/src/examples/originals/tests.rs:138-148` (11) | `crates/zetesis-validation/src/examples/originals/tests.rs:218-228` (11) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | fixture | `crates/zetesis-validation/src/examples/originals/tests.rs:138-148` (11) | `crates/zetesis-validation/src/examples/originals/tests.rs:230-240` (11) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | fixture | `crates/zetesis-validation/src/examples/originals/tests.rs:138-148` (11) | `crates/zetesis-validation/src/examples/originals/tests.rs:242-252` (11) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | fixture | `crates/zetesis-validation/src/examples/originals/tests.rs:206-216` (11) | `crates/zetesis-validation/src/examples/originals/tests.rs:218-228` (11) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | fixture | `crates/zetesis-validation/src/examples/originals/tests.rs:206-216` (11) | `crates/zetesis-validation/src/examples/originals/tests.rs:230-240` (11) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | fixture | `crates/zetesis-validation/src/examples/originals/tests.rs:206-216` (11) | `crates/zetesis-validation/src/examples/originals/tests.rs:242-252` (11) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | fixture | `crates/zetesis-validation/src/examples/originals/tests.rs:218-228` (11) | `crates/zetesis-validation/src/examples/originals/tests.rs:230-240` (11) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | fixture | `crates/zetesis-validation/src/examples/originals/tests.rs:218-228` (11) | `crates/zetesis-validation/src/examples/originals/tests.rs:242-252` (11) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | fixture | `crates/zetesis-validation/src/examples/originals/tests.rs:230-240` (11) | `crates/zetesis-validation/src/examples/originals/tests.rs:242-252` (11) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | fixture | `crates/zetesis-validation/src/performance/matrix/run/tests.rs:569-585` (17) | `crates/zetesis-validation/src/performance/matrix/run/tests.rs:586-602` (17) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | fixture | `crates/zetesis-validation/src/performance/matrix/run/tests.rs:604-624` (21) | `crates/zetesis-validation/src/performance/matrix/run/tests.rs:626-646` (21) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | fixture | `crates/zetesis-validation/src/performance/matrix/telemetry/tests.rs:322-334` (13) | `crates/zetesis-validation/src/performance/matrix/telemetry/tests.rs:336-348` (13) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | fixture | `crates/zetesis-validation/src/performance/matrix/telemetry/tests.rs:366-379` (14) | `crates/zetesis-validation/src/performance/matrix/telemetry/tests.rs:381-394` (14) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 1.00 | fixture | `crates/zetesis-validation/src/performance/matrix/telemetry/tests.rs:542-556` (15) | `crates/zetesis-validation/src/performance/matrix/telemetry/tests.rs:558-572` (15) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.94 | mechanism | `crates/zetesis-validation/src/performance/record.rs:130-145` (16) | `crates/zetesis-validation/src/selected/run.rs:154-169` (16) | Both apply the same completion predicate: stop Completed, no failure, cleanup failure, or unresolved child, and an exit code of 0 or a clingo-decided code when reference is true, differing by record type. |
| 0.88 | fixture | `crates/zetesis-validation/src/corpus_comparison/runner/tests.rs:944-965` (22) | `crates/zetesis-validation/src/corpus_comparison/runner/tests.rs:967-987` (21) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.88 | fixture | `crates/zetesis-validation/src/performance/matrix/telemetry/tests.rs:271-280` (10) | `crates/zetesis-validation/src/performance/matrix/telemetry/tests.rs:282-291` (10) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.87 | fixture | `crates/zetesis-validation/src/performance/matrix/workload/tests.rs:33-42` (10) | `crates/zetesis-validation/src/performance/matrix/workload/tests.rs:67-77` (11) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.86 | fixture | `crates/zetesis-validation/src/selected/identity/tests.rs:122-134` (13) | `crates/zetesis-validation/src/selected/identity/tests.rs:136-151` (16) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.86 | argued parallel | `crates/zetesis-validation/src/process.rs:182-192` (11) | `crates/zetesis-validation/src/process/memory.rs:149-159` (11) | Both are Display::fmt, which the language requires once per type, on process StartError and child-RSS Error. |
| 0.85 | fixture | `crates/zetesis-validation/src/curated/tests.rs:82-95` (14) | `crates/zetesis-validation/src/curated/tests.rs:96-109` (14) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.84 | argued parallel | `crates/zetesis-validation/src/corpus_comparison/corpus.rs:80-98` (19) | `crates/zetesis-validation/src/curated.rs:155-183` (29) | Both are Display::fmt, which the language requires once per type, on corpus ReadFailure and curated Error. |
| 0.84 | fixture | `crates/zetesis-validation/src/performance/matrix/telemetry/tests.rs:366-379` (14) | `crates/zetesis-validation/src/performance/matrix/telemetry/tests.rs:396-408` (13) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.84 | fixture | `crates/zetesis-validation/src/performance/matrix/telemetry/tests.rs:381-394` (14) | `crates/zetesis-validation/src/performance/matrix/telemetry/tests.rs:396-408` (13) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.84 | AMBIGUOUS | `crates/zetesis-validation/src/performance/matrix/workload/bundle.rs:138-155` (18) | `crates/zetesis-validation/src/performance/matrix/workload/manifest.rs:19-33` (15) | attach_bundle_manifest and attach_selection_manifest both ceiling-check a seal and store it, but one writes the bundle manifest after requiring a bundle and the other writes selection_manifest. |
| 0.84 | fixture | `crates/zetesis-validation/src/phase/tests.rs:191-206` (16) | `crates/zetesis-validation/src/phase/tests.rs:208-223` (16) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.83 | fixture | `crates/zetesis-validation/src/performance/matrix/telemetry/tests.rs:350-364` (15) | `crates/zetesis-validation/src/performance/matrix/telemetry/tests.rs:366-379` (14) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.83 | fixture | `crates/zetesis-validation/src/performance/matrix/telemetry/tests.rs:350-364` (15) | `crates/zetesis-validation/src/performance/matrix/telemetry/tests.rs:381-394` (14) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.83 | argued parallel | `crates/zetesis-validation/src/corpus_comparison/capture/portable.rs:41-57` (17) | `crates/zetesis-validation/src/corpus_comparison/capture/unix.rs:39-55` (17) | They are the invoke wrappers of the cfg-split capture pair in capture.rs: the portable direct-child adapter versus the Linux/macOS process-group adapter. |
| 0.82 | AMBIGUOUS | `crates/zetesis-validation/src/process.rs:368-384` (17) | `crates/zetesis-validation/src/process.rs:407-418` (12) | invoke_with_cancellation and invoke_supervised_with_cancellation both call start, but one passes supervised false and the other true. |
| 1.00 | mechanism | `crates/zetesis-wgpu/src/formula/device.rs:263-280` (18) | `crates/zetesis-wgpu/src/tight/device.rs:317-334` (18) | Both return the oracle's stored compute-pass time. |
| 1.00 | mechanism | `crates/zetesis-wgpu/src/formula/device.rs:952-966` (15) | `crates/zetesis-wgpu/src/tight/device.rs:1145-1159` (15) | Both submit the prepared batch and wait by calling run with no overlapping callback. |
| 1.00 | mechanism | `crates/zetesis-wgpu/src/formula/device.rs:968-995` (28) | `crates/zetesis-wgpu/src/tight/device.rs:1161-1191` (31) | Both submit the prepared batch overlapped with a callback through crate::runtime::overlapping. |
| 0.94 | fixture | `crates/zetesis-wgpu/src/tight/admission/tests.rs:75-93` (19) | `crates/zetesis-wgpu/src/tight/admission/tests.rs:95-114` (20) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.93 | AMBIGUOUS | `crates/zetesis-wgpu/src/formula/device.rs:330-341` (12) | `crates/zetesis-wgpu/src/tight/device.rs:390-400` (11) | Both release resident handles and retire the compute timer, but the formula clearer also clears last_submission_candidates while the tight clearer leaves attempt activity in place. |
| 0.93 | AMBIGUOUS | `crates/zetesis-wgpu/src/formula/profile.rs:230-263` (34) | `crates/zetesis-wgpu/src/tight/device.rs:1386-1419` (34) | Both reject a wgpu device short of a fixed limit table, but formula requires storage 24, six storage bindings, and seven group bindings, while tight requires storage 48, eight storage bindings, and nine group bindings. |
| 0.91 | mechanism | `crates/zetesis-wgpu/src/formula/profile.rs:48-65` (18) | `crates/zetesis-wgpu/src/tight/device.rs:135-150` (16) | Both construct from a selected device source with compute-pass timing enabled. |
| 0.91 | fixture | `crates/zetesis-wgpu/src/tight/admission/tests.rs:53-73` (21) | `crates/zetesis-wgpu/src/tight/admission/tests.rs:75-93` (19) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.90 | fixture | `crates/zetesis-wgpu/src/formula/packing/tests.rs:43-52` (10) | `crates/zetesis-wgpu/src/tight/packing/tests.rs:56-65` (10) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.89 | mechanism | `crates/zetesis-wgpu/src/formula/packing.rs:390-412` (23) | `crates/zetesis-wgpu/src/tight/packing.rs:736-756` (21) | Both reject a candidate count other than the admitted world count and otherwise stage-pack the graph's theory under the byte ceiling. |
| 0.89 | mechanism | `crates/zetesis-wgpu/src/formula/device.rs:287-329` (43) | `crates/zetesis-wgpu/src/tight/device.rs:341-383` (43) | Both flush an unresolved compute timer by leasing the context, polling cancellation, checking health, and either recording the flushed time or retiring the timer. |
| 0.89 | fixture | `crates/zetesis-wgpu/src/tight/admission/tests.rs:53-73` (21) | `crates/zetesis-wgpu/src/tight/admission/tests.rs:95-114` (20) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.84 | fixture | `crates/zetesis-wgpu/src/tight/packing/tests.rs:1009-1070` (62) | `crates/zetesis-wgpu/src/tight/packing/tests.rs:1072-1135` (64) | Both spans sit in a tests module file (`tests.rs` or `*_tests.rs`). |
| 0.82 | AMBIGUOUS | `crates/zetesis-wgpu/src/aggregate/device.rs:234-270` (37) | `crates/zetesis-wgpu/src/relation/device.rs:356-392` (37) | Both reject an adapter short of a fixed limit table, but aggregate checks scratch of 4*LANES*4 and relation checks shared row flags of ROWS_PER_GROUP*4. |

### AMBIGUOUS pairs

These are the pairs this survey does not classify.

1. Score 1.00. `crates/zetesis-algebra/src/operators/template.rs:202-216` (15) and `crates/zetesis-algebra/src/operators/template.rs:281-290` (10). with_remainder records a remainder-zero test and with_abs records an absolute-value test, so the shared check-slots-then-push shape does not identify one operation.

2. Score 1.00. `crates/zetesis-algebra/src/operators/template.rs:218-237` (20) and `crates/zetesis-algebra/src/operators/template.rs:239-258` (20). with_quotient records an integer-quotient test and with_plus records an addition test, so the shared three-slot builder shape does not identify one operation.

3. Score 1.00. `crates/zetesis-algebra/src/operators/template.rs:218-237` (20) and `crates/zetesis-algebra/src/operators/template.rs:260-279` (20). with_quotient records a quotient test and with_times records a product test, so the shared three-slot builder shape does not identify one operation.

4. Score 1.00. `crates/zetesis-algebra/src/operators/template.rs:239-258` (20) and `crates/zetesis-algebra/src/operators/template.rs:260-279` (20). with_plus records an addition test and with_times records a product test, so the shared three-slot builder shape does not identify one operation.

5. Score 0.87. `crates/zetesis-algebra/src/walk/frontier.rs:483-510` (28) and `crates/zetesis-algebra/src/walk/frontier.rs:512-537` (26). requeue and requeue_oldest share the reservation prefix, but one pushes the region at the back of the deque and the other at the front, which is a different placement.

6. Score 0.87. `crates/zetesis-cli/src/output/arithmetic.rs:6-37` (32) and `crates/zetesis-cli/src/output/arithmetic.rs:39-68` (30). parity and cardinality print different JSON fields for ParityStatistics and CardinalityStatistics, so the shared printer shape is not one operation.

7. Score 0.85. `crates/zetesis-cli/src/output.rs:916-931` (16) and `crates/zetesis-cli/src/output.rs:1117-1132` (16). constraint_refutation_statistics prints constraint-refutation counts and frontier_statistics prints region-frontier capacities, so the shared null-or-object printer shape is not one operation.

8. Score 0.84. `crates/zetesis-cli/src/output.rs:641-654` (14) and `crates/zetesis-cli/src/output.rs:1117-1132` (16). model_construction_statistics prints model-construction counters and frontier_statistics prints region-frontier capacities, so the shared printer shape is not one operation.

9. Score 0.84. `crates/zetesis-cli/src/output/arithmetic.rs:70-80` (11) and `crates/zetesis-cli/src/output/handovers.rs:89-103` (15). phases prints PreparationWork phase counters and start_totals prints ResidualReasonSearch totals, so the shared field-printer shape is not one operation.

10. Score 1.00. `crates/zetesis-core/examples/atom_interning.rs:335-352` (18) and `crates/zetesis-core/examples/atom_lookup.rs:342-359` (18). The atom_interning and atom_lookup example mains share --check parsing and a CSV loop, but they write different headers and run different workloads, and neither is a test.

11. Score 1.00. `crates/zetesis-core/src/retention.rs:58-73` (16) and `crates/zetesis-core/src/retention.rs:75-90` (16). admit and replace both call prepare, but one passes false to add an entry and the other passes true to replace the retained family.

12. Score 0.90. `crates/zetesis-core/src/relation/catalog.rs:108-119` (12) and `crates/zetesis-core/src/relation/catalog.rs:121-136` (16). Catalog::new and Catalog::interned both call with_ids, but one passes false for dense equality ids and the other passes true to use vocabulary term identities.

13. Score 0.87. `crates/zetesis-core/src/catalog/storage/budget.rs:95-112` (18) and `crates/zetesis-core/src/catalog/storage/budget.rs:123-138` (16). reserve_rows and reserve share the budgeted try_reserve_exact tail, but one sizes the target with chain_capacity and the other with target_capacity.

14. Score 0.86. `crates/zetesis-core/src/template/catalog/components.rs:144-167` (24) and `crates/zetesis-core/src/template/catalog/components.rs:169-192` (24). append_pattern_with and append_filter_with share the metadata begin/complete transaction, but one appends a pattern and the other a filter.

15. Score 0.85. `crates/zetesis-core/src/catalog/storage/assigned.rs:24-58` (35) and `crates/zetesis-core/src/catalog/storage/lookup.rs:146-176` (31). construct_assigned_with interns a gathered node and find_constructed_with looks one up after an extra budget.check, so the shared slot walk is not one operation.

16. Score 0.83. `crates/zetesis-core/src/catalog/storage/control.rs:108-123` (16) and `crates/zetesis-core/src/catalog/storage/control.rs:125-142` (18). Work::reserve and Work::reserve_rows share the step and overflow prefix, but one calls budget::reserve and the other budget::reserve_rows, which use different growth rules.

17. Score 1.00. `crates/zetesis-ferraris/src/regions/thresholds/connectives.rs:154-166` (13) and `crates/zetesis-ferraris/src/regions/thresholds/connectives.rs:168-180` (13). rows_at_with returns the row ids at a cone-node anchor and chains_with returns the chain ids at a native-row anchor, so the shared find_with is two lookups.

18. Score 0.94. `crates/zetesis-ferraris/src/regions/arithmetic/cardinality_source.rs:348-399` (52) and `crates/zetesis-ferraris/src/regions/arithmetic/cardinality_source.rs:433-464` (32). asserted_threshold classifies a threshold through one or two False consequents as Lower, Upper, or Lower, while constraint_threshold classifies a threshold or one negation as Upper or Lower.

19. Score 0.89. `crates/zetesis-ferraris/src/regions/arithmetic/cardinality_source.rs:401-431` (31) and `crates/zetesis-ferraris/src/regions/arithmetic/source.rs:150-169` (20). double_negative peels two False-consequent implications and returns the inner node, while constraint_body authenticates one False consequent and returns its unread body.

20. Score 0.87. `crates/zetesis-ferraris/src/regions/ledger.rs:934-986` (53) and `crates/zetesis-ferraris/src/regions/ledger.rs:1002-1054` (53). Both retain a refutation row and tally attempts, but capture_conflict returns before that when the conflict core is Used and the two record Source::Conflict and Source::Bound.

21. Score 0.87. `crates/zetesis-ferraris/src/regions/reasons.rs:331-347` (17) and `crates/zetesis-ferraris/src/regions/reasons.rs:366-379` (14). rule publishes premises through rule_with and replace_rule replaces a fact through replace_with, so the shared premise loop is two proof updates.

22. Score 0.86. `crates/zetesis-ferraris/src/regions/arithmetic/source.rs:171-182` (12) and `crates/zetesis-ferraris/src/regions/arithmetic/source.rs:184-196` (13). clause reads a signed clause up to MAX_SUPPORT and positive_pair_clause reads at most two positive literals, so the shared read_clause call uses different limits and a polarity filter.

23. Score 0.84. `crates/zetesis-ferraris/src/regions.rs:2319-2339` (21) and `crates/zetesis-ferraris/src/regions.rs:2341-2360` (20). seed_learning loads store rows into the explanation tier and marks matches dirty, while deliver_learning sends that tier's rows back to the store.

24. Score 0.84. `crates/zetesis-ferraris/src/regions.rs:2374-2390` (17) and `crates/zetesis-ferraris/src/regions.rs:2392-2407` (16). seed_bound_learning loads the bound ledger from the store and marks matches dirty, while deliver_bound_learning sends that ledger back to the store.

25. Score 0.83. `crates/zetesis-ferraris/src/regions.rs:1117-1180` (64) and `crates/zetesis-ferraris/src/regions/preference.rs:170-208` (39). preferred_atom_reserved ranks by shortened chains and unknown parents, while preferred_atom_with_secondary_reserved ranks by choice marks and two unknown-parent counts.

26. Score 0.82. `crates/zetesis-ferraris/src/regions.rs:2319-2339` (21) and `crates/zetesis-ferraris/src/regions.rs:2392-2407` (16). seed_learning loads explanation rows from the store, while deliver_bound_learning sends bound-ledger rows back to the store.

27. Score 0.82. `crates/zetesis-ferraris/src/regions.rs:2341-2360` (20) and `crates/zetesis-ferraris/src/regions.rs:2374-2390` (17). deliver_learning sends explanation rows to the store, while seed_bound_learning loads bound-ledger rows from the store.

28. Score 0.82. `crates/zetesis-ferraris/src/regions.rs:1633-1663` (31) and `crates/zetesis-ferraris/src/regions.rs:1665-1688` (24). narrow_known_reserved narrows with SplitSelection::Choose and propagate_known_reserved closes knowledge with SplitSelection::Defer.

29. Score 0.92. `crates/zetesis-solve/src/world_view/fold.rs:190-218` (29) and `crates/zetesis-solve/src/world_view/fold.rs:220-236` (17). known and possible both call decide on a literal, but known uses Membership::All and possible uses Membership::Any, which decide different epistemic questions.

30. Score 0.85. `crates/zetesis-solve/src/resources.rs:226-235` (10) and `crates/zetesis-solve/src/resources.rs:275-287` (13). core_limits and objective_admission both fill an AdmissionLimits value from cells and bytes shares, but the fields and share factors differ.

31. Score 0.94. `crates/zetesis-stable/src/ferraris/batch.rs:499-520` (22) and `crates/zetesis-stable/src/ferraris/batch.rs:522-552` (31). next_batch_with_completion runs checked_batch under OriginalCheck::Independent and next_batch_with_joint_completion runs it under OriginalCheck::Joint, which the docs give different satisfaction obligations.

32. Score 0.86. `crates/zetesis-stable/src/ferraris/parallel_regions.rs:403-445` (43) and `crates/zetesis-stable/src/ferraris/parallel_regions.rs:570-581` (12). add_support_explanations adds support-explanation counter deltas, while add_learning_occupancy raises occupancy row counts and adds evictions.

33. Score 1.00. `crates/zetesis-themelios/src/formula_ground.rs:1468-1478` (11) and `crates/zetesis-themelios/src/formula_ground.rs:1487-1497` (11). node_bound returns the purpose's node ceiling and operand_bound returns its operand ceiling, so the shared match is not one check.

34. Score 1.00. `crates/zetesis-themelios/src/formula_ground.rs:1468-1478` (11) and `crates/zetesis-themelios/src/formula_ground.rs:1498-1508` (11). node_bound returns the purpose's node ceiling and atom_bound returns its atom ceiling, so the shared match is not one check.

35. Score 1.00. `crates/zetesis-themelios/src/formula_ground.rs:1487-1497` (11) and `crates/zetesis-themelios/src/formula_ground.rs:1498-1508` (11). operand_bound returns the purpose's operand ceiling and atom_bound returns its atom ceiling, so the shared match is not one check.

36. Score 1.00. `crates/zetesis-themelios/src/formula_support/components.rs:528-537` (10) and `crates/zetesis-themelios/src/formula_support/components/patterns.rs:230-239` (10). Scalar::get resolves a scalar term and Predicate::get resolves a predicate; charging one work unit and calling resolve is only a shared lookup shape.

37. Score 1.00. `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:14-27` (14) and `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:29-42` (14). static_predicate resolves a predicate and static_pattern resolves a pattern; calling get on the static component view is only a shared lookup shape.

38. Score 1.00. `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:14-27` (14) and `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:44-57` (14). static_predicate resolves a predicate and static_filter resolves a filter; calling get on the static component view is only a shared lookup shape.

39. Score 1.00. `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:14-27` (14) and `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:59-72` (14). static_predicate resolves a predicate and static_term resolves a term; calling get on the static component view is only a shared lookup shape.

40. Score 1.00. `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:14-27` (14) and `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:83-96` (14). static_predicate resolves a predicate and static_scalar resolves a scalar; calling get on the static component view is only a shared lookup shape.

41. Score 1.00. `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:14-27` (14) and `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:112-125` (14). static_predicate resolves a predicate and static_constructor resolves a constructor; calling get on the static component view is only a shared lookup shape.

42. Score 1.00. `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:29-42` (14) and `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:44-57` (14). static_pattern resolves a pattern and static_filter resolves a filter; calling get on the static component view is only a shared lookup shape.

43. Score 1.00. `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:29-42` (14) and `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:59-72` (14). static_pattern resolves a pattern and static_term resolves a term; calling get on the static component view is only a shared lookup shape.

44. Score 1.00. `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:29-42` (14) and `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:83-96` (14). static_pattern resolves a pattern and static_scalar resolves a scalar; calling get on the static component view is only a shared lookup shape.

45. Score 1.00. `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:29-42` (14) and `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:112-125` (14). static_pattern resolves a pattern and static_constructor resolves a constructor; calling get on the static component view is only a shared lookup shape.

46. Score 1.00. `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:44-57` (14) and `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:59-72` (14). static_filter resolves a filter and static_term resolves a term; calling get on the static component view is only a shared lookup shape.

47. Score 1.00. `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:44-57` (14) and `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:83-96` (14). static_filter resolves a filter and static_scalar resolves a scalar; calling get on the static component view is only a shared lookup shape.

48. Score 1.00. `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:44-57` (14) and `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:112-125` (14). static_filter resolves a filter and static_constructor resolves a constructor; calling get on the static component view is only a shared lookup shape.

49. Score 1.00. `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:59-72` (14) and `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:83-96` (14). static_term resolves a term and static_scalar resolves a scalar; calling get on the static component view is only a shared lookup shape.

50. Score 1.00. `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:59-72` (14) and `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:112-125` (14). static_term resolves a term and static_constructor resolves a constructor; calling get on the static component view is only a shared lookup shape.

51. Score 1.00. `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:83-96` (14) and `crates/zetesis-themelios/src/formula_support/computation/static_components.rs:112-125` (14). static_scalar resolves a scalar and static_constructor resolves a constructor; calling get on the static component view is only a shared lookup shape.

52. Score 0.94. `crates/zetesis-themelios/src/formula_head_aggregate/validation.rs:161-177` (17) and `crates/zetesis-themelios/src/formula_support/term_table.rs:21-37` (17). TupleHeads::new builds a tuple-head index and TermTable::new builds a term coordinate table; leasing a header around a Binding is only a shared constructor shape.

53. Score 0.90. `crates/zetesis-themelios/src/formula_support/row_blocks/cursor_rows.rs:325-366` (42) and `crates/zetesis-themelios/src/formula_support/row_blocks/cursor_rows.rs:368-396` (29). admit_emission branches on a generated cursor between positive-atom and prime admission, while admit_producer only admits producer leaves, so the shared checked_rule calls are not one operation.

54. Score 0.87. `crates/zetesis-themelios/src/formula_ground/cache.rs:48-62` (15) and `crates/zetesis-themelios/src/formula_ground/cache.rs:216-231` (16). CoordinateMap::new builds a sorted coordinate map and Contexts::new builds aggregate context rows; leasing and observing a header is only a shared constructor shape.

55. Score 0.86. `crates/zetesis-themelios/src/formula_support/computation/atoms.rs:56-76` (21) and `crates/zetesis-themelios/src/formula_support/computation/atoms.rs:86-104` (19). atom admits a pattern through append.assigned and head_block_atom admits it through append.head_block_assigned, so the shared append-owner check is not one operation.

56. Score 0.85. `crates/zetesis-themelios/src/formula_support/keys.rs:27-36` (10) and `crates/zetesis-themelios/src/formula_support/keys.rs:38-47` (10). covered_family asks covered_inputs for binding coverage with no generated slot, while covered_with_range asks it for one generated index without bindings, so these are different coverage checks.

57. Score 0.85. `crates/zetesis-themelios/src/metadata.rs:178-192` (15) and `crates/zetesis-themelios/src/metadata/selection.rs:94-103` (10). directives builds a directive occurrence view and view builds a signature view; attaching an expected vocabulary read is only a shared constructor shape.

58. Score 0.84. `crates/zetesis-themelios/src/formula_support/computation/atoms.rs:86-104` (19) and `crates/zetesis-themelios/src/formula_support/computation/atoms.rs:144-164` (21). head_block_atom admits a head-block pattern and fact_atom admits a fact-block row, so the shared append-owner check is not one operation.

59. Score 0.83. `crates/zetesis-themelios/src/expansion.rs:370-382` (13) and `crates/zetesis-themelios/src/expansion.rs:383-395` (13). check_metadata checks the metadata-statement ceiling and check_constants checks the constant ceiling, so the shared poll-and-check shape is not one operation.

60. Score 0.83. `crates/zetesis-themelios/src/formula_support/relations.rs:1050-1078` (29) and `crates/zetesis-themelios/src/formula_support/relations.rs:1094-1121` (28). lookup_at looks up a canonical atom and lookup_key_at looks up a borrowed key; relation limits and construction-work absorption are only a shared lookup shape.

61. Score 0.82. `crates/zetesis-themelios/src/formula_support/computation/atoms.rs:56-76` (21) and `crates/zetesis-themelios/src/formula_support/computation/atoms.rs:144-164` (21). atom admits a pattern through append.assigned and fact_atom admits a fact-block row through append.fact_assigned, so the shared append-owner check is not one operation.

62. Score 0.82. `crates/zetesis-themelios/src/formula_ground/cache.rs:216-231` (16) and `crates/zetesis-themelios/src/formula_support/buffer.rs:12-25` (14). Contexts::new builds aggregate context rows and Buffer::new builds a coordinate buffer; leasing and observing a header is only a shared constructor shape.

63. Score 1.00. `crates/zetesis-validation/src/corpus_comparison/record.rs:203-213` (11) and `crates/zetesis-validation/src/corpus_comparison/record.rs:214-224` (11). gpu_exercised and outer_unsat both count cases by execution status, but they test different statuses (GpuExercised versus OuterUnsatWithoutMembership).

64. Score 0.84. `crates/zetesis-validation/src/performance/matrix/workload/bundle.rs:138-155` (18) and `crates/zetesis-validation/src/performance/matrix/workload/manifest.rs:19-33` (15). attach_bundle_manifest and attach_selection_manifest both ceiling-check a seal and store it, but one writes the bundle manifest after requiring a bundle and the other writes selection_manifest.

65. Score 0.82. `crates/zetesis-validation/src/process.rs:368-384` (17) and `crates/zetesis-validation/src/process.rs:407-418` (12). invoke_with_cancellation and invoke_supervised_with_cancellation both call start, but one passes supervised false and the other true.

66. Score 0.93. `crates/zetesis-wgpu/src/formula/device.rs:330-341` (12) and `crates/zetesis-wgpu/src/tight/device.rs:390-400` (11). Both release resident handles and retire the compute timer, but the formula clearer also clears last_submission_candidates while the tight clearer leaves attempt activity in place.

67. Score 0.93. `crates/zetesis-wgpu/src/formula/profile.rs:230-263` (34) and `crates/zetesis-wgpu/src/tight/device.rs:1386-1419` (34). Both reject a wgpu device short of a fixed limit table, but formula requires storage 24, six storage bindings, and seven group bindings, while tight requires storage 48, eight storage bindings, and nine group bindings.

68. Score 0.82. `crates/zetesis-wgpu/src/aggregate/device.rs:234-270` (37) and `crates/zetesis-wgpu/src/relation/device.rs:356-392` (37). Both reject an adapter short of a fixed limit table, but aggregate checks scratch of 4*LANES*4 and relation checks shared row flags of ROWS_PER_GROUP*4.

AMBIGUOUS count: 68.

## Release binary size

`cargo-bloat` 0.12.1 and `cargo-llvm-lines` 0.4.48, both installed with
`cargo +1.97.1 install --locked`. The compiler is `rustc` 1.97.1
(`8bab26f4f68e0e26f0bb7960be334d5b520ea452`, 2026-07-14), host
`x86_64-unknown-linux-gnu`, LLVM 22.1.6. The runs started at
2026-12-04T19:57:25Z on source
`0e2888fc689474799bf32d4a052b5100801feb8c`. At the time of this writing,
`git diff 0e2888fc689474799bf32d4a052b5100801feb8c -- crates Cargo.toml Cargo.lock`
is empty. The package is `zetesis-cli`, the binary name is `zetesis`, and the
profile is `release` (`lto = "fat"`, `codegen-units = 1` in the workspace
`Cargo.toml`). Default features are on, and `default = ["gpu"]`.

The target directory for bloat was `/tmp/survey-targets/bloat`, so this build
is not the `target/` measured after `scripts/check.sh full`.

```sh
cargo bloat --locked --release -j 2 -p zetesis-cli --bin zetesis -n 20 \
  --target-dir /tmp/survey-targets/bloat
```

That command exited 0. Its table trims function names. The same binary was
read again at 2026-12-04T20:04:05Z with `--wide` and `-j 1`, which also exited
0 and printed the names below. File size of
`/tmp/survey-targets/bloat/release/zetesis` is 28712800 bytes, mtime
2026-12-04T20:03:36Z, sha256
`a7c22affc09440f32feb8ffde29de3f8d361eb8f116c32fccbe9bc5d32179677`.

```text
 File  .text     Size             Crate Name
 0.4%   0.6% 112.9KiB themelios_program themelios_program::transform::cross_product::<alloc::vec::Vec<themelios_program::program::rule::BodyElement>>
 0.3%   0.4%  73.6KiB       zetesis_cli zetesis_cli::publication::solve::<zetesis_cli::view::session::Session<zetesis_cli::view::builtin::Builtin<&mut std::io::buffered::bufwriter::BufWriter<std::io::stdio::StdoutLock>>>, std::io::stdio::StderrLock>
 0.2%   0.3%  66.1KiB       zetesis_cli <zetesis_cli::options::Options as clap_builder::derive::Args>::augment_args
 0.2%   0.3%  53.4KiB  zetesis_ferraris <zetesis_ferraris::regions::NarrowingState<u16, zetesis_algebra::class::AnswerSetsSought, zetesis_ferraris::regions::reason_hooks::Logged>>::close_events::<zetesis_stable::ferraris::regions::BudgetQuota<zetesis_stable::budget::quota::LocalQuota>>
 0.2%   0.3%  53.4KiB  zetesis_ferraris <zetesis_ferraris::regions::NarrowingState<u32, zetesis_algebra::class::AnswerSetsSought, zetesis_ferraris::regions::reason_hooks::Logged>>::close_events::<zetesis_stable::ferraris::regions::BudgetQuota<zetesis_stable::budget::quota::LocalQuota>>
 0.2%   0.3%  53.4KiB  zetesis_ferraris <zetesis_ferraris::regions::NarrowingState<usize, zetesis_algebra::class::AnswerSetsSought, zetesis_ferraris::regions::reason_hooks::Logged>>::close_events::<zetesis_stable::ferraris::regions::BudgetQuota<zetesis_stable::budget::quota::LocalQuota>>
 0.2%   0.3%  53.4KiB  zetesis_ferraris <zetesis_ferraris::regions::NarrowingState<u16, zetesis_algebra::class::AnswerSetsSought, zetesis_ferraris::regions::reason_hooks::Logged>>::close_events::<zetesis_stable::ferraris::regions::BudgetQuota<zetesis_stable::budget::shared_budget::WorkLease>>
 0.2%   0.3%  53.4KiB  zetesis_ferraris <zetesis_ferraris::regions::NarrowingState<u32, zetesis_algebra::class::AnswerSetsSought, zetesis_ferraris::regions::reason_hooks::Logged>>::close_events::<zetesis_stable::ferraris::regions::BudgetQuota<zetesis_stable::budget::shared_budget::WorkLease>>
 0.2%   0.3%  53.4KiB  zetesis_ferraris <zetesis_ferraris::regions::NarrowingState<usize, zetesis_algebra::class::AnswerSetsSought, zetesis_ferraris::regions::reason_hooks::Logged>>::close_events::<zetesis_stable::ferraris::regions::BudgetQuota<zetesis_stable::budget::shared_budget::WorkLease>>
 0.2%   0.3%  52.5KiB  zetesis_ferraris <zetesis_ferraris::regions::NarrowingState<usize, zetesis_algebra::class::AnswerSetsSought, zetesis_ferraris::regions::minimized::hooks::Observed>>::close_events::<zetesis_stable::ferraris::regions::BudgetQuota<zetesis_stable::budget::quota::LocalQuota>>
 0.2%   0.3%  52.5KiB  zetesis_ferraris <zetesis_ferraris::regions::NarrowingState<u32, zetesis_algebra::class::AnswerSetsSought, zetesis_ferraris::regions::minimized::hooks::Observed>>::close_events::<zetesis_stable::ferraris::regions::BudgetQuota<zetesis_stable::budget::quota::LocalQuota>>
 0.2%   0.3%  52.5KiB  zetesis_ferraris <zetesis_ferraris::regions::NarrowingState<u16, zetesis_algebra::class::AnswerSetsSought, zetesis_ferraris::regions::minimized::hooks::Observed>>::close_events::<zetesis_stable::ferraris::regions::BudgetQuota<zetesis_stable::budget::quota::LocalQuota>>
 0.2%   0.3%  52.5KiB  zetesis_ferraris <zetesis_ferraris::regions::NarrowingState<usize, zetesis_algebra::class::AnswerSetsSought, zetesis_ferraris::regions::minimized::hooks::Observed>>::close_events::<zetesis_stable::ferraris::regions::BudgetQuota<zetesis_stable::budget::shared_budget::WorkLease>>
 0.2%   0.3%  52.5KiB  zetesis_ferraris <zetesis_ferraris::regions::NarrowingState<u32, zetesis_algebra::class::AnswerSetsSought, zetesis_ferraris::regions::minimized::hooks::Observed>>::close_events::<zetesis_stable::ferraris::regions::BudgetQuota<zetesis_stable::budget::shared_budget::WorkLease>>
 0.2%   0.3%  52.5KiB  zetesis_ferraris <zetesis_ferraris::regions::NarrowingState<u16, zetesis_algebra::class::AnswerSetsSought, zetesis_ferraris::regions::minimized::hooks::Observed>>::close_events::<zetesis_stable::ferraris::regions::BudgetQuota<zetesis_stable::budget::shared_budget::WorkLease>>
 0.2%   0.3%  51.9KiB  zetesis_ferraris <zetesis_ferraris::regions::NarrowingState<usize>>::close_events::<zetesis_stable::ferraris::regions::BudgetQuota<zetesis_stable::budget::quota::LocalQuota>>
 0.2%   0.3%  51.9KiB  zetesis_ferraris <zetesis_ferraris::regions::NarrowingState<usize>>::close_events::<zetesis_stable::ferraris::regions::BudgetQuota<zetesis_stable::budget::shared_budget::WorkLease>>
 0.2%   0.3%  51.9KiB  zetesis_ferraris <zetesis_ferraris::regions::NarrowingState<u16>>::close_events::<zetesis_stable::ferraris::regions::BudgetQuota<zetesis_stable::budget::quota::LocalQuota>>
 0.2%   0.3%  51.9KiB  zetesis_ferraris <zetesis_ferraris::regions::NarrowingState<u16>>::close_events::<zetesis_stable::ferraris::regions::BudgetQuota<zetesis_stable::budget::shared_budget::WorkLease>>
 0.2%   0.3%  51.9KiB  zetesis_ferraris <zetesis_ferraris::regions::NarrowingState<u32>>::close_events::<zetesis_stable::ferraris::regions::BudgetQuota<zetesis_stable::budget::quota::LocalQuota>>
66.1%  93.7%  18.1MiB                   And 14564 smaller methods. Use -n N to show more.
70.6% 100.0%  19.3MiB                   .text section size, the file size is 27.4MiB
```

```sh
cargo bloat --locked --release -j 2 -p zetesis-cli --bin zetesis --crates -n 0 \
  --target-dir /tmp/survey-targets/bloat
```

That command exited 0. Its output, including the tool's own note:

```text
 File  .text     Size Crate
17.4%  24.7%   4.8MiB zetesis_themelios
13.9%  19.7%   3.8MiB zetesis_ferraris
10.1%  14.3%   2.8MiB std
 5.4%   7.6%   1.5MiB themelios_program
 4.3%   6.0%   1.2MiB naga
 2.9%   4.2% 824.8KiB zetesis_core
 2.1%   3.0% 588.5KiB zetesis_cli
 1.9%   2.7% 543.9KiB wgpu_core
 1.9%   2.7% 541.2KiB zetesis_validation
 1.4%   1.9% 384.1KiB zetesis_stable
 0.9%   1.3% 263.1KiB clap_builder
 0.9%   1.3% 259.7KiB themelios_analysis
 0.9%   1.3% 255.8KiB wgpu_hal
 0.9%   1.3% 249.4KiB serde_json
 0.9%   1.3% 247.8KiB zetesis_solve
 0.7%   1.0% 205.9KiB zetesis_wgpu
 0.6%   0.8% 158.8KiB serde_core
 0.4%   0.5% 106.8KiB themelios_syntax
 0.3%   0.4%  83.6KiB wgpu
 0.3%   0.4%  76.3KiB zetesis_algebra
 0.2%   0.3%  68.7KiB zetesis_domain
 0.2%   0.3%  64.1KiB rayon_core
 0.2%   0.3%  52.9KiB zetesis_objective
 0.2%   0.2%  43.9KiB ash
 0.1%   0.2%  30.4KiB codespan_reporting
 0.1%   0.1%  26.8KiB themelios_base
 0.1%   0.1%  25.4KiB hashbrown
 0.1%   0.1%  17.9KiB gpu_allocator
 0.1%   0.1%  17.0KiB wgpu_types
 0.1%   0.1%  15.5KiB zetesis_presentation
 0.1%   0.1%  15.2KiB autocfg
 0.1%   0.1%  14.7KiB smallvec
 0.1%   0.1%  14.1KiB [Unknown]
 0.0%   0.1%  13.2KiB proc_macro2
 0.0%   0.1%  12.4KiB sha2
 0.0%   0.1%  12.1KiB heck
 0.0%   0.0%   7.7KiB rayon
 0.0%   0.0%   7.5KiB zetesis_backend
 0.0%   0.0%   6.8KiB pollster
 0.0%   0.0%   6.8KiB tempfile
 0.0%   0.0%   6.1KiB parking_lot
 0.0%   0.0%   6.0KiB libm
 0.0%   0.0%   5.6KiB serde
 0.0%   0.0%   5.5KiB indexmap
 0.0%   0.0%   5.4KiB memchr
 0.0%   0.0%   5.0KiB crossbeam_epoch
 0.0%   0.0%   4.7KiB rowan
 0.0%   0.0%   4.4KiB arrayvec
 0.0%   0.0%   3.2KiB crossbeam_deque
 0.0%   0.0%   3.2KiB raw_window_handle
 0.0%   0.0%   2.8KiB signal_hook
 0.0%   0.0%   2.7KiB strsim
 0.0%   0.0%   2.6KiB libloading
 0.0%   0.0%   2.5KiB anstream
 0.0%   0.0%   2.4KiB half
 0.0%   0.0%   2.3KiB zetesis_telemetry
 0.0%   0.0%   2.3KiB signal_hook_registry
 0.0%   0.0%   2.0KiB itoa
 0.0%   0.0%   1.8KiB parking_lot_core
 0.0%   0.0%   1.6KiB anstyle
 0.0%   0.0%   1.5KiB version_check
 0.0%   0.0%   1.5KiB litrs
 0.0%   0.0%   1.2KiB unicode_width
 0.0%   0.0%   1.2KiB zmij
 0.0%   0.0%   1.1KiB zetesis
 0.0%   0.0%   1.1KiB foldhash
 0.0%   0.0%   1.0KiB wgpu_naga_bridge
 0.0%   0.0%     935B bit_set
 0.0%   0.0%     841B clap_lex
 0.0%   0.0%     814B rustix
 0.0%   0.0%     798B syn
 0.0%   0.0%     650B getrandom
 0.0%   0.0%     530B digest
 0.0%   0.0%     492B fastrand
 0.0%   0.0%     401B naga_types
 0.0%   0.0%     341B __rustc
 0.0%   0.0%     127B bit_vec
 0.0%   0.0%      28B crossbeam_utils
70.6% 100.0%  19.3MiB .text section size, the file size is 27.4MiB

Note: numbers above are a result of guesswork. They are not 100% correct and never will be.
```

`cargo llvm-lines` does not link the binary it counts. After the command,
`find /tmp/survey-targets/llvm-lines/release -type f -name zetesis` printed
nothing. The target directory was `/tmp/survey-targets/llvm-lines`.

```sh
cargo llvm-lines --locked --release -j 2 -p zetesis-cli --bin zetesis \
  --target-dir /tmp/survey-targets/llvm-lines
```

Exit 0. Finished 2026-12-04T20:08:49Z. The report has 27227 lines. The total
and the first 20 functions:

```text
  Lines                  Copies               Function name
  -----                  ------               -------------
  5242019                30907                (TOTAL)
    22011 (0.4%,  0.4%)      1 (0.0%,  0.0%)  themelios_program[f5fc49c704c05825]::transform::cross_product::<alloc[24b8200b0946867]::vec::Vec<themelios_program[f5fc49c704c05825]::program::rule::BodyElement>>
    11035 (0.2%,  0.6%)      1 (0.0%,  0.0%)  wgpu_core[251d5ea362dbea38]::command::render::encode_render_pass
    10340 (0.2%,  0.8%)      1 (0.0%,  0.0%)  <zetesis_ferraris[8425221fd3da5444]::regions::NarrowingState<u16, zetesis_algebra[16d5bc721da8fe86]::class::AnswerSetsSought, zetesis_ferraris[8425221fd3da5444]::regions::reason_hooks::Probe>>::close_events::<zetesis_stable[b63fdbd93ec913ce]::ferraris::regions::BudgetQuota<zetesis_stable[b63fdbd93ec913ce]::budget::quota::LocalQuota>>
    10340 (0.2%,  1.0%)      1 (0.0%,  0.0%)  <zetesis_ferraris[8425221fd3da5444]::regions::NarrowingState<u16, zetesis_algebra[16d5bc721da8fe86]::class::AnswerSetsSought, zetesis_ferraris[8425221fd3da5444]::regions::reason_hooks::Probe>>::close_events::<zetesis_stable[b63fdbd93ec913ce]::ferraris::regions::BudgetQuota<zetesis_stable[b63fdbd93ec913ce]::budget::shared_budget::WorkLease>>
    10340 (0.2%,  1.2%)      1 (0.0%,  0.0%)  <zetesis_ferraris[8425221fd3da5444]::regions::NarrowingState<u32, zetesis_algebra[16d5bc721da8fe86]::class::AnswerSetsSought, zetesis_ferraris[8425221fd3da5444]::regions::reason_hooks::Probe>>::close_events::<zetesis_stable[b63fdbd93ec913ce]::ferraris::regions::BudgetQuota<zetesis_stable[b63fdbd93ec913ce]::budget::quota::LocalQuota>>
    10340 (0.2%,  1.4%)      1 (0.0%,  0.0%)  <zetesis_ferraris[8425221fd3da5444]::regions::NarrowingState<u32, zetesis_algebra[16d5bc721da8fe86]::class::AnswerSetsSought, zetesis_ferraris[8425221fd3da5444]::regions::reason_hooks::Probe>>::close_events::<zetesis_stable[b63fdbd93ec913ce]::ferraris::regions::BudgetQuota<zetesis_stable[b63fdbd93ec913ce]::budget::shared_budget::WorkLease>>
    10338 (0.2%,  1.6%)      1 (0.0%,  0.0%)  <zetesis_ferraris[8425221fd3da5444]::regions::NarrowingState<usize, zetesis_algebra[16d5bc721da8fe86]::class::AnswerSetsSought, zetesis_ferraris[8425221fd3da5444]::regions::reason_hooks::Probe>>::close_events::<zetesis_stable[b63fdbd93ec913ce]::ferraris::regions::BudgetQuota<zetesis_stable[b63fdbd93ec913ce]::budget::quota::LocalQuota>>
    10338 (0.2%,  1.8%)      1 (0.0%,  0.0%)  <zetesis_ferraris[8425221fd3da5444]::regions::NarrowingState<usize, zetesis_algebra[16d5bc721da8fe86]::class::AnswerSetsSought, zetesis_ferraris[8425221fd3da5444]::regions::reason_hooks::Probe>>::close_events::<zetesis_stable[b63fdbd93ec913ce]::ferraris::regions::BudgetQuota<zetesis_stable[b63fdbd93ec913ce]::budget::shared_budget::WorkLease>>
    10034 (0.2%,  2.0%)      1 (0.0%,  0.0%)  <zetesis_ferraris[8425221fd3da5444]::regions::NarrowingState<u16, zetesis_algebra[16d5bc721da8fe86]::class::AnswerSetsSought, zetesis_ferraris[8425221fd3da5444]::regions::minimized::hooks::Observed>>::close_events::<zetesis_stable[b63fdbd93ec913ce]::ferraris::regions::BudgetQuota<zetesis_stable[b63fdbd93ec913ce]::budget::quota::LocalQuota>>
    10034 (0.2%,  2.2%)      1 (0.0%,  0.0%)  <zetesis_ferraris[8425221fd3da5444]::regions::NarrowingState<u16, zetesis_algebra[16d5bc721da8fe86]::class::AnswerSetsSought, zetesis_ferraris[8425221fd3da5444]::regions::minimized::hooks::Observed>>::close_events::<zetesis_stable[b63fdbd93ec913ce]::ferraris::regions::BudgetQuota<zetesis_stable[b63fdbd93ec913ce]::budget::shared_budget::WorkLease>>
    10034 (0.2%,  2.4%)      1 (0.0%,  0.0%)  <zetesis_ferraris[8425221fd3da5444]::regions::NarrowingState<u32, zetesis_algebra[16d5bc721da8fe86]::class::AnswerSetsSought, zetesis_ferraris[8425221fd3da5444]::regions::minimized::hooks::Observed>>::close_events::<zetesis_stable[b63fdbd93ec913ce]::ferraris::regions::BudgetQuota<zetesis_stable[b63fdbd93ec913ce]::budget::quota::LocalQuota>>
    10034 (0.2%,  2.6%)      1 (0.0%,  0.0%)  <zetesis_ferraris[8425221fd3da5444]::regions::NarrowingState<u32, zetesis_algebra[16d5bc721da8fe86]::class::AnswerSetsSought, zetesis_ferraris[8425221fd3da5444]::regions::minimized::hooks::Observed>>::close_events::<zetesis_stable[b63fdbd93ec913ce]::ferraris::regions::BudgetQuota<zetesis_stable[b63fdbd93ec913ce]::budget::shared_budget::WorkLease>>
    10031 (0.2%,  2.8%)      1 (0.0%,  0.0%)  <zetesis_ferraris[8425221fd3da5444]::regions::NarrowingState<usize, zetesis_algebra[16d5bc721da8fe86]::class::AnswerSetsSought, zetesis_ferraris[8425221fd3da5444]::regions::minimized::hooks::Observed>>::close_events::<zetesis_stable[b63fdbd93ec913ce]::ferraris::regions::BudgetQuota<zetesis_stable[b63fdbd93ec913ce]::budget::quota::LocalQuota>>
    10031 (0.2%,  3.0%)      1 (0.0%,  0.0%)  <zetesis_ferraris[8425221fd3da5444]::regions::NarrowingState<usize, zetesis_algebra[16d5bc721da8fe86]::class::AnswerSetsSought, zetesis_ferraris[8425221fd3da5444]::regions::minimized::hooks::Observed>>::close_events::<zetesis_stable[b63fdbd93ec913ce]::ferraris::regions::BudgetQuota<zetesis_stable[b63fdbd93ec913ce]::budget::shared_budget::WorkLease>>
     9974 (0.2%,  3.2%)      1 (0.0%,  0.0%)  <zetesis_ferraris[8425221fd3da5444]::regions::NarrowingState<u16>>::close_events::<zetesis_stable[b63fdbd93ec913ce]::ferraris::regions::BudgetQuota<zetesis_stable[b63fdbd93ec913ce]::budget::quota::LocalQuota>>
     9974 (0.2%,  3.3%)      1 (0.0%,  0.1%)  <zetesis_ferraris[8425221fd3da5444]::regions::NarrowingState<u16>>::close_events::<zetesis_stable[b63fdbd93ec913ce]::ferraris::regions::BudgetQuota<zetesis_stable[b63fdbd93ec913ce]::budget::shared_budget::WorkLease>>
     9974 (0.2%,  3.5%)      1 (0.0%,  0.1%)  <zetesis_ferraris[8425221fd3da5444]::regions::NarrowingState<u32>>::close_events::<zetesis_stable[b63fdbd93ec913ce]::ferraris::regions::BudgetQuota<zetesis_stable[b63fdbd93ec913ce]::budget::quota::LocalQuota>>
     9974 (0.2%,  3.7%)      1 (0.0%,  0.1%)  <zetesis_ferraris[8425221fd3da5444]::regions::NarrowingState<u32>>::close_events::<zetesis_stable[b63fdbd93ec913ce]::ferraris::regions::BudgetQuota<zetesis_stable[b63fdbd93ec913ce]::budget::shared_budget::WorkLease>>
     9971 (0.2%,  3.9%)      1 (0.0%,  0.1%)  <zetesis_ferraris[8425221fd3da5444]::regions::NarrowingState<usize>>::close_events::<zetesis_stable[b63fdbd93ec913ce]::ferraris::regions::BudgetQuota<zetesis_stable[b63fdbd93ec913ce]::budget::quota::LocalQuota>>
     9971 (0.2%,  4.1%)      1 (0.0%,  0.1%)  <zetesis_ferraris[8425221fd3da5444]::regions::NarrowingState<usize>>::close_events::<zetesis_stable[b63fdbd93ec913ce]::ferraris::regions::BudgetQuota<zetesis_stable[b63fdbd93ec913ce]::budget::shared_budget::WorkLease>>
```

## Other Ruling 3 measurements

CRAP scores, the rustdoc-JSON public API listing, `cargo udeps`, and
`target/` size after `scripts/check.sh full` are not in this revision of
the file. The macOS `target/` row stays blank until Forge fills it from
gregory-mac.

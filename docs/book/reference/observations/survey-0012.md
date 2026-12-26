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
| 0.86 | mechanism | `crates/zetesis-objective/src/condition.rs:437-448` (12) | `crates/zetesis-objective/src/program/admission.rs:386-397` (12) | Both map `InternFailure<Infallible>` onto catalog::Error by the same variant arms, and the condition side wraps that result in ConditionError::Storage. |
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

## Public API

`rustc` 1.97.1 (`8bab26f4f68e0e26f0bb7960be334d5b520ea452`, 2026-07-14),
invoked as `cargo +1.97.1 rustdoc` with `RUSTC_BOOTSTRAP=1`. Started
2026-12-04T20:30:42Z at git HEAD `c99e557b4aa2d3629f4f9a7c5e9c38b2f5a791e4`.
`git diff 0e2888fc689474799bf32d4a052b5100801feb8c -- crates Cargo.toml Cargo.lock`
was empty at the start. Finished 2026-12-04T20:32:24Z. A docs-only commit,
`afabbe336ad30fac264942ac736bdb882ea0427f`, landed during the run; it does not
change `crates/`, `Cargo.toml` or `Cargo.lock`.

The command, with `<package>` each workspace library, was:

```sh
RUSTC_BOOTSTRAP=1 CARGO_TARGET_DIR=/tmp/survey-targets/rustdoc \
  cargo +1.97.1 rustdoc --locked --all-features -j 2 -p <package> --lib -- \
  -Z unstable-options --output-format json
```

Every package exited 0. JSON files are
`/tmp/survey-targets/rustdoc/doc/<package>.json`, with hyphens in the package
name written as underscores. A row is a `paths` entry whose `crate_id` is 0
and whose `index` item has `visibility` equal to `public`. The four crates
named by ruling 0008 are listed first. The remaining workspace libraries
follow, including `zetesis-facade-consumer`.

### The four 0008 crates


#### `zetesis`

Exit 0. `format_version` 57, `crate_version` 0.9.0, `includes_private` False, public items 11.

| Kind | Path | Span |
| --- | --- | --- |
| module | `zetesis` | `crates/zetesis/src/lib.rs:1` |
| macro | `zetesis::atom` | `crates/zetesis/src/lib.rs:81` |
| macro | `zetesis::constraint` | `crates/zetesis/src/lib.rs:114` |
| macro | `zetesis::external` | `crates/zetesis/src/lib.rs:158` |
| macro | `zetesis::fact` | `crates/zetesis/src/lib.rs:92` |
| macro | `zetesis::maximize` | `crates/zetesis/src/lib.rs:136` |
| macro | `zetesis::minimize` | `crates/zetesis/src/lib.rs:125` |
| module | `zetesis::prelude` | `crates/zetesis/src/lib.rs:61` |
| macro | `zetesis::program` | `crates/zetesis/src/lib.rs:175` |
| macro | `zetesis::rule` | `crates/zetesis/src/lib.rs:103` |
| macro | `zetesis::show` | `crates/zetesis/src/lib.rs:147` |

#### `zetesis-solve`

Exit 0. `format_version` 57, `crate_version` 0.9.0, `includes_private` False, public items 79.

| Kind | Path | Span |
| --- | --- | --- |
| module | `zetesis_solve` | `crates/zetesis-solve/src/lib.rs:1` |
| enum | `zetesis_solve::batch_executor::ExecutorError` | `crates/zetesis-solve/src/batch_executor.rs:137` |
| enum | `zetesis_solve::completion::Completion` | `crates/zetesis-solve/src/completion.rs:8` |
| enum | `zetesis_solve::completion::Interruption` | `crates/zetesis-solve/src/completion.rs:79` |
| enum | `zetesis_solve::completion::SearchState` | `crates/zetesis-solve/src/completion.rs:25` |
| struct | `zetesis_solve::completion_accounting::CompletionAccounting` | `crates/zetesis-solve/src/completion_accounting.rs:5` |
| struct | `zetesis_solve::error::FailureParts` | `crates/zetesis-solve/src/error.rs:187` |
| enum | `zetesis_solve::error::SolveError` | `crates/zetesis-solve/src/error.rs:9` |
| struct | `zetesis_solve::error::SolveFailure` | `crates/zetesis-solve/src/error.rs:146` |
| enum | `zetesis_solve::execution_observation::ExecutionObservation` | `crates/zetesis-solve/src/execution_observation.rs:43` |
| trait | `zetesis_solve::execution_observation::ExecutionObserver` | `crates/zetesis-solve/src/execution_observation.rs:200` |
| struct | `zetesis_solve::execution_observation::StreamedConstraints` | `crates/zetesis-solve/src/execution_observation.rs:11` |
| struct | `zetesis_solve::execution_resources::ExecutionResources` | `crates/zetesis-solve/src/execution_resources.rs:29` |
| struct | `zetesis_solve::formula_execution::FormulaDeviceLimits` | `crates/zetesis-solve/src/formula_execution.rs:21` |
| struct | `zetesis_solve::formula_execution::FormulaExecutionStatistics` | `crates/zetesis-solve/src/formula_execution.rs:157` |
| struct | `zetesis_solve::formula_execution::FormulaResidualStatistics` | `crates/zetesis-solve/src/formula_execution.rs:41` |
| enum | `zetesis_solve::formula_execution::GpuLookahead` | `crates/zetesis-solve/src/formula_execution.rs:271` |
| enum | `zetesis_solve::formula_execution::GpuLookaheadDeclined` | `crates/zetesis-solve/src/formula_execution.rs:283` |
| struct | `zetesis_solve::formula_execution::TightRouteStatistics` | `crates/zetesis-solve/src/formula_execution.rs:66` |
| enum | `zetesis_solve::formula_execution::TightUpdateAvailability` | `crates/zetesis-solve/src/formula_execution.rs:84` |
| struct | `zetesis_solve::formula_execution::TightUpdateStatistics` | `crates/zetesis-solve/src/formula_execution.rs:141` |
| enum | `zetesis_solve::grounding::GroundedFormula` | `crates/zetesis-solve/src/grounding.rs:109` |
| enum | `zetesis_solve::grounding::PreparedExecution` | `crates/zetesis-solve/src/grounding.rs:23` |
| function | `zetesis_solve::grounding::ground_bundle` | `crates/zetesis-solve/src/grounding.rs:178` |
| function | `zetesis_solve::grounding::ground_formula` | `crates/zetesis-solve/src/grounding.rs:149` |
| function | `zetesis_solve::grounding::prepare_bundle_execution` | `crates/zetesis-solve/src/grounding.rs:88` |
| function | `zetesis_solve::grounding::prepare_formula_execution` | `crates/zetesis-solve/src/grounding.rs:64` |
| struct | `zetesis_solve::grounding_timing::GroundingMeasurement` | `crates/zetesis-solve/src/grounding_timing.rs:12` |
| struct | `zetesis_solve::grounding_timing::GroundingTimings` | `crates/zetesis-solve/src/grounding_timing.rs:53` |
| struct | `zetesis_solve::hybrid_session::HybridExecutionStatistics` | `crates/zetesis-solve/src/hybrid_session.rs:32` |
| struct | `zetesis_solve::measurements::MeasurementSpan` | `crates/zetesis-solve/src/measurements.rs:146` |
| struct | `zetesis_solve::measurements::SolveMeasurements` | `crates/zetesis-solve/src/measurements.rs:37` |
| struct | `zetesis_solve::model_construction::ModelConstructionStatistics` | `crates/zetesis-solve/src/model_construction.rs:55` |
| enum | `zetesis_solve::model_construction::ModelConstructionStop` | `crates/zetesis-solve/src/model_construction.rs:15` |
| struct | `zetesis_solve::optimization::Optimization` | `crates/zetesis-solve/src/optimization.rs:19` |
| enum | `zetesis_solve::optimization::OptimizationStop` | `crates/zetesis-solve/src/optimization.rs:41` |
| struct | `zetesis_solve::phase_timing::PhaseTimings` | `crates/zetesis-solve/src/phase_timing.rs:93` |
| enum | `zetesis_solve::phase_timing::SolvePhase` | `crates/zetesis-solve/src/phase_timing.rs:12` |
| enum | `zetesis_solve::policy::GpuBatching` | `crates/zetesis-solve/src/policy.rs:10` |
| enum | `zetesis_solve::policy::Grounder` | `crates/zetesis-solve/src/policy.rs:79` |
| enum | `zetesis_solve::policy::LearningSwitch` | `crates/zetesis-solve/src/policy.rs:131` |
| enum | `zetesis_solve::policy::OptimumSearch` | `crates/zetesis-solve/src/policy.rs:45` |
| enum | `zetesis_solve::policy::Oracle` | `crates/zetesis-solve/src/policy.rs:108` |
| enum | `zetesis_solve::projective::ProjectiveError` | `crates/zetesis-solve/src/projective.rs:51` |
| struct | `zetesis_solve::projective::ProjectiveLimits` | `crates/zetesis-solve/src/projective.rs:14` |
| enum | `zetesis_solve::projective::ProjectiveResource` | `crates/zetesis-solve/src/projective.rs:40` |
| struct | `zetesis_solve::projective::ProjectiveStatistics` | `crates/zetesis-solve/src/projective.rs:96` |
| struct | `zetesis_solve::residual_handovers::ResidualHandoverAttempt` | `crates/zetesis-solve/src/residual_handovers.rs:58` |
| struct | `zetesis_solve::residual_handovers::ResidualHandoverByReason` | `crates/zetesis-solve/src/residual_handovers.rs:99` |
| struct | `zetesis_solve::residual_handovers::ResidualHandoverStatistics` | `crates/zetesis-solve/src/residual_handovers.rs:15` |
| struct | `zetesis_solve::residual_handovers::ResidualReasonSearch` | `crates/zetesis-solve/src/residual_handovers.rs:111` |
| struct | `zetesis_solve::residual_handovers::ResidualSearchStatistics` | `crates/zetesis-solve/src/residual_handovers.rs:85` |
| enum | `zetesis_solve::residual_handovers::sampling::ResidualQuantiles` | `crates/zetesis-solve/src/residual_handovers/sampling.rs:15` |
| struct | `zetesis_solve::residual_handovers::sampling::ResidualRunSamples` | `crates/zetesis-solve/src/residual_handovers/sampling.rs:88` |
| struct | `zetesis_solve::residual_handovers::sampling::ResidualSampleGroup` | `crates/zetesis-solve/src/residual_handovers/sampling.rs:50` |
| struct | `zetesis_solve::residual_handovers::sampling::ResidualSampleMetric` | `crates/zetesis-solve/src/residual_handovers/sampling.rs:28` |
| struct | `zetesis_solve::residual_handovers::sampling::ResidualSamplePopulation` | `crates/zetesis-solve/src/residual_handovers/sampling.rs:76` |
| struct | `zetesis_solve::resources::Resources` | `crates/zetesis-solve/src/resources.rs:38` |
| enum | `zetesis_solve::semantic_outcome::AnswerSelection` | `crates/zetesis-solve/src/semantic_outcome.rs:13` |
| struct | `zetesis_solve::semantic_outcome::SemanticOutcome` | `crates/zetesis-solve/src/semantic_outcome.rs:27` |
| struct | `zetesis_solve::session::AnswerSet` | `crates/zetesis-solve/src/session.rs:277` |
| enum | `zetesis_solve::session::Original` | `crates/zetesis-solve/src/session.rs:232` |
| struct | `zetesis_solve::session::PreparedInput` | `crates/zetesis-solve/src/session.rs:56` |
| enum | `zetesis_solve::session::PreparedProfile` | `crates/zetesis-solve/src/session.rs:33` |
| struct | `zetesis_solve::session::Session` | `crates/zetesis-solve/src/session.rs:584` |
| struct | `zetesis_solve::session::SessionBuilder` | `crates/zetesis-solve/src/session.rs:324` |
| type_alias | `zetesis_solve::session::SessionModel` | `crates/zetesis-solve/src/session.rs:308` |
| struct | `zetesis_solve::solve_config::SolveConfig` | `crates/zetesis-solve/src/solve_config.rs:11` |
| struct | `zetesis_solve::terminal_session::TerminalExecutionStatistics` | `crates/zetesis-solve/src/terminal_session.rs:29` |
| struct | `zetesis_solve::world_view::WorldView` | `crates/zetesis-solve/src/world_view.rs:204` |
| enum | `zetesis_solve::world_view::WorldViewError` | `crates/zetesis-solve/src/world_view.rs:53` |
| struct | `zetesis_solve::world_view::WorldViewFailure` | `crates/zetesis-solve/src/world_view.rs:108` |
| struct | `zetesis_solve::world_view::WorldViewFailureParts` | `crates/zetesis-solve/src/world_view.rs:120` |
| struct | `zetesis_solve::world_view::WorldViewLimits` | `crates/zetesis-solve/src/world_view.rs:25` |
| enum | `zetesis_solve::world_view::fold::QueryAnswer` | `crates/zetesis-solve/src/world_view/fold.rs:26` |
| struct | `zetesis_solve::world_view::fold::WorldViewDecision` | `crates/zetesis-solve/src/world_view/fold.rs:76` |
| enum | `zetesis_solve::world_view::fold::WorldViewDecisionError` | `crates/zetesis-solve/src/world_view/fold.rs:110` |
| struct | `zetesis_solve::world_view::fold::WorldViewDecisionFailure` | `crates/zetesis-solve/src/world_view/fold.rs:151` |
| enum | `zetesis_solve::world_view::fold::WorldViewVerdict` | `crates/zetesis-solve/src/world_view/fold.rs:38` |

#### `zetesis-engine`

Exit 0. `format_version` 57, `crate_version` 0.9.0, `includes_private` False, public items 7.

| Kind | Path | Span |
| --- | --- | --- |
| module | `zetesis_engine` | `crates/zetesis-engine/src/lib.rs:1` |
| struct | `zetesis_engine::backend::Solver` | `crates/zetesis-engine/src/backend.rs:33` |
| struct | `zetesis_engine::config::Config` | `crates/zetesis-engine/src/config.rs:36` |
| enum | `zetesis_engine::config::Grounder` | `crates/zetesis-engine/src/config.rs:15` |
| enum | `zetesis_engine::model::OutputError` | `crates/zetesis-engine/src/model.rs:160` |
| struct | `zetesis_engine::model::OutputLimits` | `crates/zetesis-engine/src/model.rs:29` |
| enum | `zetesis_engine::model::SymbolStop` | `crates/zetesis-engine/src/model.rs:126` |

#### `zetesis-cli`

Exit 0. `format_version` 57, `crate_version` 0.9.0, `includes_private` False, public items 57.

| Kind | Path | Span |
| --- | --- | --- |
| module | `zetesis_cli` | `crates/zetesis-cli/src/lib.rs:1` |
| enum | `zetesis_cli::command::Invocation` | `crates/zetesis-cli/src/command.rs:21` |
| function | `zetesis_cli::devices::devices` | `crates/zetesis-cli/src/devices.rs:18` |
| struct | `zetesis_cli::driver::Report` | `crates/zetesis-cli/src/driver.rs:20` |
| enum | `zetesis_cli::driver::RunError` | `crates/zetesis-cli/src/driver.rs:67` |
| function | `zetesis_cli::driver::publish_prepared` | `crates/zetesis-cli/src/driver.rs:744` |
| function | `zetesis_cli::driver::run` | `crates/zetesis-cli/src/driver.rs:386` |
| function | `zetesis_cli::driver::run_bundle_detailed_with_diagnostics` | `crates/zetesis-cli/src/driver.rs:554` |
| function | `zetesis_cli::driver::run_bundle_finalized_with_diagnostics` | `crates/zetesis-cli/src/driver.rs:573` |
| function | `zetesis_cli::driver::run_bundle_with_diagnostics` | `crates/zetesis-cli/src/driver.rs:534` |
| function | `zetesis_cli::driver::run_bundle_with_renderer` | `crates/zetesis-cli/src/driver.rs:684` |
| function | `zetesis_cli::driver::run_detailed` | `crates/zetesis-cli/src/driver.rs:426` |
| function | `zetesis_cli::driver::run_detailed_with_diagnostics` | `crates/zetesis-cli/src/driver.rs:446` |
| function | `zetesis_cli::driver::run_finalized` | `crates/zetesis-cli/src/driver.rs:466` |
| function | `zetesis_cli::driver::run_finalized_with_diagnostics` | `crates/zetesis-cli/src/driver.rs:481` |
| function | `zetesis_cli::driver::run_with_diagnostics` | `crates/zetesis-cli/src/driver.rs:407` |
| function | `zetesis_cli::driver::run_with_renderer` | `crates/zetesis-cli/src/driver.rs:630` |
| struct | `zetesis_cli::failure::PartialReport` | `crates/zetesis-cli/src/failure.rs:10` |
| struct | `zetesis_cli::failure::RunFailure` | `crates/zetesis-cli/src/failure.rs:54` |
| struct | `zetesis_cli::finalized::Publication` | `crates/zetesis-cli/src/finalized.rs:9` |
| struct | `zetesis_cli::finalized::PublicationFailure` | `crates/zetesis-cli/src/finalized.rs:60` |
| enum | `zetesis_cli::finalized::PublicationOutcome` | `crates/zetesis-cli/src/finalized.rs:287` |
| enum | `zetesis_cli::finalized::PublicationPhase` | `crates/zetesis-cli/src/finalized.rs:203` |
| struct | `zetesis_cli::finalized::PublicationReport` | `crates/zetesis-cli/src/finalized.rs:28` |
| struct | `zetesis_cli::finalized::PublicationStop` | `crates/zetesis-cli/src/finalized.rs:214` |
| struct | `zetesis_cli::finalized::StoppedPublication` | `crates/zetesis-cli/src/finalized.rs:341` |
| enum | `zetesis_cli::options::Command` | `crates/zetesis-cli/src/options.rs:17` |
| struct | `zetesis_cli::options::HiddenDisable` | `crates/zetesis-cli/src/options.rs:212` |
| struct | `zetesis_cli::options::Options` | `crates/zetesis-cli/src/options.rs:33` |
| function | `zetesis_cli::process::entry` | `crates/zetesis-cli/src/process.rs:20` |
| module | `zetesis_cli::statistics_view` | `crates/zetesis-cli/src/statistics_view.rs:1` |
| struct | `zetesis_cli::statistics_view::Statistics` | `crates/zetesis-cli/src/statistics_view.rs:23` |
| enum | `zetesis_cli::statistics_view::StatisticsView` | `crates/zetesis-cli/src/statistics_view.rs:14` |
| module | `zetesis_cli::testing` | `crates/zetesis-cli/src/testing.rs:1` |
| struct | `zetesis_cli::testing::BackendOptions` | `crates/zetesis-cli/src/testing.rs:78` |
| enum | `zetesis_cli::testing::Completion` | `crates/zetesis-cli/src/testing.rs:96` |
| struct | `zetesis_cli::testing::CorpusOptions` | `crates/zetesis-cli/src/testing.rs:54` |
| enum | `zetesis_cli::testing::Error` | `crates/zetesis-cli/src/testing.rs:105` |
| struct | `zetesis_cli::testing::ProcessOptions` | `crates/zetesis-cli/src/testing.rs:43` |
| enum | `zetesis_cli::testing::TestCommand` | `crates/zetesis-cli/src/testing.rs:14` |
| struct | `zetesis_cli::testing::ViewOptions` | `crates/zetesis-cli/src/testing.rs:25` |
| function | `zetesis_cli::testing::execute` | `crates/zetesis-cli/src/testing.rs:196` |
| function | `zetesis_cli::testing::execute_with_cancellation` | `crates/zetesis-cli/src/testing.rs:220` |
| struct | `zetesis_cli::testing::scalability::ScalabilityOptions` | `crates/zetesis-cli/src/testing/scalability.rs:18` |
| trait | `zetesis_cli::view::AnswerRenderer` | `crates/zetesis-cli/src/view.rs:187` |
| struct | `zetesis_cli::view::AnswerView` | `crates/zetesis-cli/src/view.rs:76` |
| struct | `zetesis_cli::view::PublicationConfig` | `crates/zetesis-cli/src/view.rs:36` |
| enum | `zetesis_cli::view::PublicationMode` | `crates/zetesis-cli/src/view.rs:22` |
| struct | `zetesis_cli::view::PublicationView` | `crates/zetesis-cli/src/view.rs:122` |
| enum | `zetesis_cli::view::SummaryDelivery` | `crates/zetesis-cli/src/view.rs:111` |
| enum | `zetesis_cli::view::SummaryStage` | `crates/zetesis-cli/src/view.rs:99` |
| enum | `zetesis_cli::view::configuration::BackendView` | `crates/zetesis-cli/src/view/configuration.rs:27` |
| struct | `zetesis_cli::view::configuration::ConfigurationView` | `crates/zetesis-cli/src/view/configuration.rs:48` |
| enum | `zetesis_cli::view::configuration::GroundingDisplay` | `crates/zetesis-cli/src/view/configuration.rs:12` |
| struct | `zetesis_cli::view::count::CountRenderer` | `crates/zetesis-cli/src/view/count.rs:14` |
| struct | `zetesis_cli::view::human::HumanRenderer` | `crates/zetesis-cli/src/view/human.rs:21` |
| struct | `zetesis_cli::view::json::JsonRenderer` | `crates/zetesis-cli/src/view/json.rs:14` |

### Every other workspace crate

#### `zetesis-algebra`

Exit 0. `format_version` 57, `crate_version` 0.9.0, `includes_private` False, public items 101.

| Kind | Path | Span |
| --- | --- | --- |
| module | `zetesis_algebra` | `crates/zetesis-algebra/src/lib.rs:1` |
| struct | `zetesis_algebra::cancellation::Cancellation` | `crates/zetesis-algebra/src/cancellation.rs:853` |
| struct | `zetesis_algebra::cancellation::CancellationPoll` | `crates/zetesis-algebra/src/cancellation.rs:939` |
| enum | `zetesis_algebra::cancellation::ChargeError` | `crates/zetesis-algebra/src/cancellation.rs:42` |
| enum | `zetesis_algebra::cancellation::Failure` | `crates/zetesis-algebra/src/cancellation.rs:185` |
| enum | `zetesis_algebra::cancellation::LocalQuota` | `crates/zetesis-algebra/src/cancellation.rs:224` |
| struct | `zetesis_algebra::cancellation::Meter` | `crates/zetesis-algebra/src/cancellation.rs:300` |
| enum | `zetesis_algebra::cancellation::MeterCountError` | `crates/zetesis-algebra/src/cancellation.rs:69` |
| enum | `zetesis_algebra::cancellation::MeterWideCountError` | `crates/zetesis-algebra/src/cancellation.rs:85` |
| enum | `zetesis_algebra::cancellation::MeterWorkError` | `crates/zetesis-algebra/src/cancellation.rs:53` |
| struct | `zetesis_algebra::cancellation::Metered` | `crates/zetesis-algebra/src/cancellation.rs:832` |
| constant | `zetesis_algebra::cancellation::POLL_INTERVAL` | `crates/zetesis-algebra/src/cancellation.rs:27` |
| trait | `zetesis_algebra::cancellation::Quota` | `crates/zetesis-algebra/src/cancellation.rs:116` |
| trait | `zetesis_algebra::cancellation::Refusal` | `crates/zetesis-algebra/src/cancellation.rs:101` |
| trait | `zetesis_algebra::cancellation::Reservation` | `crates/zetesis-algebra/src/cancellation.rs:172` |
| enum | `zetesis_algebra::cancellation::Stop` | `crates/zetesis-algebra/src/cancellation.rs:1063` |
| struct | `zetesis_algebra::cancellation::bytes::MeterBytes` | `crates/zetesis-algebra/src/cancellation/bytes.rs:14` |
| enum | `zetesis_algebra::cancellation::bytes::MeterBytesError` | `crates/zetesis-algebra/src/cancellation/bytes.rs:21` |
| struct | `zetesis_algebra::cancellation::permits::PermitLease` | `crates/zetesis-algebra/src/cancellation/permits.rs:45` |
| struct | `zetesis_algebra::cancellation::permits::PermitSettlement` | `crates/zetesis-algebra/src/cancellation/permits.rs:14` |
| function | `zetesis_algebra::cancellation::poll_due` | `crates/zetesis-algebra/src/cancellation.rs:35` |
| struct | `zetesis_algebra::cancellation::slot::CancellationRun` | `crates/zetesis-algebra/src/cancellation/slot.rs:146` |
| struct | `zetesis_algebra::cancellation::slot::CancellationSlot` | `crates/zetesis-algebra/src/cancellation/slot.rs:34` |
| enum | `zetesis_algebra::cancellation::slot::CancellationSlotError` | `crates/zetesis-algebra/src/cancellation/slot.rs:173` |
| module | `zetesis_algebra::class` | `crates/zetesis-algebra/src/class.rs:1` |
| enum | `zetesis_algebra::class::AnswerSetsSought` | `crates/zetesis-algebra/src/class.rs:16` |
| trait | `zetesis_algebra::class::Class` | `crates/zetesis-algebra/src/class.rs:12` |
| enum | `zetesis_algebra::class::Countermodels` | `crates/zetesis-algebra/src/class.rs:20` |
| trait | `zetesis_algebra::class::sealed::Sealed` | `crates/zetesis-algebra/src/class.rs:8` |
| module | `zetesis_algebra::operators` | `crates/zetesis-algebra/src/operators.rs:1` |
| struct | `zetesis_algebra::operators::Cpu` | `crates/zetesis-algebra/src/operators.rs:121` |
| trait | `zetesis_algebra::operators::RelationalOps` | `crates/zetesis-algebra/src/operators.rs:44` |
| struct | `zetesis_algebra::operators::arithmetic::EnumerationStats` | `crates/zetesis-algebra/src/operators/arithmetic.rs:12` |
| function | `zetesis_algebra::operators::bind` | `crates/zetesis-algebra/src/operators.rs:215` |
| function | `zetesis_algebra::operators::filter::filter` | `crates/zetesis-algebra/src/operators/filter.rs:17` |
| struct | `zetesis_algebra::operators::gpu::ColumnLayout` | `crates/zetesis-algebra/src/operators/gpu.rs:32` |
| enum | `zetesis_algebra::operators::join::JoinMethod` | `crates/zetesis-algebra/src/operators/join.rs:24` |
| struct | `zetesis_algebra::operators::join::JoinStats` | `crates/zetesis-algebra/src/operators/join.rs:34` |
| function | `zetesis_algebra::operators::join::join` | `crates/zetesis-algebra/src/operators/join.rs:61` |
| function | `zetesis_algebra::operators::least::least` | `crates/zetesis-algebra/src/operators/least.rs:21` |
| function | `zetesis_algebra::operators::project::project` | `crates/zetesis-algebra/src/operators/project.rs:20` |
| struct | `zetesis_algebra::operators::relation::Atoms` | `crates/zetesis-algebra/src/operators/relation.rs:18` |
| struct | `zetesis_algebra::operators::relation::Bindings` | `crates/zetesis-algebra/src/operators/relation.rs:24` |
| enum | `zetesis_algebra::operators::relation::LayoutError` | `crates/zetesis-algebra/src/operators/relation.rs:329` |
| function | `zetesis_algebra::operators::rows` | `crates/zetesis-algebra/src/operators.rs:197` |
| enum | `zetesis_algebra::operators::template::Schedule` | `crates/zetesis-algebra/src/operators/template.rs:8` |
| struct | `zetesis_algebra::operators::template::Template` | `crates/zetesis-algebra/src/operators/template.rs:20` |
| enum | `zetesis_algebra::operators::template::TemplateError` | `crates/zetesis-algebra/src/operators/template.rs:33` |
| function | `zetesis_algebra::operators::union::union` | `crates/zetesis-algebra/src/operators/union.rs:17` |
| module | `zetesis_algebra::reduction` | `crates/zetesis-algebra/src/reduction.rs:1` |
| struct | `zetesis_algebra::reduction::All` | `crates/zetesis-algebra/src/reduction.rs:46` |
| struct | `zetesis_algebra::reduction::Any` | `crates/zetesis-algebra/src/reduction.rs:50` |
| struct | `zetesis_algebra::reduction::CheckedSum` | `crates/zetesis-algebra/src/reduction.rs:59` |
| struct | `zetesis_algebra::reduction::Minimum` | `crates/zetesis-algebra/src/reduction.rs:69` |
| struct | `zetesis_algebra::reduction::MinimumStep` | `crates/zetesis-algebra/src/reduction.rs:88` |
| trait | `zetesis_algebra::reduction::Reduction` | `crates/zetesis-algebra/src/reduction.rs:30` |
| enum | `zetesis_algebra::reduction::Verdict` | `crates/zetesis-algebra/src/reduction.rs:244` |
| trait | `zetesis_algebra::reduction::sealed::Sealed` | `crates/zetesis-algebra/src/reduction.rs:14` |
| module | `zetesis_algebra::reduction::sets` | `crates/zetesis-algebra/src/reduction/sets.rs:1` |
| struct | `zetesis_algebra::reduction::sets::Intersection` | `crates/zetesis-algebra/src/reduction/sets.rs:39` |
| struct | `zetesis_algebra::reduction::sets::OrderedUnion` | `crates/zetesis-algebra/src/reduction/sets.rs:101` |
| function | `zetesis_algebra::reduction::sets::intersection` | `crates/zetesis-algebra/src/reduction/sets.rs:29` |
| function | `zetesis_algebra::reduction::sets::ordered_union` | `crates/zetesis-algebra/src/reduction/sets.rs:88` |
| function | `zetesis_algebra::reduction::sets::union` | `crates/zetesis-algebra/src/reduction/sets.rs:68` |
| module | `zetesis_algebra::region` | `crates/zetesis-algebra/src/region.rs:1` |
| struct | `zetesis_algebra::region::Entry` | `crates/zetesis-algebra/src/region.rs:369` |
| enum | `zetesis_algebra::region::Narrowing` | `crates/zetesis-algebra/src/region.rs:464` |
| struct | `zetesis_algebra::region::Region` | `crates/zetesis-algebra/src/region.rs:17` |
| enum | `zetesis_algebra::region::SubjectStep` | `crates/zetesis-algebra/src/region.rs:476` |
| module | `zetesis_algebra::threads` | `crates/zetesis-algebra/src/threads.rs:1` |
| struct | `zetesis_algebra::threads::Pool` | `crates/zetesis-algebra/src/threads.rs:72` |
| function | `zetesis_algebra::threads::live` | `crates/zetesis-algebra/src/threads.rs:26` |
| function | `zetesis_algebra::threads::peak` | `crates/zetesis-algebra/src/threads.rs:33` |
| function | `zetesis_algebra::threads::spawn` | `crates/zetesis-algebra/src/threads.rs:58` |
| module | `zetesis_algebra::walk` | `crates/zetesis-algebra/src/walk.rs:1` |
| enum | `zetesis_algebra::walk::Counting` | `crates/zetesis-algebra/src/walk.rs:40` |
| struct | `zetesis_algebra::walk::RegionStatistics` | `crates/zetesis-algebra/src/walk.rs:106` |
| enum | `zetesis_algebra::walk::Step` | `crates/zetesis-algebra/src/walk.rs:54` |
| enum | `zetesis_algebra::walk::Visit` | `crates/zetesis-algebra/src/walk.rs:97` |
| struct | `zetesis_algebra::walk::Walk` | `crates/zetesis-algebra/src/walk.rs:137` |
| module | `zetesis_algebra::walk::frontier` | `crates/zetesis-algebra/src/walk/frontier.rs:1` |
| enum | `zetesis_algebra::walk::frontier::Attempt` | `crates/zetesis-algebra/src/walk/frontier.rs:226` |
| struct | `zetesis_algebra::walk::frontier::Busy` | `crates/zetesis-algebra/src/walk/frontier.rs:236` |
| struct | `zetesis_algebra::walk::frontier::Frontier` | `crates/zetesis-algebra/src/walk/frontier.rs:339` |
| trait | `zetesis_algebra::walk::frontier::Payload` | `crates/zetesis-algebra/src/walk/frontier.rs:49` |
| struct | `zetesis_algebra::walk::frontier::Statistics` | `crates/zetesis-algebra/src/walk/frontier.rs:317` |
| struct | `zetesis_algebra::walk::frontier::Termination` | `crates/zetesis-algebra/src/walk/frontier.rs:114` |
| function | `zetesis_algebra::walk::frontier::reserve_entries` | `crates/zetesis-algebra/src/walk/frontier.rs:70` |
| function | `zetesis_algebra::walk::inspect` | `crates/zetesis-algebra/src/walk.rs:80` |
| module | `zetesis_algebra::words` | `crates/zetesis-algebra/src/words.rs:1` |
| function | `zetesis_algebra::words::count` | `crates/zetesis-algebra/src/words.rs:73` |
| function | `zetesis_algebra::words::disjoint` | `crates/zetesis-algebra/src/words.rs:45` |
| function | `zetesis_algebra::words::first` | `crates/zetesis-algebra/src/words.rs:101` |
| function | `zetesis_algebra::words::intersection_count` | `crates/zetesis-algebra/src/words.rs:204` |
| struct | `zetesis_algebra::words::storage::SetBits` | `crates/zetesis-algebra/src/words/storage.rs:120` |
| struct | `zetesis_algebra::words::storage::Words` | `crates/zetesis-algebra/src/words/storage.rs:16` |
| function | `zetesis_algebra::words::union_assign` | `crates/zetesis-algebra/src/words.rs:25` |
| function | `zetesis_algebra::words::union_shifted` | `crates/zetesis-algebra/src/words.rs:242` |
| function | `zetesis_algebra::words::union_shifted_until_hit` | `crates/zetesis-algebra/src/words.rs:272` |
| function | `zetesis_algebra::words::visit_set_bits` | `crates/zetesis-algebra/src/words.rs:133` |
| function | `zetesis_algebra::words::xor_assign` | `crates/zetesis-algebra/src/words.rs:172` |

#### `zetesis-backend`

Exit 0. `format_version` 57, `crate_version` 0.9.0, `includes_private` False, public items 19.

| Kind | Path | Span |
| --- | --- | --- |
| module | `zetesis_backend` | `crates/zetesis-backend/src/lib.rs:1` |
| enum | `zetesis_backend::Backend` | `crates/zetesis-backend/src/lib.rs:79` |
| struct | `zetesis_backend::BackendParser` | `crates/zetesis-backend/src/lib.rs:272` |
| enum | `zetesis_backend::GpuApi` | `crates/zetesis-backend/src/lib.rs:90` |
| struct | `zetesis_backend::ParseBackendError` | `crates/zetesis-backend/src/lib.rs:216` |
| enum | `zetesis_backend::compute_timing::BatchComputeTime` | `crates/zetesis-backend/src/compute_timing.rs:38` |
| struct | `zetesis_backend::compute_timing::ComputeTiming` | `crates/zetesis-backend/src/compute_timing.rs:55` |
| enum | `zetesis_backend::compute_timing::ComputeTimingStatus` | `crates/zetesis-backend/src/compute_timing.rs:8` |
| function | `zetesis_backend::default_threads` | `crates/zetesis-backend/src/lib.rs:32` |
| function | `zetesis_backend::parse_memory` | `crates/zetesis-backend/src/lib.rs:55` |
| function | `zetesis_backend::parse_threads` | `crates/zetesis-backend/src/lib.rs:41` |
| module | `zetesis_backend::residual_evidence` | `crates/zetesis-backend/src/residual_evidence.rs:1` |
| struct | `zetesis_backend::residual_evidence::Batch` | `crates/zetesis-backend/src/residual_evidence.rs:272` |
| struct | `zetesis_backend::residual_evidence::Header` | `crates/zetesis-backend/src/residual_evidence.rs:48` |
| constant | `zetesis_backend::residual_evidence::MAX_BYTES` | `crates/zetesis-backend/src/residual_evidence.rs:11` |
| enum | `zetesis_backend::residual_evidence::Query` | `crates/zetesis-backend/src/residual_evidence.rs:144` |
| enum | `zetesis_backend::residual_evidence::Reason` | `crates/zetesis-backend/src/residual_evidence.rs:133` |
| struct | `zetesis_backend::residual_evidence::World` | `crates/zetesis-backend/src/residual_evidence.rs:168` |
| struct | `zetesis_backend::residual_evidence::draw::Draw` | `crates/zetesis-backend/src/residual_evidence/draw.rs:9` |

#### `zetesis-bench`

Exit 0. `format_version` 57, `crate_version` 0.9.0, `includes_private` False, public items 18.

| Kind | Path | Span |
| --- | --- | --- |
| module | `zetesis_bench` | `crates/zetesis-bench/src/lib.rs:1` |
| struct | `zetesis_bench::Cli` | `crates/zetesis-bench/src/lib.rs:36` |
| enum | `zetesis_bench::Command` | `crates/zetesis-bench/src/lib.rs:44` |
| enum | `zetesis_bench::Completion` | `crates/zetesis-bench/src/lib.rs:65` |
| enum | `zetesis_bench::Error` | `crates/zetesis-bench/src/lib.rs:74` |
| struct | `zetesis_bench::ViewOptions` | `crates/zetesis-bench/src/lib.rs:54` |
| struct | `zetesis_bench::compare::CompareOptions` | `crates/zetesis-bench/src/compare.rs:15` |
| function | `zetesis_bench::compare::compare` | `crates/zetesis-bench/src/compare.rs:39` |
| function | `zetesis_bench::execute` | `crates/zetesis-bench/src/lib.rs:170` |
| function | `zetesis_bench::execute_with_cancellation` | `crates/zetesis-bench/src/lib.rs:193` |
| function | `zetesis_bench::process::entry` | `crates/zetesis-bench/src/process.rs:22` |
| enum | `zetesis_bench::run::ConflictCore` | `crates/zetesis-bench/src/run.rs:137` |
| enum | `zetesis_bench::run::FormulaJoins` | `crates/zetesis-bench/src/run.rs:120` |
| enum | `zetesis_bench::run::Grounder` | `crates/zetesis-bench/src/run.rs:81` |
| enum | `zetesis_bench::run::NativeInterface` | `crates/zetesis-bench/src/run.rs:64` |
| enum | `zetesis_bench::run::Oracle` | `crates/zetesis-bench/src/run.rs:102` |
| struct | `zetesis_bench::run::RunOptions` | `crates/zetesis-bench/src/run.rs:150` |
| enum | `zetesis_bench::run::Suite` | `crates/zetesis-bench/src/run.rs:24` |

#### `zetesis-clingo-support`

Exit 0. `format_version` 57, `crate_version` 0.9.0, `includes_private` False, public items 19.

| Kind | Path | Span |
| --- | --- | --- |
| module | `zetesis_clingo_support` | `crates/zetesis-clingo-support/src/lib.rs:1` |
| constant | `zetesis_clingo_support::DECIDED` | `crates/zetesis-clingo-support/src/lib.rs:114` |
| constant | `zetesis_clingo_support::ENUMERATION` | `crates/zetesis-clingo-support/src/lib.rs:30` |
| struct | `zetesis_clingo_support::Limits` | `crates/zetesis-clingo-support/src/lib.rs:67` |
| constant | `zetesis_clingo_support::REPORT_BYTES` | `crates/zetesis-clingo-support/src/lib.rs:63` |
| struct | `zetesis_clingo_support::Run` | `crates/zetesis-clingo-support/src/lib.rs:86` |
| constant | `zetesis_clingo_support::VERSION` | `crates/zetesis-clingo-support/src/lib.rs:26` |
| function | `zetesis_clingo_support::answers` | `crates/zetesis-clingo-support/src/lib.rs:400` |
| function | `zetesis_clingo_support::atoms` | `crates/zetesis-clingo-support/src/lib.rs:359` |
| function | `zetesis_clingo_support::costs` | `crates/zetesis-clingo-support/src/lib.rs:381` |
| function | `zetesis_clingo_support::executable` | `crates/zetesis-clingo-support/src/lib.rs:40` |
| function | `zetesis_clingo_support::full_models` | `crates/zetesis-clingo-support/src/lib.rs:328` |
| function | `zetesis_clingo_support::json` | `crates/zetesis-clingo-support/src/lib.rs:264` |
| function | `zetesis_clingo_support::model_records` | `crates/zetesis-clingo-support/src/lib.rs:288` |
| function | `zetesis_clingo_support::objective_free_models` | `crates/zetesis-clingo-support/src/lib.rs:341` |
| function | `zetesis_clingo_support::records` | `crates/zetesis-clingo-support/src/lib.rs:274` |
| function | `zetesis_clingo_support::run` | `crates/zetesis-clingo-support/src/lib.rs:122` |
| function | `zetesis_clingo_support::run_accepting` | `crates/zetesis-clingo-support/src/lib.rs:136` |
| function | `zetesis_clingo_support::run_in` | `crates/zetesis-clingo-support/src/lib.rs:150` |

#### `zetesis-core`

Exit 0. `format_version` 57, `crate_version` 0.9.0, `includes_private` False, public items 170.

| Kind | Path | Span |
| --- | --- | --- |
| module | `zetesis_core` | `crates/zetesis-core/src/lib.rs:1` |
| struct | `zetesis_core::admission::AdmissionLimits` | `crates/zetesis-core/src/admission.rs:13` |
| enum | `zetesis_core::argument_unification::UnificationError` | `crates/zetesis-core/src/argument_unification.rs:12` |
| enum | `zetesis_core::argument_unification::UnificationFailure` | `crates/zetesis-core/src/argument_unification.rs:69` |
| struct | `zetesis_core::atom_key::AtomKey` | `crates/zetesis-core/src/atom_key.rs:23` |
| struct | `zetesis_core::atom_key::BindingView` | `crates/zetesis-core/src/atom_key.rs:33` |
| struct | `zetesis_core::atom_lookup::AtomIndex` | `crates/zetesis-core/src/atom_lookup.rs:47` |
| enum | `zetesis_core::atom_lookup::AtomIndexError` | `crates/zetesis-core/src/atom_lookup.rs:56` |
| struct | `zetesis_core::atom_lookup::AtomLookup` | `crates/zetesis-core/src/atom_lookup.rs:364` |
| struct | `zetesis_core::atom_lookup::AtomRow` | `crates/zetesis-core/src/atom_lookup.rs:565` |
| struct | `zetesis_core::atom_lookup::AtomRows` | `crates/zetesis-core/src/atom_lookup.rs:588` |
| struct | `zetesis_core::atom_lookup::CatalogIndex` | `crates/zetesis-core/src/atom_lookup.rs:181` |
| struct | `zetesis_core::atom_lookup::PredicateLookup` | `crates/zetesis-core/src/atom_lookup.rs:515` |
| struct | `zetesis_core::atom_lookup::selected::SelectedAtomIndexError` | `crates/zetesis-core/src/atom_lookup/selected.rs:15` |
| enum | `zetesis_core::atom_lookup::selected::SelectedAtomIndexErrorKind` | `crates/zetesis-core/src/atom_lookup/selected.rs:22` |
| module | `zetesis_core::catalog` | `crates/zetesis-core/src/catalog.rs:1` |
| struct | `zetesis_core::catalog::AtomCatalog` | `crates/zetesis-core/src/catalog.rs:179` |
| struct | `zetesis_core::catalog::AtomIter` | `crates/zetesis-core/src/catalog.rs:501` |
| struct | `zetesis_core::catalog::AtomKey` | `crates/zetesis-core/src/catalog.rs:134` |
| struct | `zetesis_core::catalog::Atoms` | `crates/zetesis-core/src/catalog.rs:385` |
| struct | `zetesis_core::catalog::Builder` | `crates/zetesis-core/src/catalog.rs:125` |
| struct | `zetesis_core::catalog::Catalog` | `crates/zetesis-core/src/catalog.rs:72` |
| struct | `zetesis_core::catalog::Limits` | `crates/zetesis-core/src/catalog.rs:47` |
| struct | `zetesis_core::catalog::Storage` | `crates/zetesis-core/src/catalog.rs:191` |
| struct | `zetesis_core::catalog::atom_identities::AtomIdentityMap` | `crates/zetesis-core/src/catalog/atom_identities.rs:23` |
| struct | `zetesis_core::catalog::constructor::DeclaredConstructor` | `crates/zetesis-core/src/catalog/constructor.rs:44` |
| struct | `zetesis_core::catalog::membership::CatalogRead` | `crates/zetesis-core/src/catalog/membership.rs:14` |
| struct | `zetesis_core::catalog::membership::DeclaredPredicate` | `crates/zetesis-core/src/catalog/membership.rs:20` |
| enum | `zetesis_core::catalog::membership::ReadError` | `crates/zetesis-core/src/catalog/membership.rs:27` |
| struct | `zetesis_core::catalog::predicate_mask::PredicateMask` | `crates/zetesis-core/src/catalog/predicate_mask.rs:16` |
| enum | `zetesis_core::catalog::predicate_mask::PredicateMaskFailure` | `crates/zetesis-core/src/catalog/predicate_mask.rs:25` |
| module | `zetesis_core::catalog::registry` | `crates/zetesis-core/src/catalog/registry.rs:1` |
| struct | `zetesis_core::catalog::registry::AtomAppender` | `crates/zetesis-core/src/catalog/registry.rs:781` |
| struct | `zetesis_core::catalog::registry::AtomEntry` | `crates/zetesis-core/src/catalog/registry.rs:1073` |
| struct | `zetesis_core::catalog::registry::AtomRegistry` | `crates/zetesis-core/src/catalog/registry.rs:166` |
| struct | `zetesis_core::catalog::registry::CommittedAtoms` | `crates/zetesis-core/src/catalog/registry.rs:684` |
| enum | `zetesis_core::catalog::registry::Failure` | `crates/zetesis-core/src/catalog/registry.rs:97` |
| struct | `zetesis_core::catalog::registry::Limits` | `crates/zetesis-core/src/catalog/registry.rs:52` |
| struct | `zetesis_core::catalog::registry::closed::CloseFailure` | `crates/zetesis-core/src/catalog/registry/closed.rs:25` |
| struct | `zetesis_core::catalog::registry::closed::ClosedCatalog` | `crates/zetesis-core/src/catalog/registry/closed.rs:17` |
| enum | `zetesis_core::catalog::registry::terms::AssignedFailure` | `crates/zetesis-core/src/catalog/registry/terms.rs:20` |
| struct | `zetesis_core::catalog::registry::terms::TermLookup` | `crates/zetesis-core/src/catalog/registry/terms.rs:52` |
| struct | `zetesis_core::catalog::registry::terms::facts::PreparedFacts` | `crates/zetesis-core/src/catalog/registry/terms/facts.rs:18` |
| struct | `zetesis_core::catalog::registry::terms::prepared::PreparedPattern` | `crates/zetesis-core/src/catalog/registry/terms/prepared.rs:27` |
| struct | `zetesis_core::catalog::registry::terms::prepared::rows::PreparedRows` | `crates/zetesis-core/src/catalog/registry/terms/prepared/rows.rs:32` |
| struct | `zetesis_core::catalog::registry::terms::prepared::rows::RowColumn` | `crates/zetesis-core/src/catalog/registry/terms/prepared/rows.rs:15` |
| enum | `zetesis_core::catalog::storage::Failure` | `crates/zetesis-core/src/catalog/storage.rs:184` |
| enum | `zetesis_core::catalog::storage::Fault` | `crates/zetesis-core/src/catalog/storage.rs:100` |
| enum | `zetesis_core::catalog::storage::derived::DerivedFailure` | `crates/zetesis-core/src/catalog/storage/derived.rs:26` |
| struct | `zetesis_core::catalog::storage::derived::DerivedTerms` | `crates/zetesis-core/src/catalog/storage/derived.rs:100` |
| struct | `zetesis_core::catalog::term_read::TermRead` | `crates/zetesis-core/src/catalog/term_read.rs:9` |
| enum | `zetesis_core::catalog::terms::AssignmentError` | `crates/zetesis-core/src/catalog/terms.rs:45` |
| enum | `zetesis_core::catalog::terms::AssignmentFailure` | `crates/zetesis-core/src/catalog/terms.rs:66` |
| struct | `zetesis_core::catalog::terms::AssignmentSlice` | `crates/zetesis-core/src/catalog/terms.rs:29` |
| struct | `zetesis_core::catalog::terms::TermAssignment` | `crates/zetesis-core/src/catalog/terms.rs:22` |
| struct | `zetesis_core::catalog::terms::TermKey` | `crates/zetesis-core/src/catalog/terms.rs:14` |
| struct | `zetesis_core::catalog::terms::TermSet` | `crates/zetesis-core/src/catalog/terms.rs:37` |
| struct | `zetesis_core::catalog::view::ArgumentIter` | `crates/zetesis-core/src/catalog/view.rs:1349` |
| struct | `zetesis_core::catalog::view::Arguments` | `crates/zetesis-core/src/catalog/view.rs:1285` |
| struct | `zetesis_core::catalog::view::AtomRef` | `crates/zetesis-core/src/catalog/view.rs:961` |
| struct | `zetesis_core::catalog::view::PredicateRef` | `crates/zetesis-core/src/catalog/view.rs:689` |
| struct | `zetesis_core::catalog::view::TermNodes` | `crates/zetesis-core/src/catalog/view.rs:1388` |
| struct | `zetesis_core::catalog::view::TermRef` | `crates/zetesis-core/src/catalog/view.rs:33` |
| struct | `zetesis_core::catalog::vocabulary::Vocabulary` | `crates/zetesis-core/src/catalog/vocabulary.rs:164` |
| struct | `zetesis_core::catalog::vocabulary::VocabularyBuilder` | `crates/zetesis-core/src/catalog/vocabulary.rs:16` |
| module | `zetesis_core::checked_sort` | `crates/zetesis-core/src/checked_sort.rs:1` |
| function | `zetesis_core::checked_sort::sort` | `crates/zetesis-core/src/checked_sort.rs:28` |
| module | `zetesis_core::intern` | `crates/zetesis-core/src/intern.rs:1` |
| struct | `zetesis_core::intern::ContentInterner` | `crates/zetesis-core/src/intern.rs:292` |
| trait | `zetesis_core::intern::ContentOrder` | `crates/zetesis-core/src/intern.rs:170` |
| struct | `zetesis_core::intern::Frozen` | `crates/zetesis-core/src/intern.rs:258` |
| struct | `zetesis_core::intern::Generation` | `crates/zetesis-core/src/intern.rs:559` |
| enum | `zetesis_core::intern::Handle` | `crates/zetesis-core/src/intern.rs:130` |
| struct | `zetesis_core::intern::Id` | `crates/zetesis-core/src/intern.rs:97` |
| struct | `zetesis_core::intern::Pending` | `crates/zetesis-core/src/intern.rs:122` |
| enum | `zetesis_core::intern::Refusal` | `crates/zetesis-core/src/intern.rs:188` |
| constant | `zetesis_core::intern::SHARDS` | `crates/zetesis-core/src/intern.rs:89` |
| struct | `zetesis_core::intern::Words` | `crates/zetesis-core/src/intern.rs:178` |
| struct | `zetesis_core::intern::Work` | `crates/zetesis-core/src/intern.rs:139` |
| trait | `zetesis_core::intern::control::Control` | `crates/zetesis-core/src/intern/control.rs:15` |
| enum | `zetesis_core::intern::control::ControlledFailure` | `crates/zetesis-core/src/intern/control.rs:30` |
| constant | `zetesis_core::intern::sort::BLOCK` | `crates/zetesis-core/src/intern/sort.rs:11` |
| function | `zetesis_core::intern::sort::sort_by_content` | `crates/zetesis-core/src/intern/sort.rs:15` |
| struct | `zetesis_core::intern::storage::Storage` | `crates/zetesis-core/src/intern/storage.rs:25` |
| type_alias | `zetesis_core::model::Interpretation` | `crates/zetesis-core/src/model.rs:297` |
| struct | `zetesis_core::model::Model` | `crates/zetesis-core/src/model.rs:26` |
| struct | `zetesis_core::model::ModelAtoms` | `crates/zetesis-core/src/model.rs:303` |
| enum | `zetesis_core::model::ModelError` | `crates/zetesis-core/src/model.rs:475` |
| enum | `zetesis_core::model::ModelFailure` | `crates/zetesis-core/src/model.rs:604` |
| struct | `zetesis_core::model::ModelIter` | `crates/zetesis-core/src/model.rs:444` |
| struct | `zetesis_core::model::ModelPublication` | `crates/zetesis-core/src/model.rs:631` |
| struct | `zetesis_core::model::ModelPublicationFailure` | `crates/zetesis-core/src/model.rs:666` |
| struct | `zetesis_core::model::order::ModelOrder` | `crates/zetesis-core/src/model/order.rs:41` |
| module | `zetesis_core::relation` | `crates/zetesis-core/src/relation.rs:1` |
| enum | `zetesis_core::relation::Failure` | `crates/zetesis-core/src/relation.rs:107` |
| struct | `zetesis_core::relation::Limits` | `crates/zetesis-core/src/relation.rs:59` |
| struct | `zetesis_core::relation::Relation` | `crates/zetesis-core/src/relation.rs:209` |
| enum | `zetesis_core::relation::Resource` | `crates/zetesis-core/src/relation.rs:91` |
| struct | `zetesis_core::relation::Row` | `crates/zetesis-core/src/relation.rs:475` |
| struct | `zetesis_core::relation::Storage` | `crates/zetesis-core/src/relation.rs:180` |
| struct | `zetesis_core::relation::catalog::Catalog` | `crates/zetesis-core/src/relation/catalog.rs:49` |
| struct | `zetesis_core::relation::catalog::CatalogFailure` | `crates/zetesis-core/src/relation/catalog.rs:83` |
| struct | `zetesis_core::relation::catalog::Insertion` | `crates/zetesis-core/src/relation/catalog.rs:62` |
| struct | `zetesis_core::relation::catalog::Lookup` | `crates/zetesis-core/src/relation/catalog.rs:73` |
| struct | `zetesis_core::relation::catalog::appender::Appended` | `crates/zetesis-core/src/relation/catalog/appender.rs:29` |
| struct | `zetesis_core::relation::catalog::appender::Appender` | `crates/zetesis-core/src/relation/catalog/appender.rs:19` |
| struct | `zetesis_core::relation::catalog::ordered::Canonical` | `crates/zetesis-core/src/relation/catalog/ordered.rs:10` |
| struct | `zetesis_core::relation::catalog::ordered::Preparation` | `crates/zetesis-core/src/relation/catalog/ordered.rs:33` |
| struct | `zetesis_core::relation::catalog::ordered::Runs` | `crates/zetesis-core/src/relation/catalog/ordered.rs:27` |
| enum | `zetesis_core::relation::column::Column` | `crates/zetesis-core/src/relation/column.rs:14` |
| struct | `zetesis_core::relation::column::Values` | `crates/zetesis-core/src/relation/column.rs:106` |
| struct | `zetesis_core::relation::selection::Equality` | `crates/zetesis-core/src/relation/selection.rs:13` |
| struct | `zetesis_core::relation::selection::EqualityAttempt` | `crates/zetesis-core/src/relation/selection.rs:68` |
| struct | `zetesis_core::relation::selection::Mask` | `crates/zetesis-core/src/relation/selection.rs:207` |
| struct | `zetesis_core::relation::selection::Query` | `crates/zetesis-core/src/relation/selection.rs:37` |
| struct | `zetesis_core::relation::selection::QueryAttempt` | `crates/zetesis-core/src/relation/selection.rs:51` |
| enum | `zetesis_core::relation::selection::QueryFailure` | `crates/zetesis-core/src/relation/selection.rs:89` |
| struct | `zetesis_core::relation::selection::Selection` | `crates/zetesis-core/src/relation/selection.rs:162` |
| module | `zetesis_core::retention` | `crates/zetesis-core/src/retention.rs:1` |
| struct | `zetesis_core::retention::ModelRetention` | `crates/zetesis-core/src/retention.rs:46` |
| struct | `zetesis_core::retention::RetainedPayload` | `crates/zetesis-core/src/retention.rs:16` |
| struct | `zetesis_core::retention::RetentionAdmission` | `crates/zetesis-core/src/retention.rs:162` |
| enum | `zetesis_core::retention::RetentionError` | `crates/zetesis-core/src/retention.rs:191` |
| struct | `zetesis_core::structured::StructuralValue` | `crates/zetesis-core/src/structured.rs:128` |
| enum | `zetesis_core::structured::ValueError` | `crates/zetesis-core/src/structured.rs:94` |
| struct | `zetesis_core::structured::ValueLimits` | `crates/zetesis-core/src/structured.rs:62` |
| enum | `zetesis_core::structured::ValueNode` | `crates/zetesis-core/src/structured.rs:16` |
| enum | `zetesis_core::structured::ValueResource` | `crates/zetesis-core/src/structured.rs:83` |
| enum | `zetesis_core::structured::spelling::ValueWriteError` | `crates/zetesis-core/src/structured/spelling.rs:11` |
| enum | `zetesis_core::structured::view::ValueNodeRef` | `crates/zetesis-core/src/structured/view.rs:28` |
| module | `zetesis_core::table` | `crates/zetesis-core/src/table.rs:1` |
| enum | `zetesis_core::table::Cause` | `crates/zetesis-core/src/table.rs:64` |
| struct | `zetesis_core::table::DomainSupport` | `crates/zetesis-core/src/table.rs:202` |
| struct | `zetesis_core::table::Failure` | `crates/zetesis-core/src/table.rs:91` |
| struct | `zetesis_core::table::Limits` | `crates/zetesis-core/src/table.rs:30` |
| enum | `zetesis_core::table::MeteredCause` | `crates/zetesis-core/src/table.rs:109` |
| struct | `zetesis_core::table::MeteredFailure` | `crates/zetesis-core/src/table.rs:127` |
| enum | `zetesis_core::table::Resource` | `crates/zetesis-core/src/table.rs:53` |
| struct | `zetesis_core::table::Statistics` | `crates/zetesis-core/src/table.rs:165` |
| struct | `zetesis_core::table::Table` | `crates/zetesis-core/src/table.rs:187` |
| enum | `zetesis_core::table::selection::Domain` | `crates/zetesis-core/src/table/selection.rs:18` |
| struct | `zetesis_core::table::selection::Selection` | `crates/zetesis-core/src/table/selection.rs:140` |
| struct | `zetesis_core::table::selection::Values` | `crates/zetesis-core/src/table/selection.rs:44` |
| struct | `zetesis_core::template::AtomPattern` | `crates/zetesis-core/src/template.rs:41` |
| enum | `zetesis_core::template::Filter` | `crates/zetesis-core/src/template.rs:89` |
| struct | `zetesis_core::template::InstantiationError` | `crates/zetesis-core/src/template.rs:201` |
| struct | `zetesis_core::template::Template` | `crates/zetesis-core/src/template.rs:114` |
| enum | `zetesis_core::template::Term` | `crates/zetesis-core/src/template.rs:18` |
| struct | `zetesis_core::template::catalog::TemplateCatalog` | `crates/zetesis-core/src/template/catalog.rs:50` |
| struct | `zetesis_core::template::catalog::TemplateCatalogBuilder` | `crates/zetesis-core/src/template/catalog.rs:155` |
| struct | `zetesis_core::template::catalog::TemplateRow` | `crates/zetesis-core/src/template/catalog.rs:124` |
| struct | `zetesis_core::template::catalog::components::TemplateComponents` | `crates/zetesis-core/src/template/catalog/components.rs:55` |
| struct | `zetesis_core::template::catalog::components::TemplateComponentsRef` | `crates/zetesis-core/src/template/catalog/components.rs:243` |
| enum | `zetesis_core::template::catalog::selection::TemplateCatalogFailure` | `crates/zetesis-core/src/template/catalog/selection.rs:13` |
| struct | `zetesis_core::template::catalog::selection::TemplateCatalogSelection` | `crates/zetesis-core/src/template/catalog/selection.rs:62` |
| struct | `zetesis_core::template::views::FilterIter` | `crates/zetesis-core/src/template/views.rs:385` |
| struct | `zetesis_core::template::views::FilterRef` | `crates/zetesis-core/src/template/views.rs:136` |
| struct | `zetesis_core::template::views::Filters` | `crates/zetesis-core/src/template/views.rs:295` |
| struct | `zetesis_core::template::views::PatternIter` | `crates/zetesis-core/src/template/views.rs:384` |
| struct | `zetesis_core::template::views::PatternRef` | `crates/zetesis-core/src/template/views.rs:59` |
| struct | `zetesis_core::template::views::PatternTermIter` | `crates/zetesis-core/src/template/views.rs:383` |
| struct | `zetesis_core::template::views::PatternTerms` | `crates/zetesis-core/src/template/views.rs:199` |
| struct | `zetesis_core::template::views::Patterns` | `crates/zetesis-core/src/template/views.rs:268` |
| enum | `zetesis_core::template::views::TemplateTerm` | `crates/zetesis-core/src/template/views.rs:17` |
| struct | `zetesis_core::value::Atom` | `crates/zetesis-core/src/value.rs:194` |
| enum | `zetesis_core::value::ConstructionError` | `crates/zetesis-core/src/value.rs:273` |
| struct | `zetesis_core::value::Predicate` | `crates/zetesis-core/src/value.rs:90` |
| enum | `zetesis_core::value::Sign` | `crates/zetesis-core/src/value.rs:74` |
| enum | `zetesis_core::value::Value` | `crates/zetesis-core/src/value.rs:9` |
| function | `zetesis_core::word_mix::mix_word` | `crates/zetesis-core/src/word_mix.rs:9` |

#### `zetesis-domain`

Exit 0. `format_version` 57, `crate_version` 0.9.0, `includes_private` False, public items 49.

| Kind | Path | Span |
| --- | --- | --- |
| module | `zetesis_domain` | `crates/zetesis-domain/src/lib.rs:1` |
| function | `zetesis_domain::analysis::analyze` | `crates/zetesis-domain/src/analysis.rs:112` |
| struct | `zetesis_domain::keys::FactIndex` | `crates/zetesis-domain/src/keys.rs:172` |
| struct | `zetesis_domain::keys::KeyWork` | `crates/zetesis-domain/src/keys.rs:134` |
| struct | `zetesis_domain::keys::KeyedRelation` | `crates/zetesis-domain/src/keys.rs:31` |
| function | `zetesis_domain::keys::atom_signature` | `crates/zetesis-domain/src/keys.rs:393` |
| function | `zetesis_domain::keys::keys` | `crates/zetesis-domain/src/keys.rs:84` |
| struct | `zetesis_domain::limits::Limits` | `crates/zetesis-domain/src/limits.rs:5` |
| enum | `zetesis_domain::limits::Resource` | `crates/zetesis-domain/src/limits.rs:50` |
| struct | `zetesis_domain::limits::Statistics` | `crates/zetesis-domain/src/limits.rs:93` |
| struct | `zetesis_domain::limits::Stop` | `crates/zetesis-domain/src/limits.rs:69` |
| module | `zetesis_domain::numeric` | `crates/zetesis-domain/src/numeric.rs:1` |
| struct | `zetesis_domain::numeric::Analysis` | `crates/zetesis-domain/src/numeric.rs:306` |
| struct | `zetesis_domain::numeric::ArgumentId` | `crates/zetesis-domain/src/numeric.rs:72` |
| enum | `zetesis_domain::numeric::Binding` | `crates/zetesis-domain/src/numeric.rs:210` |
| struct | `zetesis_domain::numeric::Bound` | `crates/zetesis-domain/src/numeric.rs:49` |
| struct | `zetesis_domain::numeric::Budget` | `crates/zetesis-domain/src/numeric.rs:117` |
| struct | `zetesis_domain::numeric::Classification` | `crates/zetesis-domain/src/numeric.rs:81` |
| struct | `zetesis_domain::numeric::ConstantId` | `crates/zetesis-domain/src/numeric.rs:76` |
| enum | `zetesis_domain::numeric::Error` | `crates/zetesis-domain/src/numeric.rs:155` |
| enum | `zetesis_domain::numeric::Expression` | `crates/zetesis-domain/src/numeric.rs:187` |
| struct | `zetesis_domain::numeric::ExpressionId` | `crates/zetesis-domain/src/numeric.rs:77` |
| struct | `zetesis_domain::numeric::Failure` | `crates/zetesis-domain/src/numeric.rs:177` |
| enum | `zetesis_domain::numeric::Guard` | `crates/zetesis-domain/src/numeric.rs:244` |
| struct | `zetesis_domain::numeric::Head` | `crates/zetesis-domain/src/numeric.rs:266` |
| struct | `zetesis_domain::numeric::IntegerCertificate` | `crates/zetesis-domain/src/numeric.rs:329` |
| enum | `zetesis_domain::numeric::Integrality` | `crates/zetesis-domain/src/numeric.rs:26` |
| enum | `zetesis_domain::numeric::Interval` | `crates/zetesis-domain/src/numeric.rs:34` |
| struct | `zetesis_domain::numeric::PredicateId` | `crates/zetesis-domain/src/numeric.rs:71` |
| struct | `zetesis_domain::numeric::Rule` | `crates/zetesis-domain/src/numeric.rs:274` |
| struct | `zetesis_domain::numeric::RuleBounds` | `crates/zetesis-domain/src/numeric.rs:316` |
| struct | `zetesis_domain::numeric::RuleId` | `crates/zetesis-domain/src/numeric.rs:78` |
| enum | `zetesis_domain::numeric::Status` | `crates/zetesis-domain/src/numeric.rs:57` |
| trait | `zetesis_domain::numeric::Values` | `crates/zetesis-domain/src/numeric.rs:90` |
| function | `zetesis_domain::numeric::analyze` | `crates/zetesis-domain/src/numeric.rs:478` |
| struct | `zetesis_domain::numeric::input::Input` | `crates/zetesis-domain/src/numeric/input.rs:14` |
| struct | `zetesis_domain::range::Range` | `crates/zetesis-domain/src/range.rs:13` |
| module | `zetesis_domain::terminal` | `crates/zetesis-domain/src/terminal.rs:1` |
| struct | `zetesis_domain::terminal::Analysis` | `crates/zetesis-domain/src/terminal.rs:76` |
| enum | `zetesis_domain::terminal::Status` | `crates/zetesis-domain/src/terminal.rs:65` |
| enum | `zetesis_domain::terminal::UnknownReason` | `crates/zetesis-domain/src/terminal.rs:54` |
| function | `zetesis_domain::terminal::analyze` | `crates/zetesis-domain/src/terminal.rs:135` |
| struct | `zetesis_domain::value::Analysis` | `crates/zetesis-domain/src/value.rs:116` |
| struct | `zetesis_domain::value::Argument` | `crates/zetesis-domain/src/value.rs:49` |
| enum | `zetesis_domain::value::Context` | `crates/zetesis-domain/src/value.rs:75` |
| enum | `zetesis_domain::value::Domain` | `crates/zetesis-domain/src/value.rs:13` |
| enum | `zetesis_domain::value::Status` | `crates/zetesis-domain/src/value.rs:105` |
| enum | `zetesis_domain::value::UnknownReason` | `crates/zetesis-domain/src/value.rs:84` |
| enum | `zetesis_domain::value::Widening` | `crates/zetesis-domain/src/value.rs:32` |

#### `zetesis-facade-consumer`

Exit 0. `format_version` 57, `crate_version` 0.0.0, `includes_private` False, public items 1.

| Kind | Path | Span |
| --- | --- | --- |
| module | `zetesis_facade_consumer` | `crates/zetesis/tests/fixtures/consumer/src/lib.rs:1` |

#### `zetesis-ferraris`

Exit 0. `format_version` 57, `crate_version` 0.9.0, `includes_private` False, public items 194.

| Kind | Path | Span |
| --- | --- | --- |
| module | `zetesis_ferraris` | `crates/zetesis-ferraris/src/lib.rs:1` |
| struct | `zetesis_ferraris::aggregate::AggregateBuild` | `crates/zetesis-ferraris/src/aggregate.rs:130` |
| enum | `zetesis_ferraris::aggregate::AggregateComparison` | `crates/zetesis-ferraris/src/aggregate.rs:39` |
| struct | `zetesis_ferraris::aggregate::AggregateElement` | `crates/zetesis-ferraris/src/aggregate.rs:28` |
| struct | `zetesis_ferraris::aggregate::AggregateError` | `crates/zetesis-ferraris/src/aggregate.rs:216` |
| enum | `zetesis_ferraris::aggregate::AggregateErrorKind` | `crates/zetesis-ferraris/src/aggregate.rs:160` |
| struct | `zetesis_ferraris::aggregate::AggregateLimits` | `crates/zetesis-ferraris/src/aggregate.rs:68` |
| enum | `zetesis_ferraris::aggregate::AggregateProfile` | `crates/zetesis-ferraris/src/aggregate.rs:104` |
| struct | `zetesis_ferraris::aggregate::AggregateStatistics` | `crates/zetesis-ferraris/src/aggregate.rs:115` |
| enum | `zetesis_ferraris::aggregate::extremum::AggregateExtremum` | `crates/zetesis-ferraris/src/aggregate/extremum.rs:12` |
| enum | `zetesis_ferraris::aggregate::extremum::ExtremumBound` | `crates/zetesis-ferraris/src/aggregate/extremum.rs:22` |
| function | `zetesis_ferraris::aggregate::extremum::append_extremum` | `crates/zetesis-ferraris/src/aggregate/extremum.rs:62` |
| struct | `zetesis_ferraris::aggregate::family::AggregateFamilyBuild` | `crates/zetesis-ferraris/src/aggregate/family.rs:38` |
| struct | `zetesis_ferraris::aggregate::family::AggregateFamilyLimits` | `crates/zetesis-ferraris/src/aggregate/family.rs:21` |
| struct | `zetesis_ferraris::aggregate::family::AggregateGuard` | `crates/zetesis-ferraris/src/aggregate/family.rs:12` |
| function | `zetesis_ferraris::aggregate::family::append_aggregate_family` | `crates/zetesis-ferraris/src/aggregate/family.rs:115` |
| function | `zetesis_ferraris::aggregate::lower::append_aggregate` | `crates/zetesis-ferraris/src/aggregate/lower.rs:275` |
| module | `zetesis_ferraris::aggregate::native` | `crates/zetesis-ferraris/src/aggregate/native.rs:1` |
| struct | `zetesis_ferraris::aggregate::native::AdmissionLimits` | `crates/zetesis-ferraris/src/aggregate/native.rs:69` |
| enum | `zetesis_ferraris::aggregate::native::Bound` | `crates/zetesis-ferraris/src/aggregate/native.rs:51` |
| struct | `zetesis_ferraris::aggregate::native::Error` | `crates/zetesis-ferraris/src/aggregate/native.rs:215` |
| enum | `zetesis_ferraris::aggregate::native::ErrorKind` | `crates/zetesis-ferraris/src/aggregate/native.rs:135` |
| enum | `zetesis_ferraris::aggregate::native::Function` | `crates/zetesis-ferraris/src/aggregate/native.rs:26` |
| struct | `zetesis_ferraris::aggregate::native::Group` | `crates/zetesis-ferraris/src/aggregate/native.rs:279` |
| struct | `zetesis_ferraris::aggregate::native::GroupData` | `crates/zetesis-ferraris/src/aggregate/native.rs:288` |
| struct | `zetesis_ferraris::aggregate::native::GroupRef` | `crates/zetesis-ferraris/src/aggregate/native.rs:317` |
| struct | `zetesis_ferraris::aggregate::native::Guard` | `crates/zetesis-ferraris/src/aggregate/native.rs:60` |
| struct | `zetesis_ferraris::aggregate::native::Key` | `crates/zetesis-ferraris/src/aggregate/native.rs:325` |
| enum | `zetesis_ferraris::aggregate::native::Phase` | `crates/zetesis-ferraris/src/aggregate/native.rs:126` |
| enum | `zetesis_ferraris::aggregate::native::Resource` | `crates/zetesis-ferraris/src/aggregate/native.rs:107` |
| struct | `zetesis_ferraris::aggregate::native::Statistics` | `crates/zetesis-ferraris/src/aggregate/native.rs:194` |
| struct | `zetesis_ferraris::aggregate::native::Tuple` | `crates/zetesis-ferraris/src/aggregate/native.rs:41` |
| struct | `zetesis_ferraris::aggregate::native::Tuples` | `crates/zetesis-ferraris/src/aggregate/native.rs:370` |
| struct | `zetesis_ferraris::aggregate::native::eligibility::Eligibility` | `crates/zetesis-ferraris/src/aggregate/native/eligibility.rs:34` |
| struct | `zetesis_ferraris::aggregate::native::eligibility::EligibilityLimits` | `crates/zetesis-ferraris/src/aggregate/native/eligibility.rs:13` |
| struct | `zetesis_ferraris::aggregate::native::reduction::Evaluation` | `crates/zetesis-ferraris/src/aggregate/native/reduction.rs:68` |
| struct | `zetesis_ferraris::aggregate::native::reduction::Reduction` | `crates/zetesis-ferraris/src/aggregate/native/reduction.rs:89` |
| struct | `zetesis_ferraris::aggregate::native::reduction::ReductionLimits` | `crates/zetesis-ferraris/src/aggregate/native/reduction.rs:54` |
| enum | `zetesis_ferraris::aggregate::native::reduction::Value` | `crates/zetesis-ferraris/src/aggregate/native/reduction.rs:15` |
| struct | `zetesis_ferraris::aggregate::nodes::FormulaNodes` | `crates/zetesis-ferraris/src/aggregate/nodes.rs:27` |
| struct | `zetesis_ferraris::aggregate::value_extremum::ValueExtremumElement` | `crates/zetesis-ferraris/src/aggregate/value_extremum.rs:23` |
| function | `zetesis_ferraris::aggregate::value_extremum::append_value_extremum` | `crates/zetesis-ferraris/src/aggregate/value_extremum.rs:43` |
| function | `zetesis_ferraris::aggregate::value_extremum::append_value_extremum_refs` | `crates/zetesis-ferraris/src/aggregate/value_extremum.rs:76` |
| struct | `zetesis_ferraris::aggregate::value_extremum::family::ValueExtremumFamilyAttempt` | `crates/zetesis-ferraris/src/aggregate/value_extremum/family.rs:30` |
| struct | `zetesis_ferraris::aggregate::value_extremum::family::ValueExtremumFamilySpace` | `crates/zetesis-ferraris/src/aggregate/value_extremum/family.rs:48` |
| struct | `zetesis_ferraris::aggregate::value_extremum::family::ValueExtremumGuard` | `crates/zetesis-ferraris/src/aggregate/value_extremum/family.rs:17` |
| function | `zetesis_ferraris::aggregate::value_extremum::family::append_value_extremum_family_refs` | `crates/zetesis-ferraris/src/aggregate/value_extremum/family.rs:114` |
| struct | `zetesis_ferraris::checked::CheckedInterpretation` | `crates/zetesis-ferraris/src/checked.rs:20` |
| struct | `zetesis_ferraris::checked::StableInterpretation` | `crates/zetesis-ferraris/src/checked.rs:79` |
| function | `zetesis_ferraris::checked::check_interpretation` | `crates/zetesis-ferraris/src/checked.rs:111` |
| struct | `zetesis_ferraris::evaluation::EvaluationAttempt` | `crates/zetesis-ferraris/src/evaluation.rs:305` |
| enum | `zetesis_ferraris::evaluation::EvaluationError` | `crates/zetesis-ferraris/src/evaluation.rs:316` |
| struct | `zetesis_ferraris::evaluation::EvaluationLimits` | `crates/zetesis-ferraris/src/evaluation.rs:12` |
| struct | `zetesis_ferraris::evaluation::EvaluationWorkspace` | `crates/zetesis-ferraris/src/evaluation.rs:43` |
| struct | `zetesis_ferraris::evaluation::FormulaEvaluation` | `crates/zetesis-ferraris/src/evaluation.rs:257` |
| struct | `zetesis_ferraris::extremum_cut::ExtremaMeasure` | `crates/zetesis-ferraris/src/extremum_cut.rs:56` |
| struct | `zetesis_ferraris::extremum_cut::ExtremumCut` | `crates/zetesis-ferraris/src/extremum_cut.rs:43` |
| enum | `zetesis_ferraris::extremum_cut::ExtremumCutRule` | `crates/zetesis-ferraris/src/extremum_cut.rs:34` |
| struct | `zetesis_ferraris::extremum_cut::ExtremumRow` | `crates/zetesis-ferraris/src/extremum_cut.rs:20` |
| module | `zetesis_ferraris::extremum_lowering` | `crates/zetesis-ferraris/src/extremum_lowering.rs:1` |
| struct | `zetesis_ferraris::extremum_lowering::Shape` | `crates/zetesis-ferraris/src/extremum_lowering.rs:15` |
| function | `zetesis_ferraris::extremum_lowering::lower` | `crates/zetesis-ferraris/src/extremum_lowering.rs:81` |
| struct | `zetesis_ferraris::frozen_positive::FrozenPositiveAttempt` | `crates/zetesis-ferraris/src/frozen_positive.rs:49` |
| enum | `zetesis_ferraris::frozen_positive::FrozenPositiveOutcome` | `crates/zetesis-ferraris/src/frozen_positive.rs:35` |
| struct | `zetesis_ferraris::frozen_positive::FrozenPositiveWorkspace` | `crates/zetesis-ferraris/src/frozen_positive.rs:91` |
| struct | `zetesis_ferraris::oracle::Check` | `crates/zetesis-ferraris/src/oracle.rs:58` |
| struct | `zetesis_ferraris::oracle::Limits` | `crates/zetesis-ferraris/src/oracle.rs:11` |
| struct | `zetesis_ferraris::oracle::Statistics` | `crates/zetesis-ferraris/src/oracle.rs:30` |
| enum | `zetesis_ferraris::oracle::Verdict` | `crates/zetesis-ferraris/src/oracle.rs:41` |
| function | `zetesis_ferraris::oracle::check` | `crates/zetesis-ferraris/src/oracle.rs:392` |
| function | `zetesis_ferraris::oracle::models` | `crates/zetesis-ferraris/src/oracle.rs:215` |
| function | `zetesis_ferraris::oracle::models_reduct` | `crates/zetesis-ferraris/src/oracle.rs:249` |
| module | `zetesis_ferraris::partition` | `crates/zetesis-ferraris/src/partition.rs:1` |
| struct | `zetesis_ferraris::partition::Consequence` | `crates/zetesis-ferraris/src/partition.rs:192` |
| struct | `zetesis_ferraris::partition::Error` | `crates/zetesis-ferraris/src/partition.rs:137` |
| enum | `zetesis_ferraris::partition::ErrorKind` | `crates/zetesis-ferraris/src/partition.rs:86` |
| struct | `zetesis_ferraris::partition::Group` | `crates/zetesis-ferraris/src/partition.rs:21` |
| struct | `zetesis_ferraris::partition::Limits` | `crates/zetesis-ferraris/src/partition.rs:43` |
| struct | `zetesis_ferraris::partition::Plan` | `crates/zetesis-ferraris/src/partition.rs:207` |
| struct | `zetesis_ferraris::partition::Premises` | `crates/zetesis-ferraris/src/partition.rs:30` |
| enum | `zetesis_ferraris::partition::Resource` | `crates/zetesis-ferraris/src/partition.rs:71` |
| struct | `zetesis_ferraris::partition::Statistics` | `crates/zetesis-ferraris/src/partition.rs:125` |
| struct | `zetesis_ferraris::partition::restriction::Restriction` | `crates/zetesis-ferraris/src/partition/restriction.rs:127` |
| struct | `zetesis_ferraris::partition::restriction::RestrictionError` | `crates/zetesis-ferraris/src/partition/restriction.rs:84` |
| enum | `zetesis_ferraris::partition::restriction::RestrictionErrorKind` | `crates/zetesis-ferraris/src/partition/restriction.rs:41` |
| struct | `zetesis_ferraris::partition::restriction::RestrictionLimits` | `crates/zetesis-ferraris/src/partition/restriction.rs:19` |
| struct | `zetesis_ferraris::positive::PositiveAttempt` | `crates/zetesis-ferraris/src/positive.rs:290` |
| enum | `zetesis_ferraris::positive::PositiveError` | `crates/zetesis-ferraris/src/positive.rs:64` |
| struct | `zetesis_ferraris::positive::PositivePlan` | `crates/zetesis-ferraris/src/positive.rs:195` |
| struct | `zetesis_ferraris::positive::PositivePlanLimits` | `crates/zetesis-ferraris/src/positive.rs:24` |
| struct | `zetesis_ferraris::positive::PositivePlanStatistics` | `crates/zetesis-ferraris/src/positive.rs:149` |
| enum | `zetesis_ferraris::positive::PositiveResource` | `crates/zetesis-ferraris/src/positive.rs:53` |
| struct | `zetesis_ferraris::reduct::FrozenReduct` | `crates/zetesis-ferraris/src/reduct.rs:29` |
| struct | `zetesis_ferraris::regions::BoundLearningStatistics` | `crates/zetesis-ferraris/src/regions.rs:699` |
| struct | `zetesis_ferraris::regions::ChoiceHeads` | `crates/zetesis-ferraris/src/regions.rs:383` |
| struct | `zetesis_ferraris::regions::ConflictLearningStatistics` | `crates/zetesis-ferraris/src/regions.rs:671` |
| struct | `zetesis_ferraris::regions::Extraction` | `crates/zetesis-ferraris/src/regions.rs:421` |
| struct | `zetesis_ferraris::regions::FrozenSubject` | `crates/zetesis-ferraris/src/regions.rs:271` |
| struct | `zetesis_ferraris::regions::Knowledge` | `crates/zetesis-ferraris/src/regions.rs:1080` |
| struct | `zetesis_ferraris::regions::LearningAttempt` | `crates/zetesis-ferraris/src/regions.rs:2057` |
| struct | `zetesis_ferraris::regions::LearningOccupancy` | `crates/zetesis-ferraris/src/regions.rs:727` |
| constant | `zetesis_ferraris::regions::NARROWING_BATCH` | `crates/zetesis-ferraris/src/regions.rs:820` |
| struct | `zetesis_ferraris::regions::Narrower` | `crates/zetesis-ferraris/src/regions.rs:841` |
| struct | `zetesis_ferraris::regions::NarrowingAttempt` | `crates/zetesis-ferraris/src/regions.rs:788` |
| struct | `zetesis_ferraris::regions::NarrowingScratch` | `crates/zetesis-ferraris/src/regions.rs:2074` |
| struct | `zetesis_ferraris::regions::NarrowingStatistics` | `crates/zetesis-ferraris/src/regions.rs:757` |
| struct | `zetesis_ferraris::regions::OriginalSubject` | `crates/zetesis-ferraris/src/regions.rs:129` |
| struct | `zetesis_ferraris::regions::PreferenceAttempt` | `crates/zetesis-ferraris/src/regions.rs:802` |
| struct | `zetesis_ferraris::regions::Producers` | `crates/zetesis-ferraris/src/regions.rs:300` |
| struct | `zetesis_ferraris::regions::RegionLimits` | `crates/zetesis-ferraris/src/regions.rs:100` |
| struct | `zetesis_ferraris::regions::SupportExplanationStatistics` | `crates/zetesis-ferraris/src/regions.rs:623` |
| struct | `zetesis_ferraris::regions::arithmetic::CardinalityStatistics` | `crates/zetesis-ferraris/src/regions/arithmetic.rs:163` |
| struct | `zetesis_ferraris::regions::arithmetic::CardinalitySystem` | `crates/zetesis-ferraris/src/regions/arithmetic.rs:282` |
| struct | `zetesis_ferraris::regions::arithmetic::ParityStatistics` | `crates/zetesis-ferraris/src/regions/arithmetic.rs:108` |
| struct | `zetesis_ferraris::regions::arithmetic::ParitySystem` | `crates/zetesis-ferraris/src/regions/arithmetic.rs:234` |
| struct | `zetesis_ferraris::regions::arithmetic::PreparationAttempt` | `crates/zetesis-ferraris/src/regions/arithmetic.rs:356` |
| enum | `zetesis_ferraris::regions::arithmetic::PreparationError` | `crates/zetesis-ferraris/src/regions/arithmetic.rs:207` |
| struct | `zetesis_ferraris::regions::arithmetic::PreparationLimits` | `crates/zetesis-ferraris/src/regions/arithmetic.rs:61` |
| enum | `zetesis_ferraris::regions::arithmetic::PreparationStatus` | `crates/zetesis-ferraris/src/regions/arithmetic.rs:77` |
| struct | `zetesis_ferraris::regions::arithmetic::RootPreparation` | `crates/zetesis-ferraris/src/regions/arithmetic.rs:341` |
| struct | `zetesis_ferraris::regions::arithmetic::cardinality_runtime::CardinalityKnowledge` | `crates/zetesis-ferraris/src/regions/arithmetic/cardinality_runtime.rs:38` |
| struct | `zetesis_ferraris::regions::arithmetic::frozen::ClosedQuery` | `crates/zetesis-ferraris/src/regions/arithmetic/frozen.rs:47` |
| struct | `zetesis_ferraris::regions::arithmetic::frozen::FrozenPreparation` | `crates/zetesis-ferraris/src/regions/arithmetic/frozen.rs:162` |
| struct | `zetesis_ferraris::regions::arithmetic::frozen::FrozenPreparationAttempt` | `crates/zetesis-ferraris/src/regions/arithmetic/frozen.rs:146` |
| struct | `zetesis_ferraris::regions::arithmetic::frozen::FrozenPreparationLimits` | `crates/zetesis-ferraris/src/regions/arithmetic/frozen.rs:70` |
| struct | `zetesis_ferraris::regions::arithmetic::frozen::FrozenPreparationStatistics` | `crates/zetesis-ferraris/src/regions/arithmetic/frozen.rs:98` |
| struct | `zetesis_ferraris::regions::arithmetic::images::RootImageStatistics` | `crates/zetesis-ferraris/src/regions/arithmetic/images.rs:27` |
| struct | `zetesis_ferraris::regions::arithmetic::parity::runtime::ParityKnowledge` | `crates/zetesis-ferraris/src/regions/arithmetic/parity/runtime.rs:32` |
| struct | `zetesis_ferraris::regions::arithmetic::runtime::ArithmeticAttempt` | `crates/zetesis-ferraris/src/regions/arithmetic/runtime.rs:22` |
| struct | `zetesis_ferraris::regions::arithmetic::work::PreparationWork` | `crates/zetesis-ferraris/src/regions/arithmetic/work.rs:7` |
| struct | `zetesis_ferraris::regions::generators::GeneratorOrder` | `crates/zetesis-ferraris/src/regions/generators.rs:117` |
| struct | `zetesis_ferraris::regions::generators::GeneratorOrderAttempt` | `crates/zetesis-ferraris/src/regions/generators.rs:106` |
| enum | `zetesis_ferraris::regions::generators::GeneratorOrderError` | `crates/zetesis-ferraris/src/regions/generators.rs:66` |
| struct | `zetesis_ferraris::regions::generators::GeneratorOrderLimits` | `crates/zetesis-ferraris/src/regions/generators.rs:57` |
| enum | `zetesis_ferraris::regions::ledger::ConflictCore` | `crates/zetesis-ferraris/src/regions/ledger.rs:65` |
| enum | `zetesis_ferraris::regions::ledger::LearningClass` | `crates/zetesis-ferraris/src/regions/ledger.rs:251` |
| struct | `zetesis_ferraris::regions::ledger::LearningLimits` | `crates/zetesis-ferraris/src/regions/ledger.rs:90` |
| struct | `zetesis_ferraris::regions::ledger::LearningOwner` | `crates/zetesis-ferraris/src/regions/ledger.rs:271` |
| struct | `zetesis_ferraris::regions::ledger::LearningStore` | `crates/zetesis-ferraris/src/regions/ledger.rs:345` |
| function | `zetesis_ferraris::regions::producers` | `crates/zetesis-ferraris/src/regions.rs:453` |
| struct | `zetesis_ferraris::regions::small::Refinements` | `crates/zetesis-ferraris/src/regions/small.rs:122` |
| struct | `zetesis_ferraris::regions::small::SharedCompletion` | `crates/zetesis-ferraris/src/regions/small.rs:542` |
| enum | `zetesis_ferraris::regions::small::SmallNarrowing` | `crates/zetesis-ferraris/src/regions/small.rs:352` |
| struct | `zetesis_ferraris::regions::small::SmallPolicy` | `crates/zetesis-ferraris/src/regions/small.rs:49` |
| struct | `zetesis_ferraris::regions::small::SmallStatistics` | `crates/zetesis-ferraris/src/regions/small.rs:366` |
| enum | `zetesis_ferraris::regions::small::Variant` | `crates/zetesis-ferraris/src/regions/small.rs:341` |
| struct | `zetesis_ferraris::slate::SlateId` | `crates/zetesis-ferraris/src/slate.rs:26` |
| struct | `zetesis_ferraris::slate::SlateRef` | `crates/zetesis-ferraris/src/slate.rs:79` |
| struct | `zetesis_ferraris::stratified::StratifiedAttempt` | `crates/zetesis-ferraris/src/stratified.rs:272` |
| enum | `zetesis_ferraris::stratified::StratifiedError` | `crates/zetesis-ferraris/src/stratified.rs:56` |
| struct | `zetesis_ferraris::stratified::StratifiedPlan` | `crates/zetesis-ferraris/src/stratified.rs:187` |
| struct | `zetesis_ferraris::stratified::StratifiedPlanLimits` | `crates/zetesis-ferraris/src/stratified.rs:23` |
| struct | `zetesis_ferraris::stratified::StratifiedPlanStatistics` | `crates/zetesis-ferraris/src/stratified.rs:155` |
| enum | `zetesis_ferraris::stratified::StratifiedResource` | `crates/zetesis-ferraris/src/stratified.rs:45` |
| struct | `zetesis_ferraris::support::SupportAttempt` | `crates/zetesis-ferraris/src/support.rs:69` |
| enum | `zetesis_ferraris::support::SupportError` | `crates/zetesis-ferraris/src/support.rs:24` |
| struct | `zetesis_ferraris::support::SupportLimits` | `crates/zetesis-ferraris/src/support.rs:15` |
| function | `zetesis_ferraris::support::support_restriction` | `crates/zetesis-ferraris/src/support.rs:104` |
| enum | `zetesis_ferraris::theory::AdmissionError` | `crates/zetesis-ferraris/src/theory.rs:397` |
| struct | `zetesis_ferraris::theory::AdmissionLimits` | `crates/zetesis-ferraris/src/theory.rs:368` |
| struct | `zetesis_ferraris::theory::FormulaParts` | `crates/zetesis-ferraris/src/theory.rs:294` |
| struct | `zetesis_ferraris::theory::FormulaSuffix` | `crates/zetesis-ferraris/src/theory.rs:477` |
| struct | `zetesis_ferraris::theory::FormulaTransaction` | `crates/zetesis-ferraris/src/theory.rs:516` |
| struct | `zetesis_ferraris::theory::FormulaView` | `crates/zetesis-ferraris/src/theory.rs:232` |
| struct | `zetesis_ferraris::theory::Interpretation` | `crates/zetesis-ferraris/src/theory.rs:1129` |
| struct | `zetesis_ferraris::theory::InterpretationWords` | `crates/zetesis-ferraris/src/theory.rs:1225` |
| struct | `zetesis_ferraris::theory::Node` | `crates/zetesis-ferraris/src/theory.rs:57` |
| enum | `zetesis_ferraris::theory::NodeView` | `crates/zetesis-ferraris/src/theory.rs:197` |
| struct | `zetesis_ferraris::theory::OperandSpan` | `crates/zetesis-ferraris/src/theory.rs:26` |
| struct | `zetesis_ferraris::theory::Theory` | `crates/zetesis-ferraris/src/theory.rs:858` |
| struct | `zetesis_ferraris::theory::TheoryAdmission` | `crates/zetesis-ferraris/src/theory.rs:771` |
| struct | `zetesis_ferraris::theory::numeric::ContributionRow` | `crates/zetesis-ferraris/src/theory/numeric.rs:9` |
| struct | `zetesis_ferraris::theory::numeric::ExtremumCutDescriptor` | `crates/zetesis-ferraris/src/theory/numeric.rs:44` |
| enum | `zetesis_ferraris::theory::numeric::NumericDomain` | `crates/zetesis-ferraris/src/theory/numeric.rs:18` |
| struct | `zetesis_ferraris::theory::numeric::NumericRow` | `crates/zetesis-ferraris/src/theory/numeric.rs:33` |
| struct | `zetesis_ferraris::theory::numeric::Threshold` | `crates/zetesis-ferraris/src/theory/numeric.rs:67` |
| struct | `zetesis_ferraris::theory::numeric::ThresholdDescriptor` | `crates/zetesis-ferraris/src/theory/numeric.rs:53` |
| module | `zetesis_ferraris::threshold_lowering` | `crates/zetesis-ferraris/src/threshold_lowering.rs:1` |
| enum | `zetesis_ferraris::threshold_lowering::Error` | `crates/zetesis-ferraris/src/threshold_lowering.rs:15` |
| struct | `zetesis_ferraris::threshold_lowering::Shape` | `crates/zetesis-ferraris/src/threshold_lowering.rs:24` |
| trait | `zetesis_ferraris::threshold_lowering::Sink` | `crates/zetesis-ferraris/src/threshold_lowering.rs:131` |
| function | `zetesis_ferraris::threshold_lowering::lower` | `crates/zetesis-ferraris/src/threshold_lowering.rs:179` |
| struct | `zetesis_ferraris::tight::TightAttempt` | `crates/zetesis-ferraris/src/tight.rs:541` |
| struct | `zetesis_ferraris::tight::TightCheck` | `crates/zetesis-ferraris/src/tight.rs:525` |
| struct | `zetesis_ferraris::tight::TightCheckLimits` | `crates/zetesis-ferraris/src/tight.rs:49` |
| enum | `zetesis_ferraris::tight::TightError` | `crates/zetesis-ferraris/src/tight.rs:90` |
| struct | `zetesis_ferraris::tight::TightPlan` | `crates/zetesis-ferraris/src/tight.rs:290` |
| struct | `zetesis_ferraris::tight::TightPlanLimits` | `crates/zetesis-ferraris/src/tight.rs:21` |
| struct | `zetesis_ferraris::tight::TightPlanStatistics` | `crates/zetesis-ferraris/src/tight.rs:265` |
| struct | `zetesis_ferraris::tight::TightProducer` | `crates/zetesis-ferraris/src/tight.rs:234` |
| enum | `zetesis_ferraris::tight::TightProducerKind` | `crates/zetesis-ferraris/src/tight.rs:166` |
| enum | `zetesis_ferraris::tight::TightResource` | `crates/zetesis-ferraris/src/tight.rs:77` |
| enum | `zetesis_ferraris::tight::TightVerdict` | `crates/zetesis-ferraris/src/tight.rs:507` |
| struct | `zetesis_ferraris::tight::evaluate::TightWorkspace` | `crates/zetesis-ferraris/src/tight/evaluate.rs:84` |

#### `zetesis-maintenance`

Exit 0. `format_version` 57, `crate_version` 0.9.0, `includes_private` False, public items 60.

| Kind | Path | Span |
| --- | --- | --- |
| module | `zetesis_maintenance` | `crates/zetesis-maintenance/src/lib.rs:1` |
| enum | `zetesis_maintenance::Error` | `crates/zetesis-maintenance/src/lib.rs:27` |
| module | `zetesis_maintenance::book` | `crates/zetesis-maintenance/src/book.rs:1` |
| struct | `zetesis_maintenance::book::Libraries` | `crates/zetesis-maintenance/src/book.rs:35` |
| struct | `zetesis_maintenance::book::Limits` | `crates/zetesis-maintenance/src/book.rs:18` |
| function | `zetesis_maintenance::book::select` | `crates/zetesis-maintenance/src/book.rs:104` |
| module | `zetesis_maintenance::coverage` | `crates/zetesis-maintenance/src/coverage.rs:1` |
| struct | `zetesis_maintenance::coverage::Floor` | `crates/zetesis-maintenance/src/coverage.rs:67` |
| constant | `zetesis_maintenance::coverage::MAX_INPUT_BYTES` | `crates/zetesis-maintenance/src/coverage.rs:16` |
| enum | `zetesis_maintenance::coverage::Mode` | `crates/zetesis-maintenance/src/coverage.rs:37` |
| constant | `zetesis_maintenance::coverage::SUPPORT_SOURCES` | `crates/zetesis-maintenance/src/coverage.rs:22` |
| struct | `zetesis_maintenance::coverage::physical::Group` | `crates/zetesis-maintenance/src/coverage/physical.rs:10` |
| struct | `zetesis_maintenance::coverage::physical::Selection` | `crates/zetesis-maintenance/src/coverage/physical.rs:24` |
| function | `zetesis_maintenance::coverage::physical::physical_result` | `crates/zetesis-maintenance/src/coverage/physical.rs:119` |
| function | `zetesis_maintenance::coverage::physical::selection` | `crates/zetesis-maintenance/src/coverage/physical.rs:46` |
| function | `zetesis_maintenance::coverage::previous_revision` | `crates/zetesis-maintenance/src/coverage.rs:125` |
| function | `zetesis_maintenance::coverage::ratchet` | `crates/zetesis-maintenance/src/coverage.rs:112` |
| function | `zetesis_maintenance::coverage::render` | `crates/zetesis-maintenance/src/coverage.rs:152` |
| struct | `zetesis_maintenance::coverage::toolchain::Metadata` | `crates/zetesis-maintenance/src/coverage/toolchain.rs:45` |
| struct | `zetesis_maintenance::coverage::toolchain::Observation` | `crates/zetesis-maintenance/src/coverage/toolchain.rs:24` |
| struct | `zetesis_maintenance::coverage::toolchain::Physical` | `crates/zetesis-maintenance/src/coverage/toolchain.rs:37` |
| struct | `zetesis_maintenance::coverage::toolchain::Tool` | `crates/zetesis-maintenance/src/coverage/toolchain.rs:14` |
| function | `zetesis_maintenance::coverage::toolchain::executable_identity` | `crates/zetesis-maintenance/src/coverage/toolchain.rs:168` |
| function | `zetesis_maintenance::coverage::toolchain::metadata` | `crates/zetesis-maintenance/src/coverage/toolchain.rs:110` |
| struct | `zetesis_maintenance::files::Limits` | `crates/zetesis-maintenance/src/files.rs:14` |
| module | `zetesis_maintenance::ignored` | `crates/zetesis-maintenance/src/ignored.rs:1` |
| struct | `zetesis_maintenance::ignored::campaigns::Campaign` | `crates/zetesis-maintenance/src/ignored/campaigns.rs:10` |
| function | `zetesis_maintenance::ignored::campaigns::campaigns` | `crates/zetesis-maintenance/src/ignored/campaigns.rs:56` |
| function | `zetesis_maintenance::ignored::check_runs` | `crates/zetesis-maintenance/src/ignored.rs:57` |
| function | `zetesis_maintenance::ignored::ran` | `crates/zetesis-maintenance/src/ignored.rs:39` |
| function | `zetesis_maintenance::ignored::selected` | `crates/zetesis-maintenance/src/ignored.rs:25` |
| struct | `zetesis_maintenance::ignored::sources::Ignored` | `crates/zetesis-maintenance/src/ignored/sources.rs:27` |
| enum | `zetesis_maintenance::ignored::sources::Target` | `crates/zetesis-maintenance/src/ignored/sources.rs:19` |
| function | `zetesis_maintenance::ignored::sources::ignored` | `crates/zetesis-maintenance/src/ignored/sources.rs:101` |
| module | `zetesis_maintenance::install` | `crates/zetesis-maintenance/src/install.rs:1` |
| function | `zetesis_maintenance::install::check` | `crates/zetesis-maintenance/src/install.rs:28` |
| function | `zetesis_maintenance::install::check_sibling_directory` | `crates/zetesis-maintenance/src/install.rs:73` |
| module | `zetesis_maintenance::inventory` | `crates/zetesis-maintenance/src/inventory.rs:1` |
| function | `zetesis_maintenance::inventory::authored` | `crates/zetesis-maintenance/src/inventory.rs:51` |
| function | `zetesis_maintenance::inventory::read` | `crates/zetesis-maintenance/src/inventory.rs:81` |
| function | `zetesis_maintenance::inventory::sources` | `crates/zetesis-maintenance/src/inventory.rs:20` |
| module | `zetesis_maintenance::invocations` | `crates/zetesis-maintenance/src/invocations.rs:1` |
| constant | `zetesis_maintenance::invocations::RECORD` | `crates/zetesis-maintenance/src/invocations.rs:19` |
| function | `zetesis_maintenance::invocations::check` | `crates/zetesis-maintenance/src/invocations.rs:43` |
| module | `zetesis_maintenance::links` | `crates/zetesis-maintenance/src/links.rs:1` |
| constant | `zetesis_maintenance::links::BOOK` | `crates/zetesis-maintenance/src/links.rs:24` |
| constant | `zetesis_maintenance::links::REPOSITORY` | `crates/zetesis-maintenance/src/links.rs:19` |
| function | `zetesis_maintenance::links::check` | `crates/zetesis-maintenance/src/links.rs:48` |
| module | `zetesis_maintenance::proofs` | `crates/zetesis-maintenance/src/proofs.rs:1` |
| struct | `zetesis_maintenance::proofs::Summary` | `crates/zetesis-maintenance/src/proofs.rs:38` |
| module | `zetesis_maintenance::proofs::capture` | `crates/zetesis-maintenance/src/proofs/capture.rs:1` |
| struct | `zetesis_maintenance::proofs::capture::Failure` | `crates/zetesis-maintenance/src/proofs/capture.rs:117` |
| enum | `zetesis_maintenance::proofs::capture::Phase` | `crates/zetesis-maintenance/src/proofs/capture.rs:100` |
| struct | `zetesis_maintenance::proofs::capture::Request` | `crates/zetesis-maintenance/src/proofs/capture.rs:82` |
| function | `zetesis_maintenance::proofs::capture::capture` | `crates/zetesis-maintenance/src/proofs/capture.rs:245` |
| struct | `zetesis_maintenance::proofs::inventory::Inventory` | `crates/zetesis-maintenance/src/proofs/inventory.rs:20` |
| function | `zetesis_maintenance::proofs::inventory::inventory` | `crates/zetesis-maintenance/src/proofs/inventory.rs:73` |
| struct | `zetesis_maintenance::proofs::source::Declaration` | `crates/zetesis-maintenance/src/proofs/source.rs:24` |
| function | `zetesis_maintenance::proofs::verify` | `crates/zetesis-maintenance/src/proofs.rs:56` |
| function | `zetesis_maintenance::proofs::verify_with_audit` | `crates/zetesis-maintenance/src/proofs.rs:70` |

#### `zetesis-objective`

Exit 0. `format_version` 57, `crate_version` 0.9.0, `includes_private` False, public items 31.

| Kind | Path | Span |
| --- | --- | --- |
| module | `zetesis_objective` | `crates/zetesis-objective/src/lib.rs:1` |
| struct | `zetesis_objective::condition::Condition` | `crates/zetesis-objective/src/condition.rs:143` |
| enum | `zetesis_objective::condition::ConditionError` | `crates/zetesis-objective/src/condition.rs:58` |
| enum | `zetesis_objective::condition::ConditionFailure` | `crates/zetesis-objective/src/condition.rs:104` |
| type_alias | `zetesis_objective::condition::ConditionIndex` | `crates/zetesis-objective/src/condition.rs:31` |
| struct | `zetesis_objective::condition::ConditionIter` | `crates/zetesis-objective/src/condition.rs:511` |
| enum | `zetesis_objective::condition::ConditionNode` | `crates/zetesis-objective/src/condition.rs:17` |
| type_alias | `zetesis_objective::condition::ConditionNodeRef` | `crates/zetesis-objective/src/condition.rs:33` |
| struct | `zetesis_objective::condition::ConditionNodes` | `crates/zetesis-objective/src/condition.rs:452` |
| struct | `zetesis_objective::error::Error` | `crates/zetesis-objective/src/error.rs:104` |
| enum | `zetesis_objective::error::ErrorKind` | `crates/zetesis-objective/src/error.rs:84` |
| struct | `zetesis_objective::error::Limits` | `crates/zetesis-objective/src/error.rs:5` |
| struct | `zetesis_objective::error::Statistics` | `crates/zetesis-objective/src/error.rs:28` |
| enum | `zetesis_objective::error::Stop` | `crates/zetesis-objective/src/error.rs:45` |
| function | `zetesis_objective::evaluate::evaluate` | `crates/zetesis-objective/src/evaluate.rs:170` |
| struct | `zetesis_objective::identity::PlanIdentity` | `crates/zetesis-objective/src/identity.rs:10` |
| enum | `zetesis_objective::program::AdmissionError` | `crates/zetesis-objective/src/program.rs:318` |
| struct | `zetesis_objective::program::AdmissionLimits` | `crates/zetesis-objective/src/program.rs:256` |
| enum | `zetesis_objective::program::AdmissionResource` | `crates/zetesis-objective/src/program.rs:299` |
| struct | `zetesis_objective::program::ObjectiveElement` | `crates/zetesis-objective/src/program.rs:223` |
| struct | `zetesis_objective::program::ObjectiveProgram` | `crates/zetesis-objective/src/program.rs:529` |
| struct | `zetesis_objective::program::ObjectiveTemplate` | `crates/zetesis-objective/src/program.rs:42` |
| struct | `zetesis_objective::program::ObjectiveTemplateIter` | `crates/zetesis-objective/src/program.rs:744` |
| struct | `zetesis_objective::program::ObjectiveTemplateRef` | `crates/zetesis-objective/src/program.rs:611` |
| struct | `zetesis_objective::program::ObjectiveTemplates` | `crates/zetesis-objective/src/program.rs:705` |
| enum | `zetesis_objective::program::WeightPolarity` | `crates/zetesis-objective/src/program.rs:19` |
| struct | `zetesis_objective::reduction::CostReduction` | `crates/zetesis-objective/src/reduction.rs:10` |
| function | `zetesis_objective::reduction::reduce_costs` | `crates/zetesis-objective/src/reduction.rs:44` |
| struct | `zetesis_objective::score::Contribution` | `crates/zetesis-objective/src/score.rs:12` |
| struct | `zetesis_objective::score::Evaluation` | `crates/zetesis-objective/src/score.rs:107` |
| struct | `zetesis_objective::score::Score` | `crates/zetesis-objective/src/score.rs:39` |

#### `zetesis-presentation`

Exit 0. `format_version` 57, `crate_version` 0.9.0, `includes_private` False, public items 13.

| Kind | Path | Span |
| --- | --- | --- |
| module | `zetesis_presentation` | `crates/zetesis-presentation/src/lib.rs:1` |
| enum | `zetesis_presentation::ColorMode` | `crates/zetesis-presentation/src/lib.rs:21` |
| enum | `zetesis_presentation::Role` | `crates/zetesis-presentation/src/lib.rs:33` |
| struct | `zetesis_presentation::streams::Streams` | `crates/zetesis-presentation/src/streams.rs:16` |
| struct | `zetesis_presentation::streams::TrackedWriter` | `crates/zetesis-presentation/src/streams.rs:65` |
| function | `zetesis_presentation::streams::color_disabled` | `crates/zetesis-presentation/src/streams.rs:43` |
| function | `zetesis_presentation::streams::terminal_width` | `crates/zetesis-presentation/src/streams.rs:51` |
| enum | `zetesis_presentation::table::Alignment` | `crates/zetesis-presentation/src/table.rs:9` |
| struct | `zetesis_presentation::table::Column` | `crates/zetesis-presentation/src/table.rs:18` |
| struct | `zetesis_presentation::table::Layout` | `crates/zetesis-presentation/src/table.rs:61` |
| struct | `zetesis_presentation::table::Row` | `crates/zetesis-presentation/src/table.rs:35` |
| struct | `zetesis_presentation::table::Table` | `crates/zetesis-presentation/src/table.rs:82` |
| enum | `zetesis_presentation::table::TableError` | `crates/zetesis-presentation/src/table.rs:90` |

#### `zetesis-reference-support`

Exit 0. `format_version` 57, `crate_version` 0.9.0, `includes_private` False, public items 28.

| Kind | Path | Span |
| --- | --- | --- |
| module | `zetesis_reference_support` | `crates/zetesis-reference-support/src/lib.rs:1` |
| function | `zetesis_reference_support::admit` | `crates/zetesis-reference-support/src/lib.rs:78` |
| struct | `zetesis_reference_support::bundle::BundleFixture` | `crates/zetesis-reference-support/src/bundle.rs:11` |
| function | `zetesis_reference_support::canonical` | `crates/zetesis-reference-support/src/lib.rs:45` |
| function | `zetesis_reference_support::exhaustive` | `crates/zetesis-reference-support/src/lib.rs:138` |
| function | `zetesis_reference_support::exhaustive_bundle_models` | `crates/zetesis-reference-support/src/lib.rs:179` |
| function | `zetesis_reference_support::exhaustive_models` | `crates/zetesis-reference-support/src/lib.rs:168` |
| function | `zetesis_reference_support::formula` | `crates/zetesis-reference-support/src/lib.rs:93` |
| function | `zetesis_reference_support::hybrid` | `crates/zetesis-reference-support/src/lib.rs:125` |
| function | `zetesis_reference_support::prepare` | `crates/zetesis-reference-support/src/lib.rs:101` |
| function | `zetesis_reference_support::prepared` | `crates/zetesis-reference-support/src/lib.rs:115` |
| module | `zetesis_reference_support::resource_limits` | `crates/zetesis-reference-support/src/resource_limits.rs:1` |
| function | `zetesis_reference_support::resource_limits::admission` | `crates/zetesis-reference-support/src/resource_limits.rs:432` |
| function | `zetesis_reference_support::resource_limits::admission_formula` | `crates/zetesis-reference-support/src/resource_limits.rs:446` |
| function | `zetesis_reference_support::resource_limits::aggregate` | `crates/zetesis-reference-support/src/resource_limits.rs:525` |
| function | `zetesis_reference_support::resource_limits::bundle` | `crates/zetesis-reference-support/src/resource_limits.rs:459` |
| function | `zetesis_reference_support::resource_limits::bundle_loading` | `crates/zetesis-reference-support/src/resource_limits.rs:550` |
| function | `zetesis_reference_support::resource_limits::expansion` | `crates/zetesis-reference-support/src/resource_limits.rs:410` |
| function | `zetesis_reference_support::resource_limits::expansion_default` | `crates/zetesis-reference-support/src/resource_limits.rs:422` |
| function | `zetesis_reference_support::resource_limits::formula` | `crates/zetesis-reference-support/src/resource_limits.rs:389` |
| function | `zetesis_reference_support::resource_limits::formula_aggregate` | `crates/zetesis-reference-support/src/resource_limits.rs:537` |
| function | `zetesis_reference_support::resource_limits::formula_default` | `crates/zetesis-reference-support/src/resource_limits.rs:401` |
| function | `zetesis_reference_support::resource_limits::formula_objective` | `crates/zetesis-reference-support/src/resource_limits.rs:509` |
| function | `zetesis_reference_support::resource_limits::formula_observation` | `crates/zetesis-reference-support/src/resource_limits.rs:496` |
| function | `zetesis_reference_support::resource_limits::objective_plan` | `crates/zetesis-reference-support/src/resource_limits.rs:562` |
| function | `zetesis_reference_support::resource_limits::observation` | `crates/zetesis-reference-support/src/resource_limits.rs:484` |
| function | `zetesis_reference_support::resource_limits::observation_evaluation` | `crates/zetesis-reference-support/src/resource_limits.rs:576` |
| function | `zetesis_reference_support::resource_limits::program` | `crates/zetesis-reference-support/src/resource_limits.rs:471` |

#### `zetesis-stable`

Exit 0. `format_version` 57, `crate_version` 0.9.0, `includes_private` False, public items 51.

| Kind | Path | Span |
| --- | --- | --- |
| module | `zetesis_stable` | `crates/zetesis-stable/src/lib.rs:1` |
| struct | `zetesis_stable::budget::SearchLimits` | `crates/zetesis-stable/src/budget.rs:16` |
| struct | `zetesis_stable::budget::SearchStatistics` | `crates/zetesis-stable/src/budget.rs:39` |
| struct | `zetesis_stable::checked::CheckedInterpretation` | `crates/zetesis-stable/src/checked.rs:21` |
| struct | `zetesis_stable::checked::StableInterpretation` | `crates/zetesis-stable/src/checked.rs:75` |
| function | `zetesis_stable::checked::check_interpretation` | `crates/zetesis-stable/src/checked.rs:105` |
| struct | `zetesis_stable::constraint_refutation::ConstraintRefutationStatistics` | `crates/zetesis-stable/src/constraint_refutation.rs:93` |
| enum | `zetesis_stable::error::Incomplete` | `crates/zetesis-stable/src/error.rs:7` |
| enum | `zetesis_stable::ferraris::Check` | `crates/zetesis-stable/src/ferraris.rs:119` |
| struct | `zetesis_stable::ferraris::ConstructionAttempt` | `crates/zetesis-stable/src/ferraris.rs:367` |
| struct | `zetesis_stable::ferraris::Limits` | `crates/zetesis-stable/src/ferraris.rs:53` |
| struct | `zetesis_stable::ferraris::StableModels` | `crates/zetesis-stable/src/ferraris.rs:337` |
| struct | `zetesis_stable::ferraris::Statistics` | `crates/zetesis-stable/src/ferraris.rs:140` |
| enum | `zetesis_stable::ferraris::batch::BatchError` | `crates/zetesis-stable/src/ferraris/batch.rs:117` |
| struct | `zetesis_stable::ferraris::batch::BatchLimits` | `crates/zetesis-stable/src/ferraris/batch.rs:74` |
| struct | `zetesis_stable::ferraris::batch::BatchStatistics` | `crates/zetesis-stable/src/ferraris/batch.rs:89` |
| enum | `zetesis_stable::ferraris::batch::BatchVerdict` | `crates/zetesis-stable/src/ferraris/batch.rs:58` |
| enum | `zetesis_stable::ferraris::batch::Lookahead` | `crates/zetesis-stable/src/ferraris/batch.rs:203` |
| enum | `zetesis_stable::ferraris::batch::LookaheadDeclined` | `crates/zetesis-stable/src/ferraris/batch.rs:221` |
| enum | `zetesis_stable::ferraris::batch::SlateProposal` | `crates/zetesis-stable/src/ferraris/batch.rs:187` |
| struct | `zetesis_stable::ferraris::batch::SlateTicket` | `crates/zetesis-stable/src/ferraris/batch.rs:167` |
| enum | `zetesis_stable::ferraris::batch::regional::RegionalOutcome` | `crates/zetesis-stable/src/ferraris/batch/regional.rs:15` |
| struct | `zetesis_stable::ferraris::batch::regional::RegionalPass` | `crates/zetesis-stable/src/ferraris/batch/regional.rs:28` |
| enum | `zetesis_stable::ferraris::certified::types::CertificateError` | `crates/zetesis-stable/src/ferraris/certified/types.rs:48` |
| struct | `zetesis_stable::ferraris::certified::types::CertificateLimits` | `crates/zetesis-stable/src/ferraris/certified/types.rs:12` |
| enum | `zetesis_stable::ferraris::certified::types::CertificateOrder` | `crates/zetesis-stable/src/ferraris/certified/types.rs:24` |
| enum | `zetesis_stable::ferraris::certified::types::CertificatePlanStatistics` | `crates/zetesis-stable/src/ferraris/certified/types.rs:36` |
| struct | `zetesis_stable::ferraris::certified::types::CertifiedStatistics` | `crates/zetesis-stable/src/ferraris/certified/types.rs:85` |
| function | `zetesis_stable::ferraris::check` | `crates/zetesis-stable/src/ferraris.rs:195` |
| struct | `zetesis_stable::ferraris::completion::CompletionExecutor` | `crates/zetesis-stable/src/ferraris/completion.rs:87` |
| struct | `zetesis_stable::ferraris::completion::CompletionStatistics` | `crates/zetesis-stable/src/ferraris/completion.rs:28` |
| struct | `zetesis_stable::ferraris::completion::observations::RegionalObservations` | `crates/zetesis-stable/src/ferraris/completion/observations.rs:56` |
| struct | `zetesis_stable::ferraris::completion::observations::RegionalQueryObservation` | `crates/zetesis-stable/src/ferraris/completion/observations.rs:30` |
| struct | `zetesis_stable::ferraris::completion::observations::RegionalSlotObservation` | `crates/zetesis-stable/src/ferraris/completion/observations.rs:47` |
| enum | `zetesis_stable::ferraris::completion::observations::RegionalSlotState` | `crates/zetesis-stable/src/ferraris/completion/observations.rs:14` |
| struct | `zetesis_stable::ferraris::learned::LearnedStore` | `crates/zetesis-stable/src/ferraris/learned.rs:23` |
| enum | `zetesis_stable::ferraris::parallel_regions::Engagement` | `crates/zetesis-stable/src/ferraris/parallel_regions.rs:138` |
| enum | `zetesis_stable::ferraris::parallel_regions::QueryDivision` | `crates/zetesis-stable/src/ferraris/parallel_regions.rs:183` |
| enum | `zetesis_stable::ferraris::regions::FrontierOrder` | `crates/zetesis-stable/src/ferraris/regions.rs:213` |
| struct | `zetesis_stable::ferraris::regions::GeneratorOrderStatistics` | `crates/zetesis-stable/src/ferraris/regions.rs:272` |
| enum | `zetesis_stable::ferraris::regions::GeneratorOrderStatus` | `crates/zetesis-stable/src/ferraris/regions.rs:240` |
| struct | `zetesis_stable::ferraris::regions::QueryDivisionStatistics` | `crates/zetesis-stable/src/ferraris/regions.rs:307` |
| struct | `zetesis_stable::ferraris::regions::RegionCounts` | `crates/zetesis-stable/src/ferraris/regions.rs:61` |
| struct | `zetesis_stable::ferraris::regions::RegionSearchStatistics` | `crates/zetesis-stable/src/ferraris/regions.rs:168` |
| enum | `zetesis_stable::ferraris::regions::RegionWalkEngagement` | `crates/zetesis-stable/src/ferraris/regions.rs:327` |
| struct | `zetesis_stable::ferraris::regions::RegionWorkerStatistics` | `crates/zetesis-stable/src/ferraris/regions.rs:287` |
| struct | `zetesis_stable::reduct::InnerPreparationStatistics` | `crates/zetesis-stable/src/reduct.rs:49` |
| struct | `zetesis_stable::reduct::ReductStatistics` | `crates/zetesis-stable/src/reduct.rs:22` |
| struct | `zetesis_stable::streamed_constraints::StreamedConstraints` | `crates/zetesis-stable/src/streamed_constraints.rs:41` |
| struct | `zetesis_stable::timing::PhaseMeasurement` | `crates/zetesis-stable/src/timing.rs:8` |
| struct | `zetesis_stable::timing::SearchPhaseTimings` | `crates/zetesis-stable/src/timing.rs:51` |

#### `zetesis-telemetry`

Exit 0. `format_version` 57, `crate_version` 0.9.0, `includes_private` False, public items 8.

| Kind | Path | Span |
| --- | --- | --- |
| module | `zetesis_telemetry` | `crates/zetesis-telemetry/src/lib.rs:1` |
| enum | `zetesis_telemetry::GroundingMode` | `crates/zetesis-telemetry/src/lib.rs:46` |
| enum | `zetesis_telemetry::SolveStage` | `crates/zetesis-telemetry/src/lib.rs:13` |
| struct | `zetesis_telemetry::StageMeasurement` | `crates/zetesis-telemetry/src/lib.rs:92` |
| struct | `zetesis_telemetry::StageRecorder` | `crates/zetesis-telemetry/src/lib.rs:216` |
| struct | `zetesis_telemetry::StageSpan` | `crates/zetesis-telemetry/src/lib.rs:391` |
| struct | `zetesis_telemetry::StageTimings` | `crates/zetesis-telemetry/src/lib.rs:119` |
| enum | `zetesis_telemetry::TerminalBaseMark` | `crates/zetesis-telemetry/src/lib.rs:69` |

#### `zetesis-test-support`

Exit 0. `format_version` 57, `crate_version` 0.9.0, `includes_private` False, public items 56.

| Kind | Path | Span |
| --- | --- | --- |
| module | `zetesis_test_support` | `crates/zetesis-test-support/src/lib.rs:1` |
| module | `zetesis_test_support::counts` | `crates/zetesis-test-support/src/counts.rs:1` |
| function | `zetesis_test_support::counts::nonzero` | `crates/zetesis-test-support/src/counts.rs:10` |
| module | `zetesis_test_support::document` | `crates/zetesis-test-support/src/document.rs:1` |
| function | `zetesis_test_support::document::spelled` | `crates/zetesis-test-support/src/document.rs:14` |
| module | `zetesis_test_support::fixtures` | `crates/zetesis-test-support/src/fixtures.rs:1` |
| constant | `zetesis_test_support::fixtures::COMPARISON_GENERATORS` | `crates/zetesis-test-support/src/fixtures.rs:30` |
| constant | `zetesis_test_support::fixtures::CURRENT_PHASE_STATISTICS` | `crates/zetesis-test-support/src/fixtures.rs:9` |
| constant | `zetesis_test_support::fixtures::FORMULA_GPU_STATISTICS` | `crates/zetesis-test-support/src/fixtures.rs:22` |
| constant | `zetesis_test_support::fixtures::NEGATIVE_HEADS` | `crates/zetesis-test-support/src/fixtures.rs:34` |
| constant | `zetesis_test_support::fixtures::PHASE_STATISTICS` | `crates/zetesis-test-support/src/fixtures.rs:4` |
| constant | `zetesis_test_support::fixtures::SINGLETON_HEADS` | `crates/zetesis-test-support/src/fixtures.rs:38` |
| constant | `zetesis_test_support::fixtures::STAGE_STATISTICS` | `crates/zetesis-test-support/src/fixtures.rs:13` |
| constant | `zetesis_test_support::fixtures::ZERO_DIVISOR` | `crates/zetesis-test-support/src/fixtures.rs:26` |
| module | `zetesis_test_support::harness` | `crates/zetesis-test-support/src/harness.rs:1` |
| function | `zetesis_test_support::harness::test_name` | `crates/zetesis-test-support/src/harness.rs:8` |
| module | `zetesis_test_support::io` | `crates/zetesis-test-support/src/io.rs:1` |
| struct | `zetesis_test_support::io::BoundedText` | `crates/zetesis-test-support/src/io.rs:204` |
| struct | `zetesis_test_support::io::BoundedWriter` | `crates/zetesis-test-support/src/io.rs:31` |
| constant | `zetesis_test_support::io::CLOSED` | `crates/zetesis-test-support/src/io.rs:19` |
| struct | `zetesis_test_support::io::Chunks` | `crates/zetesis-test-support/src/io.rs:128` |
| struct | `zetesis_test_support::io::ChunksFailingAt` | `crates/zetesis-test-support/src/io.rs:165` |
| struct | `zetesis_test_support::io::Closed` | `crates/zetesis-test-support/src/io.rs:75` |
| constant | `zetesis_test_support::io::FAILED` | `crates/zetesis-test-support/src/io.rs:22` |
| constant | `zetesis_test_support::io::FULL` | `crates/zetesis-test-support/src/io.rs:16` |
| struct | `zetesis_test_support::io::FailAt` | `crates/zetesis-test-support/src/io.rs:93` |
| module | `zetesis_test_support::programs` | `crates/zetesis-test-support/src/programs.rs:1` |
| function | `zetesis_test_support::programs::atom` | `crates/zetesis-test-support/src/programs.rs:12` |
| function | `zetesis_test_support::programs::fact` | `crates/zetesis-test-support/src/programs.rs:131` |
| function | `zetesis_test_support::programs::function` | `crates/zetesis-test-support/src/programs.rs:112` |
| function | `zetesis_test_support::programs::model` | `crates/zetesis-test-support/src/programs.rs:91` |
| function | `zetesis_test_support::programs::nullary` | `crates/zetesis-test-support/src/programs.rs:73` |
| function | `zetesis_test_support::programs::nullary_pattern` | `crates/zetesis-test-support/src/programs.rs:82` |
| function | `zetesis_test_support::programs::number` | `crates/zetesis-test-support/src/programs.rs:122` |
| function | `zetesis_test_support::programs::numbered` | `crates/zetesis-test-support/src/programs.rs:32` |
| function | `zetesis_test_support::programs::pattern` | `crates/zetesis-test-support/src/programs.rs:22` |
| function | `zetesis_test_support::programs::signed` | `crates/zetesis-test-support/src/programs.rs:50` |
| function | `zetesis_test_support::programs::signed_numbered` | `crates/zetesis-test-support/src/programs.rs:60` |
| function | `zetesis_test_support::programs::unary` | `crates/zetesis-test-support/src/programs.rs:41` |
| function | `zetesis_test_support::programs::value` | `crates/zetesis-test-support/src/programs.rs:106` |
| function | `zetesis_test_support::programs::variable` | `crates/zetesis-test-support/src/programs.rs:97` |
| module | `zetesis_test_support::records` | `crates/zetesis-test-support/src/records.rs:1` |
| type_alias | `zetesis_test_support::records::Models` | `crates/zetesis-test-support/src/records.rs:14` |
| type_alias | `zetesis_test_support::records::Records` | `crates/zetesis-test-support/src/records.rs:11` |
| module | `zetesis_test_support::repository` | `crates/zetesis-test-support/src/repository.rs:1` |
| function | `zetesis_test_support::repository::correctness` | `crates/zetesis-test-support/src/repository.rs:19` |
| function | `zetesis_test_support::repository::examples` | `crates/zetesis-test-support/src/repository.rs:13` |
| function | `zetesis_test_support::repository::kr_domains` | `crates/zetesis-test-support/src/repository.rs:31` |
| function | `zetesis_test_support::repository::root` | `crates/zetesis-test-support/src/repository.rs:7` |
| function | `zetesis_test_support::repository::upstream` | `crates/zetesis-test-support/src/repository.rs:25` |
| module | `zetesis_test_support::scripts` | `crates/zetesis-test-support/src/scripts.rs:1` |
| function | `zetesis_test_support::scripts::executable` | `crates/zetesis-test-support/src/scripts.rs:21` |
| function | `zetesis_test_support::scripts::quote` | `crates/zetesis-test-support/src/scripts.rs:11` |
| module | `zetesis_test_support::thresholds` | `crates/zetesis-test-support/src/thresholds.rs:1` |
| trait | `zetesis_test_support::thresholds::Threshold` | `crates/zetesis-test-support/src/thresholds.rs:4` |
| function | `zetesis_test_support::thresholds::first_success` | `crates/zetesis-test-support/src/thresholds.rs:39` |

#### `zetesis-themelios`

Exit 0. `format_version` 57, `crate_version` 0.9.0, `includes_private` False, public items 167.

| Kind | Path | Span |
| --- | --- | --- |
| module | `zetesis_themelios` | `crates/zetesis-themelios/src/lib.rs:1` |
| struct | `zetesis_themelios::AdmissionOptions` | `crates/zetesis-themelios/src/lib.rs:172` |
| enum | `zetesis_themelios::bundle::BundleError` | `crates/zetesis-themelios/src/bundle.rs:283` |
| enum | `zetesis_themelios::bundle::BundleIoOperation` | `crates/zetesis-themelios/src/bundle.rs:267` |
| struct | `zetesis_themelios::bundle::BundleLimits` | `crates/zetesis-themelios/src/bundle.rs:22` |
| enum | `zetesis_themelios::bundle::BundleResource` | `crates/zetesis-themelios/src/bundle.rs:248` |
| struct | `zetesis_themelios::bundle::BundleRoot` | `crates/zetesis-themelios/src/bundle.rs:49` |
| struct | `zetesis_themelios::bundle::BundleSource` | `crates/zetesis-themelios/src/bundle.rs:118` |
| struct | `zetesis_themelios::bundle::IncludeEdge` | `crates/zetesis-themelios/src/bundle.rs:79` |
| enum | `zetesis_themelios::bundle::IncludeResolution` | `crates/zetesis-themelios/src/bundle.rs:68` |
| struct | `zetesis_themelios::bundle::SourceBundle` | `crates/zetesis-themelios/src/bundle.rs:168` |
| enum | `zetesis_themelios::bundle_admission::BundleAdmissionError` | `crates/zetesis-themelios/src/bundle_admission.rs:41` |
| struct | `zetesis_themelios::bundle_admission::BundleAdmissionOptions` | `crates/zetesis-themelios/src/bundle_admission.rs:16` |
| struct | `zetesis_themelios::constraint_allowance::ConstraintAllowance` | `crates/zetesis-themelios/src/constraint_allowance.rs:27` |
| enum | `zetesis_themelios::diagnostic::AdmissionFailure` | `crates/zetesis-themelios/src/diagnostic.rs:179` |
| enum | `zetesis_themelios::diagnostic::InputLimit` | `crates/zetesis-themelios/src/diagnostic.rs:16` |
| enum | `zetesis_themelios::diagnostic::ProfileFeature` | `crates/zetesis-themelios/src/diagnostic.rs:41` |
| struct | `zetesis_themelios::diagnostic::SyntaxFailure` | `crates/zetesis-themelios/src/diagnostic.rs:137` |
| enum | `zetesis_themelios::expansion::ExpansionFailure` | `crates/zetesis-themelios/src/expansion.rs:128` |
| struct | `zetesis_themelios::expansion::ExpansionLimits` | `crates/zetesis-themelios/src/expansion.rs:14` |
| enum | `zetesis_themelios::expansion::ExpansionResource` | `crates/zetesis-themelios/src/expansion.rs:104` |
| struct | `zetesis_themelios::expansion::ExpansionUsage` | `crates/zetesis-themelios/src/expansion.rs:89` |
| struct | `zetesis_themelios::formula::AdmittedFormula` | `crates/zetesis-themelios/src/formula.rs:714` |
| struct | `zetesis_themelios::formula::AdmittedFormulaBundle` | `crates/zetesis-themelios/src/formula.rs:889` |
| enum | `zetesis_themelios::formula::AnalysisBasis` | `crates/zetesis-themelios/src/formula.rs:1094` |
| struct | `zetesis_themelios::formula::FormulaBundleFailure` | `crates/zetesis-themelios/src/formula.rs:1060` |
| enum | `zetesis_themelios::formula::FormulaFailure` | `crates/zetesis-themelios/src/formula.rs:299` |
| struct | `zetesis_themelios::formula::FormulaLimits` | `crates/zetesis-themelios/src/formula.rs:35` |
| enum | `zetesis_themelios::formula::FormulaResource` | `crates/zetesis-themelios/src/formula.rs:213` |
| function | `zetesis_themelios::formula::admit_bundle_formula` | `crates/zetesis-themelios/src/formula.rs:1462` |
| function | `zetesis_themelios::formula::admit_bundle_formula_with_grounding_observer` | `crates/zetesis-themelios/src/formula.rs:1476` |
| function | `zetesis_themelios::formula::admit_formula` | `crates/zetesis-themelios/src/formula.rs:1266` |
| function | `zetesis_themelios::formula::admit_formula_with_grounding_observer` | `crates/zetesis-themelios/src/formula.rs:1281` |
| function | `zetesis_themelios::formula::admit_program_formula` | `crates/zetesis-themelios/src/formula.rs:1334` |
| struct | `zetesis_themelios::formula::preparation::PreparedFormula` | `crates/zetesis-themelios/src/formula/preparation.rs:67` |
| struct | `zetesis_themelios::formula::preparation::PreparedFormulaBundle` | `crates/zetesis-themelios/src/formula/preparation.rs:426` |
| function | `zetesis_themelios::formula::prepare_bundle_formula` | `crates/zetesis-themelios/src/formula.rs:1494` |
| function | `zetesis_themelios::formula::prepare_bundle_formula_with_cancellation` | `crates/zetesis-themelios/src/formula.rs:1509` |
| function | `zetesis_themelios::formula::prepare_formula` | `crates/zetesis-themelios/src/formula.rs:1318` |
| function | `zetesis_themelios::formula::prepare_program_formula` | `crates/zetesis-themelios/src/formula.rs:1362` |
| enum | `zetesis_themelios::formula::program::FormulaPurpose` | `crates/zetesis-themelios/src/formula/program.rs:13` |
| struct | `zetesis_themelios::formula::program::ProgramFormulaOptions` | `crates/zetesis-themelios/src/formula/program.rs:38` |
| function | `zetesis_themelios::formula::program::prepare_program_formula_with` | `crates/zetesis-themelios/src/formula/program.rs:92` |
| function | `zetesis_themelios::formula::program::validate_program_formula` | `crates/zetesis-themelios/src/formula/program.rs:62` |
| struct | `zetesis_themelios::formula_count_plan::CountPlan` | `crates/zetesis-themelios/src/formula_count_plan.rs:234` |
| struct | `zetesis_themelios::formula_count_plan::CountPlanFailure` | `crates/zetesis-themelios/src/formula_count_plan.rs:175` |
| enum | `zetesis_themelios::formula_count_plan::CountPlanFailureKind` | `crates/zetesis-themelios/src/formula_count_plan.rs:134` |
| struct | `zetesis_themelios::formula_count_plan::CountPlanLimits` | `crates/zetesis-themelios/src/formula_count_plan.rs:76` |
| enum | `zetesis_themelios::formula_count_plan::CountPlanResource` | `crates/zetesis-themelios/src/formula_count_plan.rs:117` |
| struct | `zetesis_themelios::formula_count_plan::CountPlanStatistics` | `crates/zetesis-themelios/src/formula_count_plan.rs:153` |
| enum | `zetesis_themelios::formula_count_plan::CountPlanStatus` | `crates/zetesis-themelios/src/formula_count_plan.rs:271` |
| struct | `zetesis_themelios::formula_count_plan::RequiredChoices` | `crates/zetesis-themelios/src/formula_count_plan.rs:28` |
| struct | `zetesis_themelios::formula_domains::numeric_ir::NumericAnalysis` | `crates/zetesis-themelios/src/formula_domains/numeric_ir/mod.rs:34` |
| enum | `zetesis_themelios::formula_domains::numeric_ir::census::NumericBody` | `crates/zetesis-themelios/src/formula_domains/numeric_ir/census.rs:65` |
| struct | `zetesis_themelios::formula_domains::numeric_ir::census::NumericCensus` | `crates/zetesis-themelios/src/formula_domains/numeric_ir/census.rs:17` |
| struct | `zetesis_themelios::formula_domains::numeric_ir::census::NumericComparison` | `crates/zetesis-themelios/src/formula_domains/numeric_ir/census.rs:92` |
| enum | `zetesis_themelios::formula_domains::numeric_ir::census::NumericOperand` | `crates/zetesis-themelios/src/formula_domains/numeric_ir/census.rs:79` |
| struct | `zetesis_themelios::formula_domains::numeric_ir::census::NumericRuleAnalysis` | `crates/zetesis-themelios/src/formula_domains/numeric_ir/census.rs:111` |
| enum | `zetesis_themelios::formula_hybrid::ConstraintCheckCause` | `crates/zetesis-themelios/src/formula_hybrid.rs:639` |
| struct | `zetesis_themelios::formula_hybrid::ConstraintCheckFailure` | `crates/zetesis-themelios/src/formula_hybrid.rs:736` |
| struct | `zetesis_themelios::formula_hybrid::ConstraintCheckLimits` | `crates/zetesis-themelios/src/formula_hybrid.rs:572` |
| struct | `zetesis_themelios::formula_hybrid::ConstraintCheckStatistics` | `crates/zetesis-themelios/src/formula_hybrid.rs:601` |
| struct | `zetesis_themelios::formula_hybrid::ConstraintChecker` | `crates/zetesis-themelios/src/formula_hybrid.rs:776` |
| enum | `zetesis_themelios::formula_hybrid::ConstraintRegionVerdict` | `crates/zetesis-themelios/src/formula_hybrid.rs:626` |
| enum | `zetesis_themelios::formula_hybrid::ConstraintVerdict` | `crates/zetesis-themelios/src/formula_hybrid.rs:613` |
| enum | `zetesis_themelios::formula_hybrid::HybridFeature` | `crates/zetesis-themelios/src/formula_hybrid.rs:39` |
| struct | `zetesis_themelios::formula_hybrid::HybridFormula` | `crates/zetesis-themelios/src/formula_hybrid.rs:107` |
| struct | `zetesis_themelios::formula_hybrid::StreamedCore` | `crates/zetesis-themelios/src/formula_hybrid.rs:81` |
| enum | `zetesis_themelios::formula_hybrid::consequences::ConstraintConsequence` | `crates/zetesis-themelios/src/formula_hybrid/consequences.rs:46` |
| enum | `zetesis_themelios::formula_hybrid::consequences::ConstraintRegionPass` | `crates/zetesis-themelios/src/formula_hybrid/consequences.rs:36` |
| struct | `zetesis_themelios::formula_ir::comparison_forms::ComparisonForms` | `crates/zetesis-themelios/src/formula_ir/comparison_forms.rs:25` |
| enum | `zetesis_themelios::formula_keys::KeyAnalysis` | `crates/zetesis-themelios/src/formula_keys.rs:89` |
| struct | `zetesis_themelios::formula_source::AcyclicSource` | `crates/zetesis-themelios/src/formula_source.rs:52` |
| enum | `zetesis_themelios::formula_source::SourceAdmission` | `crates/zetesis-themelios/src/formula_source.rs:23` |
| struct | `zetesis_themelios::formula_source::SourceEvaluationStatistics` | `crates/zetesis-themelios/src/formula_source.rs:33` |
| enum | `zetesis_themelios::formula_terminal::BaseKind` | `crates/zetesis-themelios/src/formula_terminal.rs:54` |
| enum | `zetesis_themelios::formula_terminal::FormulaMaterialization` | `crates/zetesis-themelios/src/formula_terminal.rs:32` |
| enum | `zetesis_themelios::formula_terminal::TerminalBase` | `crates/zetesis-themelios/src/formula_terminal.rs:67` |
| struct | `zetesis_themelios::formula_terminal::TerminalFormula` | `crates/zetesis-themelios/src/formula_terminal.rs:103` |
| struct | `zetesis_themelios::formula_terminal::reconstruct::ReconstructionCharges` | `crates/zetesis-themelios/src/formula_terminal/reconstruct.rs:17` |
| enum | `zetesis_themelios::formula_terminal::reconstruct::ReconstructionError` | `crates/zetesis-themelios/src/formula_terminal/reconstruct.rs:76` |
| struct | `zetesis_themelios::formula_terminal::reconstruct::ReconstructionStatistics` | `crates/zetesis-themelios/src/formula_terminal/reconstruct.rs:49` |
| struct | `zetesis_themelios::formula_terminal::reconstruct::TerminalReconstruction` | `crates/zetesis-themelios/src/formula_terminal/reconstruct.rs:190` |
| enum | `zetesis_themelios::formula_warning::FormulaWarning` | `crates/zetesis-themelios/src/formula_warning.rs:20` |
| enum | `zetesis_themelios::grounding_observer::DomainObservation` | `crates/zetesis-themelios/src/grounding_observer.rs:27` |
| trait | `zetesis_themelios::grounding_observer::GroundingObserver` | `crates/zetesis-themelios/src/grounding_observer.rs:43` |
| trait | `zetesis_themelios::grounding_observer::OperatorObserver` | `crates/zetesis-themelios/src/grounding_observer.rs:16` |
| enum | `zetesis_themelios::grounding_observer::profile::GroundingOperator` | `crates/zetesis-themelios/src/grounding_observer/profile.rs:15` |
| enum | `zetesis_themelios::grounding_observer::profile::GroundingOutcome` | `crates/zetesis-themelios/src/grounding_observer/profile.rs:121` |
| enum | `zetesis_themelios::grounding_observer::profile::GroundingPhase` | `crates/zetesis-themelios/src/grounding_observer/profile.rs:65` |
| struct | `zetesis_themelios::grounding_observer::profile::GroundingWork` | `crates/zetesis-themelios/src/grounding_observer/profile.rs:158` |
| struct | `zetesis_themelios::grounding_options::GroundingOptions` | `crates/zetesis-themelios/src/grounding_options.rs:28` |
| enum | `zetesis_themelios::grounding_options::JoinStrategy` | `crates/zetesis-themelios/src/grounding_options.rs:5` |
| struct | `zetesis_themelios::metadata::Directives` | `crates/zetesis-themelios/src/metadata.rs:92` |
| struct | `zetesis_themelios::metadata::LocatedDirective` | `crates/zetesis-themelios/src/metadata.rs:74` |
| enum | `zetesis_themelios::metadata::SourceDirective` | `crates/zetesis-themelios/src/metadata.rs:44` |
| struct | `zetesis_themelios::metadata::SourceMetadata` | `crates/zetesis-themelios/src/metadata.rs:151` |
| enum | `zetesis_themelios::metadata::compile::MetadataError` | `crates/zetesis-themelios/src/metadata/compile.rs:85` |
| enum | `zetesis_themelios::metadata::compile::MetadataFeature` | `crates/zetesis-themelios/src/metadata/compile.rs:74` |
| struct | `zetesis_themelios::metadata::compile::MetadataLimits` | `crates/zetesis-themelios/src/metadata/compile.rs:20` |
| enum | `zetesis_themelios::metadata::compile::MetadataResource` | `crates/zetesis-themelios/src/metadata/compile.rs:59` |
| struct | `zetesis_themelios::metadata::projective::ProjectDirectives` | `crates/zetesis-themelios/src/metadata/projective.rs:12` |
| struct | `zetesis_themelios::metadata::projective::ProjectiveDomain` | `crates/zetesis-themelios/src/metadata/projective.rs:63` |
| type_alias | `zetesis_themelios::metadata::selection::AtomSelection` | `crates/zetesis-themelios/src/metadata/selection.rs:120` |
| enum | `zetesis_themelios::metadata::selection::AtomSelectionError` | `crates/zetesis-themelios/src/metadata/selection.rs:164` |
| struct | `zetesis_themelios::metadata::selection::AtomSelectionLimits` | `crates/zetesis-themelios/src/metadata/selection.rs:145` |
| struct | `zetesis_themelios::metadata::selection::OutputSelection` | `crates/zetesis-themelios/src/metadata/selection.rs:115` |
| struct | `zetesis_themelios::metadata::selection::PreparedSelection` | `crates/zetesis-themelios/src/metadata/selection.rs:341` |
| struct | `zetesis_themelios::metadata::selection::Signatures` | `crates/zetesis-themelios/src/metadata/selection.rs:16` |
| enum | `zetesis_themelios::metadata::vocabulary::MetadataStorageError` | `crates/zetesis-themelios/src/metadata/vocabulary.rs:38` |
| struct | `zetesis_themelios::metadata::vocabulary::MetadataStorageLimits` | `crates/zetesis-themelios/src/metadata/vocabulary.rs:21` |
| module | `zetesis_themelios::objective_bound` | `crates/zetesis-themelios/src/objective_bound.rs:1` |
| struct | `zetesis_themelios::objective_bound::ObjectiveBound` | `crates/zetesis-themelios/src/objective_bound.rs:379` |
| struct | `zetesis_themelios::objective_bound::ObjectiveBoundError` | `crates/zetesis-themelios/src/objective_bound.rs:169` |
| enum | `zetesis_themelios::objective_bound::ObjectiveBoundErrorKind` | `crates/zetesis-themelios/src/objective_bound.rs:141` |
| struct | `zetesis_themelios::objective_bound::ObjectiveBoundLimits` | `crates/zetesis-themelios/src/objective_bound.rs:81` |
| enum | `zetesis_themelios::objective_bound::ObjectiveBoundResource` | `crates/zetesis-themelios/src/objective_bound.rs:98` |
| struct | `zetesis_themelios::objective_bound::ObjectiveBoundStatistics` | `crates/zetesis-themelios/src/objective_bound.rs:126` |
| struct | `zetesis_themelios::objective_bound::ObjectivePlan` | `crates/zetesis-themelios/src/objective_bound.rs:204` |
| struct | `zetesis_themelios::objective_bound::ObjectivePlanLimits` | `crates/zetesis-themelios/src/objective_bound.rs:35` |
| struct | `zetesis_themelios::objective_bound::read_set::ObjectiveSource` | `crates/zetesis-themelios/src/objective_bound/read_set.rs:30` |
| struct | `zetesis_themelios::objective_bound::read_set::attempt::ObjectiveReadSetAttempt` | `crates/zetesis-themelios/src/objective_bound/read_set/attempt.rs:65` |
| struct | `zetesis_themelios::objective_bound::read_set::attempt::ObjectiveReadSetError` | `crates/zetesis-themelios/src/objective_bound/read_set/attempt.rs:122` |
| enum | `zetesis_themelios::objective_bound::read_set::attempt::ObjectiveReadSetErrorKind` | `crates/zetesis-themelios/src/objective_bound/read_set/attempt.rs:9` |
| struct | `zetesis_themelios::objective_bound::read_set::attempt::ObjectiveReadSetReceipt` | `crates/zetesis-themelios/src/objective_bound/read_set/attempt.rs:35` |
| struct | `zetesis_themelios::objective_bound::score::ObjectiveScore` | `crates/zetesis-themelios/src/objective_bound/score.rs:11` |
| struct | `zetesis_themelios::objective_bound::score::ObjectiveScoreError` | `crates/zetesis-themelios/src/objective_bound/score.rs:41` |
| enum | `zetesis_themelios::objective_bound::score::ObjectiveScoreErrorKind` | `crates/zetesis-themelios/src/objective_bound/score.rs:30` |
| module | `zetesis_themelios::observation` | `crates/zetesis-themelios/src/observation.rs:1` |
| struct | `zetesis_themelios::observation::AdmissionLimits` | `crates/zetesis-themelios/src/observation.rs:34` |
| struct | `zetesis_themelios::observation::ConstructionLimits` | `crates/zetesis-themelios/src/observation.rs:122` |
| struct | `zetesis_themelios::observation::Error` | `crates/zetesis-themelios/src/observation.rs:253` |
| enum | `zetesis_themelios::observation::ErrorKind` | `crates/zetesis-themelios/src/observation.rs:202` |
| struct | `zetesis_themelios::observation::Evaluation` | `crates/zetesis-themelios/src/observation.rs:654` |
| enum | `zetesis_themelios::observation::Feature` | `crates/zetesis-themelios/src/observation.rs:183` |
| struct | `zetesis_themelios::observation::Limits` | `crates/zetesis-themelios/src/observation.rs:71` |
| struct | `zetesis_themelios::observation::ObservationProgram` | `crates/zetesis-themelios/src/observation.rs:506` |
| struct | `zetesis_themelios::observation::Rendered` | `crates/zetesis-themelios/src/observation.rs:679` |
| enum | `zetesis_themelios::observation::Resource` | `crates/zetesis-themelios/src/observation.rs:148` |
| struct | `zetesis_themelios::observation::Statistics` | `crates/zetesis-themelios/src/observation.rs:232` |
| module | `zetesis_themelios::observation::json` | `crates/zetesis-themelios/src/observation/json.rs:1` |
| struct | `zetesis_themelios::observation::json::AtomTable` | `crates/zetesis-themelios/src/observation/json.rs:37` |
| struct | `zetesis_themelios::observation::json::Encoded` | `crates/zetesis-themelios/src/observation/json.rs:252` |
| struct | `zetesis_themelios::observation::json::Failure` | `crates/zetesis-themelios/src/observation/json.rs:279` |
| constant | `zetesis_themelios::observation::json::RECORD_SCHEMA_VERSION` | `crates/zetesis-themelios/src/observation/json.rs:26` |
| struct | `zetesis_themelios::observation::json::Statistics` | `crates/zetesis-themelios/src/observation/json.rs:242` |
| function | `zetesis_themelios::observation::prepare_selection` | `crates/zetesis-themelios/src/observation.rs:475` |
| module | `zetesis_themelios::observation::view` | `crates/zetesis-themelios/src/observation/view.rs:1` |
| struct | `zetesis_themelios::observation::view::ModelView` | `crates/zetesis-themelios/src/observation/view.rs:20` |
| enum | `zetesis_themelios::observation::view::ViewError` | `crates/zetesis-themelios/src/observation/view.rs:515` |
| struct | `zetesis_themelios::observation::view::ViewLimits` | `crates/zetesis-themelios/src/observation/view.rs:494` |
| struct | `zetesis_themelios::parsed_source::ParsedSource` | `crates/zetesis-themelios/src/parsed_source.rs:38` |
| struct | `zetesis_themelios::parsed_source::SourceFailure` | `crates/zetesis-themelios/src/parsed_source.rs:145` |
| enum | `zetesis_themelios::program_admission::CompilationFailure` | `crates/zetesis-themelios/src/program_admission.rs:50` |
| struct | `zetesis_themelios::program_admission::ProgramAdmissionFailure` | `crates/zetesis-themelios/src/program_admission.rs:127` |
| struct | `zetesis_themelios::program_admission::ProgramAdmissionOptions` | `crates/zetesis-themelios/src/program_admission.rs:21` |
| enum | `zetesis_themelios::program_admission::ProgramFailureKind` | `crates/zetesis-themelios/src/program_admission.rs:99` |
| enum | `zetesis_themelios::program_admission::ProgramOriginal` | `crates/zetesis-themelios/src/program_admission.rs:88` |
| struct | `zetesis_themelios::program_limits::Limit` | `crates/zetesis-themelios/src/program_limits.rs:41` |
| enum | `zetesis_themelios::program_limits::Resource` | `crates/zetesis-themelios/src/program_limits.rs:15` |
| struct | `zetesis_themelios::program_site::ProgramSite` | `crates/zetesis-themelios/src/program_site.rs:42` |
| struct | `zetesis_themelios::program_site::StatementId` | `crates/zetesis-themelios/src/program_site.rs:13` |
| enum | `zetesis_themelios::structural_value::BridgeError` | `crates/zetesis-themelios/src/structural_value.rs:167` |
| enum | `zetesis_themelios::structural_value::BridgeFailure` | `crates/zetesis-themelios/src/structural_value.rs:183` |
| module | `zetesis_themelios::symbols` | `crates/zetesis-themelios/src/symbols.rs:1` |
| function | `zetesis_themelios::symbols::atom_with` | `crates/zetesis-themelios/src/symbols.rs:70` |
| function | `zetesis_themelios::symbols::term_with` | `crates/zetesis-themelios/src/symbols.rs:35` |

#### `zetesis-theory-support`

Exit 0. `format_version` 57, `crate_version` 0.9.0, `includes_private` False, public items 15.

| Kind | Path | Span |
| --- | --- | --- |
| module | `zetesis_theory_support` | `crates/zetesis-theory-support/src/lib.rs:1` |
| module | `zetesis_theory_support::aggregate` | `crates/zetesis-theory-support/src/aggregate.rs:1` |
| constant | `zetesis_theory_support::aggregate::COMPARISONS` | `crates/zetesis-theory-support/src/aggregate.rs:24` |
| constant | `zetesis_theory_support::aggregate::FUNCTIONS` | `crates/zetesis-theory-support/src/aggregate.rs:15` |
| function | `zetesis_theory_support::aggregate::ferraris_prefix` | `crates/zetesis-theory-support/src/aggregate.rs:53` |
| function | `zetesis_theory_support::aggregate::ferraris_theory` | `crates/zetesis-theory-support/src/aggregate.rs:65` |
| function | `zetesis_theory_support::aggregate::group` | `crates/zetesis-theory-support/src/aggregate.rs:138` |
| function | `zetesis_theory_support::aggregate::observations` | `crates/zetesis-theory-support/src/aggregate.rs:173` |
| function | `zetesis_theory_support::aggregate::operation` | `crates/zetesis-theory-support/src/aggregate.rs:101` |
| function | `zetesis_theory_support::aggregate::theory` | `crates/zetesis-theory-support/src/aggregate.rs:41` |
| function | `zetesis_theory_support::aggregate::worlds` | `crates/zetesis-theory-support/src/aggregate.rs:157` |
| module | `zetesis_theory_support::theories` | `crates/zetesis-theory-support/src/theories.rs:1` |
| function | `zetesis_theory_support::theories::fact` | `crates/zetesis-theory-support/src/theories.rs:20` |
| function | `zetesis_theory_support::theories::interpretation` | `crates/zetesis-theory-support/src/theories.rs:29` |
| function | `zetesis_theory_support::theories::theory` | `crates/zetesis-theory-support/src/theories.rs:13` |

#### `zetesis-validation`

Exit 0. `format_version` 57, `crate_version` 0.9.0, `includes_private` False, public items 255.

| Kind | Path | Span |
| --- | --- | --- |
| module | `zetesis_validation` | `crates/zetesis-validation/src/lib.rs:1` |
| module | `zetesis_validation::answers` | `crates/zetesis-validation/src/answers.rs:1` |
| constant | `zetesis_validation::answers::CLINGO_DECIDED_EXITS` | `crates/zetesis-validation/src/answers.rs:240` |
| enum | `zetesis_validation::answers::Error` | `crates/zetesis-validation/src/answers.rs:130` |
| enum | `zetesis_validation::answers::Issue` | `crates/zetesis-validation/src/answers.rs:115` |
| struct | `zetesis_validation::answers::Limits` | `crates/zetesis-validation/src/answers.rs:63` |
| struct | `zetesis_validation::answers::ReportedAnswers` | `crates/zetesis-validation/src/answers.rs:24` |
| enum | `zetesis_validation::answers::Resource` | `crates/zetesis-validation/src/answers.rs:96` |
| function | `zetesis_validation::answers::clingo_json` | `crates/zetesis-validation/src/answers.rs:254` |
| module | `zetesis_validation::answers::native_json` | `crates/zetesis-validation/src/answers/native_json.rs:1` |
| struct | `zetesis_validation::answers::native_json::Limits` | `crates/zetesis-validation/src/answers/native_json.rs:29` |
| struct | `zetesis_validation::answers::native_json::ModelRecord` | `crates/zetesis-validation/src/answers/native_json.rs:54` |
| struct | `zetesis_validation::answers::native_json::NativeAnswers` | `crates/zetesis-validation/src/answers/native_json.rs:86` |
| function | `zetesis_validation::answers::native_json::parse` | `crates/zetesis-validation/src/answers/native_json.rs:224` |
| function | `zetesis_validation::answers::native_text` | `crates/zetesis-validation/src/answers.rs:270` |
| function | `zetesis_validation::answers::parse_costs` | `crates/zetesis-validation/src/answers.rs:301` |
| function | `zetesis_validation::answers::same_displays` | `crates/zetesis-validation/src/answers.rs:47` |
| function | `zetesis_validation::answers::split_display` | `crates/zetesis-validation/src/answers.rs:286` |
| module | `zetesis_validation::backend_check` | `crates/zetesis-validation/src/backend_check.rs:1` |
| enum | `zetesis_validation::backend_check::Error` | `crates/zetesis-validation/src/backend_check.rs:35` |
| struct | `zetesis_validation::backend_check::Request` | `crates/zetesis-validation/src/backend_check.rs:24` |
| struct | `zetesis_validation::backend_check::record::Attempt` | `crates/zetesis-validation/src/backend_check/record.rs:63` |
| struct | `zetesis_validation::backend_check::record::CaseResult` | `crates/zetesis-validation/src/backend_check/record.rs:123` |
| enum | `zetesis_validation::backend_check::record::Decision` | `crates/zetesis-validation/src/backend_check/record.rs:17` |
| struct | `zetesis_validation::backend_check::record::Family` | `crates/zetesis-validation/src/backend_check/record.rs:7` |
| struct | `zetesis_validation::backend_check::record::Report` | `crates/zetesis-validation/src/backend_check/record.rs:155` |
| function | `zetesis_validation::backend_check::run` | `crates/zetesis-validation/src/backend_check.rs:73` |
| function | `zetesis_validation::backend_check::run_with_cancellation` | `crates/zetesis-validation/src/backend_check.rs:86` |
| module | `zetesis_validation::corpus_comparison` | `crates/zetesis-validation/src/corpus_comparison.rs:1` |
| enum | `zetesis_validation::corpus_comparison::Error` | `crates/zetesis-validation/src/corpus_comparison.rs:40` |
| enum | `zetesis_validation::corpus_comparison::config::NativeInvocation` | `crates/zetesis-validation/src/corpus_comparison/config.rs:11` |
| struct | `zetesis_validation::corpus_comparison::config::Request` | `crates/zetesis-validation/src/corpus_comparison/config.rs:25` |
| enum | `zetesis_validation::corpus_comparison::decision::CaptureFailure` | `crates/zetesis-validation/src/corpus_comparison/decision.rs:15` |
| enum | `zetesis_validation::corpus_comparison::decision::Decision` | `crates/zetesis-validation/src/corpus_comparison/decision.rs:56` |
| enum | `zetesis_validation::corpus_comparison::decision::Producer` | `crates/zetesis-validation/src/corpus_comparison/decision.rs:6` |
| struct | `zetesis_validation::corpus_comparison::record::CaseResult` | `crates/zetesis-validation/src/corpus_comparison/record.rs:18` |
| enum | `zetesis_validation::corpus_comparison::record::PhysicalStatus` | `crates/zetesis-validation/src/corpus_comparison/record.rs:140` |
| struct | `zetesis_validation::corpus_comparison::record::Report` | `crates/zetesis-validation/src/corpus_comparison/record.rs:153` |
| function | `zetesis_validation::corpus_comparison::run` | `crates/zetesis-validation/src/corpus_comparison.rs:70` |
| function | `zetesis_validation::corpus_comparison::run_with_cancellation` | `crates/zetesis-validation/src/corpus_comparison.rs:112` |
| function | `zetesis_validation::corpus_comparison::run_with_invocation` | `crates/zetesis-validation/src/corpus_comparison.rs:86` |
| module | `zetesis_validation::curated` | `crates/zetesis-validation/src/curated.rs:1` |
| enum | `zetesis_validation::curated::Error` | `crates/zetesis-validation/src/curated.rs:83` |
| struct | `zetesis_validation::curated::Limits` | `crates/zetesis-validation/src/curated.rs:32` |
| constant | `zetesis_validation::curated::MANIFEST_SHA256` | `crates/zetesis-validation/src/curated.rs:19` |
| enum | `zetesis_validation::curated::Resource` | `crates/zetesis-validation/src/curated.rs:64` |
| constant | `zetesis_validation::curated::UPSTREAM_REVISION` | `crates/zetesis-validation/src/curated.rs:22` |
| struct | `zetesis_validation::curated::document::Case` | `crates/zetesis-validation/src/curated/document.rs:85` |
| struct | `zetesis_validation::curated::document::Contract` | `crates/zetesis-validation/src/curated/document.rs:206` |
| struct | `zetesis_validation::curated::document::Corpus` | `crates/zetesis-validation/src/curated/document.rs:62` |
| struct | `zetesis_validation::curated::document::Origin` | `crates/zetesis-validation/src/curated/document.rs:132` |
| struct | `zetesis_validation::curated::document::Provenance` | `crates/zetesis-validation/src/curated/document.rs:159` |
| function | `zetesis_validation::curated::open` | `crates/zetesis-validation/src/curated.rs:211` |
| module | `zetesis_validation::examples` | `crates/zetesis-validation/src/examples.rs:1` |
| enum | `zetesis_validation::examples::Error` | `crates/zetesis-validation/src/examples.rs:82` |
| struct | `zetesis_validation::examples::Limits` | `crates/zetesis-validation/src/examples.rs:36` |
| constant | `zetesis_validation::examples::MANIFEST_SHA256` | `crates/zetesis-validation/src/examples.rs:22` |
| enum | `zetesis_validation::examples::Resource` | `crates/zetesis-validation/src/examples.rs:65` |
| constant | `zetesis_validation::examples::UPSTREAM_REVISION` | `crates/zetesis-validation/src/examples.rs:25` |
| struct | `zetesis_validation::examples::contract::Contract` | `crates/zetesis-validation/src/examples/contract.rs:34` |
| enum | `zetesis_validation::examples::contract::ContractMismatch` | `crates/zetesis-validation/src/examples/contract.rs:182` |
| enum | `zetesis_validation::examples::contract::Family` | `crates/zetesis-validation/src/examples/contract.rs:22` |
| enum | `zetesis_validation::examples::contract::Satisfiability` | `crates/zetesis-validation/src/examples/contract.rs:12` |
| struct | `zetesis_validation::examples::document::Annotation` | `crates/zetesis-validation/src/examples/document.rs:17` |
| struct | `zetesis_validation::examples::document::Case` | `crates/zetesis-validation/src/examples/document.rs:190` |
| struct | `zetesis_validation::examples::document::Corpus` | `crates/zetesis-validation/src/examples/document.rs:262` |
| struct | `zetesis_validation::examples::document::Edit` | `crates/zetesis-validation/src/examples/document.rs:79` |
| struct | `zetesis_validation::examples::document::Include` | `crates/zetesis-validation/src/examples/document.rs:49` |
| struct | `zetesis_validation::examples::document::ReferenceToolchain` | `crates/zetesis-validation/src/examples/document.rs:234` |
| struct | `zetesis_validation::examples::document::Source` | `crates/zetesis-validation/src/examples/document.rs:137` |
| function | `zetesis_validation::examples::load` | `crates/zetesis-validation/src/examples.rs:203` |
| function | `zetesis_validation::examples::originals::derive_source` | `crates/zetesis-validation/src/examples/originals.rs:98` |
| function | `zetesis_validation::examples::originals::verify_originals` | `crates/zetesis-validation/src/examples/originals.rs:23` |
| module | `zetesis_validation::performance` | `crates/zetesis-validation/src/performance.rs:1` |
| enum | `zetesis_validation::performance::Error` | `crates/zetesis-validation/src/performance.rs:49` |
| struct | `zetesis_validation::performance::Report` | `crates/zetesis-validation/src/performance.rs:83` |
| module | `zetesis_validation::performance::bundles` | `crates/zetesis-validation/src/performance/bundles.rs:1` |
| function | `zetesis_validation::performance::bundles::load` | `crates/zetesis-validation/src/performance/bundles.rs:64` |
| module | `zetesis_validation::performance::command` | `crates/zetesis-validation/src/performance/command.rs:1` |
| function | `zetesis_validation::performance::command::run` | `crates/zetesis-validation/src/performance/command.rs:22` |
| function | `zetesis_validation::performance::command::run_with_cancellation` | `crates/zetesis-validation/src/performance/command.rs:40` |
| enum | `zetesis_validation::performance::config::Case` | `crates/zetesis-validation/src/performance/config.rs:11` |
| struct | `zetesis_validation::performance::config::Limits` | `crates/zetesis-validation/src/performance/config.rs:359` |
| enum | `zetesis_validation::performance::config::Phase` | `crates/zetesis-validation/src/performance/config.rs:93` |
| enum | `zetesis_validation::performance::config::Producer` | `crates/zetesis-validation/src/performance/config.rs:121` |
| struct | `zetesis_validation::performance::config::Request` | `crates/zetesis-validation/src/performance/config.rs:402` |
| struct | `zetesis_validation::performance::config::Schedule` | `crates/zetesis-validation/src/performance/config.rs:141` |
| struct | `zetesis_validation::performance::config::Slot` | `crates/zetesis-validation/src/performance/config.rs:129` |
| enum | `zetesis_validation::performance::config::Suite` | `crates/zetesis-validation/src/performance/config.rs:66` |
| module | `zetesis_validation::performance::corpus` | `crates/zetesis-validation/src/performance/corpus.rs:1` |
| function | `zetesis_validation::performance::corpus::workloads` | `crates/zetesis-validation/src/performance/corpus.rs:36` |
| module | `zetesis_validation::performance::families` | `crates/zetesis-validation/src/performance/families.rs:1` |
| enum | `zetesis_validation::performance::families::Error` | `crates/zetesis-validation/src/performance/families.rs:68` |
| enum | `zetesis_validation::performance::families::Family` | `crates/zetesis-validation/src/performance/families.rs:22` |
| module | `zetesis_validation::performance::matrix` | `crates/zetesis-validation/src/performance/matrix.rs:1` |
| struct | `zetesis_validation::performance::matrix::Report` | `crates/zetesis-validation/src/performance/matrix.rs:77` |
| struct | `zetesis_validation::performance::matrix::config::Plan` | `crates/zetesis-validation/src/performance/matrix/config.rs:93` |
| enum | `zetesis_validation::performance::matrix::config::Producer` | `crates/zetesis-validation/src/performance/matrix/config.rs:314` |
| enum | `zetesis_validation::performance::matrix::config::RecordedPolicy` | `crates/zetesis-validation/src/performance/matrix/config.rs:48` |
| struct | `zetesis_validation::performance::matrix::config::Reference` | `crates/zetesis-validation/src/performance/matrix/config.rs:83` |
| enum | `zetesis_validation::performance::matrix::config::ReferencePolicy` | `crates/zetesis-validation/src/performance/matrix/config.rs:37` |
| struct | `zetesis_validation::performance::matrix::config::Request` | `crates/zetesis-validation/src/performance/matrix/config.rs:356` |
| struct | `zetesis_validation::performance::matrix::config::Slot` | `crates/zetesis-validation/src/performance/matrix/config.rs:333` |
| enum | `zetesis_validation::performance::matrix::config::Suite` | `crates/zetesis-validation/src/performance/matrix/config.rs:13` |
| struct | `zetesis_validation::performance::matrix::config::Tool` | `crates/zetesis-validation/src/performance/matrix/config.rs:347` |
| enum | `zetesis_validation::performance::matrix::evidence::ArtifactOutcome` | `crates/zetesis-validation/src/performance/matrix/evidence.rs:55` |
| enum | `zetesis_validation::performance::matrix::evidence::ProfileEvidence` | `crates/zetesis-validation/src/performance/matrix/evidence.rs:79` |
| struct | `zetesis_validation::performance::matrix::evidence::ResidualEvidence` | `crates/zetesis-validation/src/performance/matrix/evidence.rs:19` |
| struct | `zetesis_validation::performance::matrix::evidence::ResidualEvidenceMember` | `crates/zetesis-validation/src/performance/matrix/evidence.rs:43` |
| struct | `zetesis_validation::performance::matrix::handovers::ResidualHandoverAttempt` | `crates/zetesis-validation/src/performance/matrix/handovers.rs:34` |
| struct | `zetesis_validation::performance::matrix::handovers::ResidualHandoverByReason` | `crates/zetesis-validation/src/performance/matrix/handovers.rs:62` |
| struct | `zetesis_validation::performance::matrix::handovers::ResidualHandoverStatistics` | `crates/zetesis-validation/src/performance/matrix/handovers.rs:9` |
| struct | `zetesis_validation::performance::matrix::handovers::ResidualReasonSearch` | `crates/zetesis-validation/src/performance/matrix/handovers.rs:73` |
| struct | `zetesis_validation::performance::matrix::handovers::ResidualSearchStatistics` | `crates/zetesis-validation/src/performance/matrix/handovers.rs:97` |
| enum | `zetesis_validation::performance::matrix::invocation::NativeInvocation` | `crates/zetesis-validation/src/performance/matrix/invocation.rs:8` |
| enum | `zetesis_validation::performance::matrix::record::Decision` | `crates/zetesis-validation/src/performance/matrix/record.rs:13` |
| enum | `zetesis_validation::performance::matrix::record::DeviceWork` | `crates/zetesis-validation/src/performance/matrix/record.rs:117` |
| struct | `zetesis_validation::performance::matrix::record::Execution` | `crates/zetesis-validation/src/performance/matrix/record.rs:183` |
| struct | `zetesis_validation::performance::matrix::record::FormulaResidualStatistics` | `crates/zetesis-validation/src/performance/matrix/record.rs:106` |
| struct | `zetesis_validation::performance::matrix::record::HybridStatistics` | `crates/zetesis-validation/src/performance/matrix/record.rs:281` |
| struct | `zetesis_validation::performance::matrix::record::Observation` | `crates/zetesis-validation/src/performance/matrix/record.rs:195` |
| enum | `zetesis_validation::performance::matrix::record::Procedure` | `crates/zetesis-validation/src/performance/matrix/record.rs:88` |
| struct | `zetesis_validation::performance::matrix::record::RegionChecks` | `crates/zetesis-validation/src/performance/matrix/record.rs:303` |
| struct | `zetesis_validation::performance::matrix::record::RootImageStatistics` | `crates/zetesis-validation/src/performance/matrix/record.rs:223` |
| struct | `zetesis_validation::performance::matrix::record::Sample` | `crates/zetesis-validation/src/performance/matrix/record.rs:345` |
| struct | `zetesis_validation::performance::matrix::record::SourceEvaluationStatistics` | `crates/zetesis-validation/src/performance/matrix/record.rs:249` |
| struct | `zetesis_validation::performance::matrix::record::TerminalStatistics` | `crates/zetesis-validation/src/performance/matrix/record.rs:258` |
| enum | `zetesis_validation::performance::matrix::residual_samples::ResidualQuantiles` | `crates/zetesis-validation/src/performance/matrix/residual_samples.rs:7` |
| struct | `zetesis_validation::performance::matrix::residual_samples::ResidualRunSamples` | `crates/zetesis-validation/src/performance/matrix/residual_samples.rs:95` |
| struct | `zetesis_validation::performance::matrix::residual_samples::ResidualSampleGroup` | `crates/zetesis-validation/src/performance/matrix/residual_samples.rs:57` |
| struct | `zetesis_validation::performance::matrix::residual_samples::ResidualSampleGroups` | `crates/zetesis-validation/src/performance/matrix/residual_samples.rs:82` |
| struct | `zetesis_validation::performance::matrix::residual_samples::ResidualSampleMetric` | `crates/zetesis-validation/src/performance/matrix/residual_samples.rs:30` |
| struct | `zetesis_validation::performance::matrix::residual_samples::ResidualSamplePopulation` | `crates/zetesis-validation/src/performance/matrix/residual_samples.rs:18` |
| function | `zetesis_validation::performance::matrix::run` | `crates/zetesis-validation/src/performance/matrix.rs:271` |
| function | `zetesis_validation::performance::matrix::run_with_cancellation` | `crates/zetesis-validation/src/performance/matrix.rs:327` |
| function | `zetesis_validation::performance::matrix::run_with_invocation` | `crates/zetesis-validation/src/performance/matrix.rs:306` |
| function | `zetesis_validation::performance::matrix::run_workloads` | `crates/zetesis-validation/src/performance/matrix.rs:291` |
| function | `zetesis_validation::performance::matrix::run_workloads_with_cancellation` | `crates/zetesis-validation/src/performance/matrix.rs:356` |
| function | `zetesis_validation::performance::matrix::run_workloads_with_invocation` | `crates/zetesis-validation/src/performance/matrix.rs:339` |
| struct | `zetesis_validation::performance::matrix::summary::CellSummary` | `crates/zetesis-validation/src/performance/matrix/summary.rs:33` |
| struct | `zetesis_validation::performance::matrix::summary::DecisionCount` | `crates/zetesis-validation/src/performance/matrix/summary.rs:11` |
| enum | `zetesis_validation::performance::matrix::summary::Qualification` | `crates/zetesis-validation/src/performance/matrix/summary.rs:21` |
| struct | `zetesis_validation::performance::matrix::summary::Summary` | `crates/zetesis-validation/src/performance/matrix/summary.rs:55` |
| struct | `zetesis_validation::performance::matrix::workload::ConstantAmendment` | `crates/zetesis-validation/src/performance/matrix/workload.rs:25` |
| struct | `zetesis_validation::performance::matrix::workload::Workload` | `crates/zetesis-validation/src/performance/matrix/workload.rs:75` |
| struct | `zetesis_validation::performance::matrix::workload::WorkloadLimits` | `crates/zetesis-validation/src/performance/matrix/workload.rs:43` |
| struct | `zetesis_validation::performance::matrix::workload::authored::AuthoredProgram` | `crates/zetesis-validation/src/performance/matrix/workload/authored.rs:20` |
| struct | `zetesis_validation::performance::matrix::workload::bundle::BundleFile` | `crates/zetesis-validation/src/performance/matrix/workload/bundle.rs:17` |
| struct | `zetesis_validation::performance::matrix::workload::bundle::BundleInclude` | `crates/zetesis-validation/src/performance/matrix/workload/bundle.rs:29` |
| struct | `zetesis_validation::performance::matrix::workload::bundle::BundleProgram` | `crates/zetesis-validation/src/performance/matrix/workload/bundle.rs:38` |
| struct | `zetesis_validation::performance::record::Capture` | `crates/zetesis-validation/src/performance/record.rs:50` |
| enum | `zetesis_validation::performance::record::Decision` | `crates/zetesis-validation/src/performance/record.rs:34` |
| enum | `zetesis_validation::performance::record::Fault` | `crates/zetesis-validation/src/performance/record.rs:11` |
| struct | `zetesis_validation::performance::record::Sample` | `crates/zetesis-validation/src/performance/record.rs:149` |
| function | `zetesis_validation::performance::run` | `crates/zetesis-validation/src/performance.rs:229` |
| function | `zetesis_validation::performance::run_with_runner` | `crates/zetesis-validation/src/performance.rs:242` |
| module | `zetesis_validation::performance::scalability` | `crates/zetesis-validation/src/performance/scalability.rs:1` |
| constant | `zetesis_validation::performance::scalability::CAPTURE_BYTES` | `crates/zetesis-validation/src/performance/scalability.rs:29` |
| constant | `zetesis_validation::performance::scalability::MANIFEST_SHA256` | `crates/zetesis-validation/src/performance/scalability.rs:64` |
| constant | `zetesis_validation::performance::scalability::NATIVE_ATOMS` | `crates/zetesis-validation/src/performance/scalability.rs:32` |
| constant | `zetesis_validation::performance::scalability::NATIVE_VALUE_NODES` | `crates/zetesis-validation/src/performance/scalability.rs:35` |
| function | `zetesis_validation::performance::scalability::defaults` | `crates/zetesis-validation/src/performance/scalability.rs:147` |
| function | `zetesis_validation::performance::scalability::einstein` | `crates/zetesis-validation/src/performance/scalability.rs:188` |
| function | `zetesis_validation::performance::scalability::limits` | `crates/zetesis-validation/src/performance/scalability.rs:42` |
| function | `zetesis_validation::performance::scalability::native_answers` | `crates/zetesis-validation/src/performance/scalability.rs:56` |
| function | `zetesis_validation::performance::scalability::profiles` | `crates/zetesis-validation/src/performance/scalability.rs:260` |
| function | `zetesis_validation::performance::scalability::run_with_cancellation` | `crates/zetesis-validation/src/performance/scalability.rs:288` |
| function | `zetesis_validation::performance::scalability::sudoku` | `crates/zetesis-validation/src/performance/scalability.rs:160` |
| function | `zetesis_validation::performance::scalability::workloads` | `crates/zetesis-validation/src/performance/scalability.rs:222` |
| module | `zetesis_validation::performance::series` | `crates/zetesis-validation/src/performance/series.rs:1` |
| constant | `zetesis_validation::performance::series::CAPTURE_BYTES` | `crates/zetesis-validation/src/performance/series.rs:33` |
| constant | `zetesis_validation::performance::series::CELLS` | `crates/zetesis-validation/src/performance/series.rs:30` |
| constant | `zetesis_validation::performance::series::CORPUS_CASES` | `crates/zetesis-validation/src/performance/series.rs:66` |
| function | `zetesis_validation::performance::series::limits` | `crates/zetesis-validation/src/performance/series.rs:78` |
| function | `zetesis_validation::performance::series::native_answers` | `crates/zetesis-validation/src/performance/series.rs:87` |
| enum | `zetesis_validation::performance::series::read::ReadError` | `crates/zetesis-validation/src/performance/series/read.rs:21` |
| struct | `zetesis_validation::performance::series::read::ReportSource` | `crates/zetesis-validation/src/performance/series/read.rs:12` |
| function | `zetesis_validation::performance::series::read::read_compare` | `crates/zetesis-validation/src/performance/series/read.rs:69` |
| struct | `zetesis_validation::performance::series::view::Breakdown` | `crates/zetesis-validation/src/performance/series/view.rs:138` |
| struct | `zetesis_validation::performance::series::view::Cell` | `crates/zetesis-validation/src/performance/series/view.rs:282` |
| struct | `zetesis_validation::performance::series::view::Comparison` | `crates/zetesis-validation/src/performance/series/view.rs:331` |
| struct | `zetesis_validation::performance::series::view::Labelled` | `crates/zetesis-validation/src/performance/series/view.rs:29` |
| enum | `zetesis_validation::performance::series::view::Native` | `crates/zetesis-validation/src/performance/series/view.rs:169` |
| struct | `zetesis_validation::performance::series::view::Passed` | `crates/zetesis-validation/src/performance/series/view.rs:183` |
| struct | `zetesis_validation::performance::series::view::PhaseTiming` | `crates/zetesis-validation/src/performance/series/view.rs:266` |
| struct | `zetesis_validation::performance::series::view::ProfileRow` | `crates/zetesis-validation/src/performance/series/view.rs:273` |
| struct | `zetesis_validation::performance::series::view::Provenance` | `crates/zetesis-validation/src/performance/series/view.rs:306` |
| struct | `zetesis_validation::performance::series::view::Reference` | `crates/zetesis-validation/src/performance/series/view.rs:117` |
| struct | `zetesis_validation::performance::series::view::Scoreboard` | `crates/zetesis-validation/src/performance/series/view.rs:220` |
| struct | `zetesis_validation::performance::series::view::Timing` | `crates/zetesis-validation/src/performance/series/view.rs:103` |
| struct | `zetesis_validation::performance::series::view::Verdict` | `crates/zetesis-validation/src/performance/series/view.rs:238` |
| enum | `zetesis_validation::performance::series::view::ViewError` | `crates/zetesis-validation/src/performance/series/view.rs:38` |
| function | `zetesis_validation::performance::series::view::compare` | `crates/zetesis-validation/src/performance/series/view.rs:365` |
| function | `zetesis_validation::performance::series::workloads` | `crates/zetesis-validation/src/performance/series.rs:96` |
| struct | `zetesis_validation::performance::summary::Distribution` | `crates/zetesis-validation/src/performance/summary.rs:18` |
| struct | `zetesis_validation::performance::summary::Quartile` | `crates/zetesis-validation/src/performance/summary.rs:9` |
| struct | `zetesis_validation::performance::summary::Summary` | `crates/zetesis-validation/src/performance/summary.rs:35` |
| struct | `zetesis_validation::performance::timing::Diagnostics` | `crates/zetesis-validation/src/performance/timing.rs:16` |
| struct | `zetesis_validation::performance::timing::Measurement` | `crates/zetesis-validation/src/performance/timing.rs:8` |
| module | `zetesis_validation::process` | `crates/zetesis-validation/src/process.rs:1` |
| struct | `zetesis_validation::process::Capture` | `crates/zetesis-validation/src/process.rs:206` |
| struct | `zetesis_validation::process::Cleanup` | `crates/zetesis-validation/src/process.rs:346` |
| struct | `zetesis_validation::process::Exit` | `crates/zetesis-validation/src/process.rs:89` |
| struct | `zetesis_validation::process::Failure` | `crates/zetesis-validation/src/process.rs:134` |
| struct | `zetesis_validation::process::Invocation` | `crates/zetesis-validation/src/process.rs:40` |
| struct | `zetesis_validation::process::Limits` | `crates/zetesis-validation/src/process.rs:51` |
| enum | `zetesis_validation::process::Operation` | `crates/zetesis-validation/src/process.rs:115` |
| struct | `zetesis_validation::process::Outcome` | `crates/zetesis-validation/src/process.rs:276` |
| struct | `zetesis_validation::process::PendingChild` | `crates/zetesis-validation/src/process.rs:305` |
| enum | `zetesis_validation::process::StartError` | `crates/zetesis-validation/src/process.rs:169` |
| enum | `zetesis_validation::process::Stop` | `crates/zetesis-validation/src/process.rs:73` |
| function | `zetesis_validation::process::executable::is_executable_file` | `crates/zetesis-validation/src/process/executable.rs:62` |
| function | `zetesis_validation::process::executable::resolve_executable` | `crates/zetesis-validation/src/process/executable.rs:27` |
| module | `zetesis_validation::process::interrupts` | `crates/zetesis-validation/src/process/interrupts.rs:1` |
| struct | `zetesis_validation::process::interrupts::Interrupts` | `crates/zetesis-validation/src/process/interrupts.rs:17` |
| function | `zetesis_validation::process::invoke` | `crates/zetesis-validation/src/process.rs:364` |
| function | `zetesis_validation::process::invoke_supervised` | `crates/zetesis-validation/src/process.rs:400` |
| function | `zetesis_validation::process::invoke_with_cancellation` | `crates/zetesis-validation/src/process.rs:378` |
| module | `zetesis_validation::process::memory` | `crates/zetesis-validation/src/process/memory.rs:1` |
| enum | `zetesis_validation::process::memory::Error` | `crates/zetesis-validation/src/process/memory.rs:136` |
| constant | `zetesis_validation::process::memory::HELPER_COMMAND` | `crates/zetesis-validation/src/process/memory.rs:20` |
| struct | `zetesis_validation::process::memory::Measurement` | `crates/zetesis-validation/src/process/memory.rs:97` |
| enum | `zetesis_validation::process::memory::Unit` | `crates/zetesis-validation/src/process/memory.rs:69` |
| function | `zetesis_validation::process::memory::measure` | `crates/zetesis-validation/src/process/memory.rs:183` |
| enum | `zetesis_validation::process::memory::record::RecordError` | `crates/zetesis-validation/src/process/memory/record.rs:11` |
| function | `zetesis_validation::process::memory::record::measure_to_file` | `crates/zetesis-validation/src/process/memory/record.rs:47` |
| function | `zetesis_validation::process::memory::run_helper` | `crates/zetesis-validation/src/process/memory.rs:30` |
| module | `zetesis_validation::residual_evidence` | `crates/zetesis-validation/src/residual_evidence.rs:1` |
| constant | `zetesis_validation::residual_evidence::ARTIFACT_NAME` | `crates/zetesis-validation/src/residual_evidence.rs:22` |
| struct | `zetesis_validation::residual_evidence::Artifact` | `crates/zetesis-validation/src/residual_evidence.rs:116` |
| constant | `zetesis_validation::residual_evidence::REQUEST_NAME` | `crates/zetesis-validation/src/residual_evidence.rs:20` |
| struct | `zetesis_validation::residual_evidence::Request` | `crates/zetesis-validation/src/residual_evidence.rs:32` |
| struct | `zetesis_validation::residual_evidence::pool::Pool` | `crates/zetesis-validation/src/residual_evidence/pool.rs:98` |
| struct | `zetesis_validation::residual_evidence::pool::PooledSamples` | `crates/zetesis-validation/src/residual_evidence/pool.rs:122` |
| function | `zetesis_validation::residual_evidence::read` | `crates/zetesis-validation/src/residual_evidence.rs:143` |
| module | `zetesis_validation::selected` | `crates/zetesis-validation/src/selected.rs:1` |
| constant | `zetesis_validation::selected::CASE_COUNT` | `crates/zetesis-validation/src/selected.rs:33` |
| enum | `zetesis_validation::selected::CampaignFault` | `crates/zetesis-validation/src/selected.rs:38` |
| enum | `zetesis_validation::selected::ConflictCore` | `crates/zetesis-validation/src/selected.rs:204` |
| enum | `zetesis_validation::selected::Error` | `crates/zetesis-validation/src/selected.rs:316` |
| enum | `zetesis_validation::selected::FormulaJoins` | `crates/zetesis-validation/src/selected.rs:239` |
| enum | `zetesis_validation::selected::Grounder` | `crates/zetesis-validation/src/selected.rs:76` |
| struct | `zetesis_validation::selected::Limits` | `crates/zetesis-validation/src/selected.rs:258` |
| struct | `zetesis_validation::selected::NativeExecution` | `crates/zetesis-validation/src/selected.rs:102` |
| enum | `zetesis_validation::selected::Oracle` | `crates/zetesis-validation/src/selected.rs:55` |
| struct | `zetesis_validation::selected::Report` | `crates/zetesis-validation/src/selected.rs:385` |
| struct | `zetesis_validation::selected::Request` | `crates/zetesis-validation/src/selected.rs:299` |
| struct | `zetesis_validation::selected::identity::Change` | `crates/zetesis-validation/src/selected/identity.rs:61` |
| struct | `zetesis_validation::selected::identity::FileSeal` | `crates/zetesis-validation/src/selected/identity.rs:16` |
| function | `zetesis_validation::selected::run` | `crates/zetesis-validation/src/selected.rs:488` |
| struct | `zetesis_validation::selected::run::CaseResult` | `crates/zetesis-validation/src/selected/run.rs:174` |
| enum | `zetesis_validation::selected::run::Decision` | `crates/zetesis-validation/src/selected/run.rs:18` |
| struct | `zetesis_validation::selected::run::InvocationFailure` | `crates/zetesis-validation/src/selected/run.rs:57` |
| enum | `zetesis_validation::selected::run::InvocationFault` | `crates/zetesis-validation/src/selected/run.rs:40` |
| struct | `zetesis_validation::selected::run::InvocationRecord` | `crates/zetesis-validation/src/selected/run.rs:95` |

#### `zetesis-wgpu`

Exit 0. `format_version` 57, `crate_version` 0.9.0, `includes_private` False, public items 59.

| Kind | Path | Span |
| --- | --- | --- |
| module | `zetesis_wgpu` | `crates/zetesis-wgpu/src/lib.rs:1` |
| struct | `zetesis_wgpu::GpuError` | `crates/zetesis-wgpu/src/lib.rs:120` |
| enum | `zetesis_wgpu::GpuErrorKind` | `crates/zetesis-wgpu/src/lib.rs:92` |
| struct | `zetesis_wgpu::GpuOptions` | `crates/zetesis-wgpu/src/lib.rs:78` |
| enum | `zetesis_wgpu::adapter::AdapterBackend` | `crates/zetesis-wgpu/src/adapter.rs:7` |
| enum | `zetesis_wgpu::adapter::AdapterCategory` | `crates/zetesis-wgpu/src/adapter.rs:43` |
| struct | `zetesis_wgpu::adapter::AdapterMetadata` | `crates/zetesis-wgpu/src/adapter.rs:82` |
| struct | `zetesis_wgpu::aggregate::AggregateGpuActivity` | `crates/zetesis-wgpu/src/aggregate/mod.rs:207` |
| struct | `zetesis_wgpu::aggregate::AggregateGpuBatchStats` | `crates/zetesis-wgpu/src/aggregate/mod.rs:227` |
| enum | `zetesis_wgpu::aggregate::AggregateGpuCapability` | `crates/zetesis-wgpu/src/aggregate/mod.rs:22` |
| enum | `zetesis_wgpu::aggregate::AggregateGpuError` | `crates/zetesis-wgpu/src/aggregate/mod.rs:57` |
| struct | `zetesis_wgpu::aggregate::AggregateGpuEvaluation` | `crates/zetesis-wgpu/src/aggregate/mod.rs:163` |
| struct | `zetesis_wgpu::aggregate::AggregateGpuLimits` | `crates/zetesis-wgpu/src/aggregate/mod.rs:119` |
| struct | `zetesis_wgpu::aggregate::AggregateGpuPlanLimits` | `crates/zetesis-wgpu/src/aggregate/mod.rs:95` |
| struct | `zetesis_wgpu::aggregate::AggregateGpuReduction` | `crates/zetesis-wgpu/src/aggregate/mod.rs:182` |
| enum | `zetesis_wgpu::aggregate::AggregateGpuValue` | `crates/zetesis-wgpu/src/aggregate/mod.rs:152` |
| struct | `zetesis_wgpu::aggregate::device::GpuAggregateOracle` | `crates/zetesis-wgpu/src/aggregate/device.rs:22` |
| struct | `zetesis_wgpu::aggregate::preparation::AggregateGpuPlan` | `crates/zetesis-wgpu/src/aggregate/preparation.rs:20` |
| struct | `zetesis_wgpu::checked_batch::CheckedBatch` | `crates/zetesis-wgpu/src/checked_batch.rs:15` |
| struct | `zetesis_wgpu::checked_slate::CheckedSlate` | `crates/zetesis-wgpu/src/checked_slate.rs:23` |
| struct | `zetesis_wgpu::context::GpuContext` | `crates/zetesis-wgpu/src/context.rs:33` |
| enum | `zetesis_wgpu::device_source::GpuDeviceSource` | `crates/zetesis-wgpu/src/device_source.rs:25` |
| struct | `zetesis_wgpu::discovery::GpuDiscovery` | `crates/zetesis-wgpu/src/discovery.rs:51` |
| struct | `zetesis_wgpu::formula::FormulaBatchStats` | `crates/zetesis-wgpu/src/formula/mod.rs:152` |
| struct | `zetesis_wgpu::formula::FormulaCheck` | `crates/zetesis-wgpu/src/formula/mod.rs:127` |
| struct | `zetesis_wgpu::formula::FormulaLimits` | `crates/zetesis-wgpu/src/formula/mod.rs:19` |
| struct | `zetesis_wgpu::formula::FormulaStatistics` | `crates/zetesis-wgpu/src/formula/mod.rs:118` |
| enum | `zetesis_wgpu::formula::FormulaVerdict` | `crates/zetesis-wgpu/src/formula/mod.rs:107` |
| enum | `zetesis_wgpu::formula::ResidualReason` | `crates/zetesis-wgpu/src/formula/mod.rs:95` |
| struct | `zetesis_wgpu::formula::device::GpuFormulaOracle` | `crates/zetesis-wgpu/src/formula/device.rs:26` |
| struct | `zetesis_wgpu::formula::device::PreparedFormulaSubmission` | `crates/zetesis-wgpu/src/formula/device.rs:915` |
| enum | `zetesis_wgpu::formula::node_kernel::BinaryNodeKernel` | `crates/zetesis-wgpu/src/formula/node_kernel.rs:17` |
| struct | `zetesis_wgpu::formula::profile::GpuFormulaProfile` | `crates/zetesis-wgpu/src/formula/profile.rs:32` |
| struct | `zetesis_wgpu::kernel::GpuKernelOptions` | `crates/zetesis-wgpu/src/kernel.rs:213` |
| enum | `zetesis_wgpu::kernel::GpuPropagation` | `crates/zetesis-wgpu/src/kernel.rs:192` |
| enum | `zetesis_wgpu::kernel::GpuWorkgroupSize` | `crates/zetesis-wgpu/src/kernel.rs:20` |
| enum | `zetesis_wgpu::kernel::GpuWorkgroupSizing` | `crates/zetesis-wgpu/src/kernel.rs:59` |
| struct | `zetesis_wgpu::relation::RelationGpuActivity` | `crates/zetesis-wgpu/src/relation/mod.rs:68` |
| enum | `zetesis_wgpu::relation::RelationGpuError` | `crates/zetesis-wgpu/src/relation/mod.rs:184` |
| struct | `zetesis_wgpu::relation::RelationGpuLimits` | `crates/zetesis-wgpu/src/relation/mod.rs:33` |
| struct | `zetesis_wgpu::relation::RelationGpuMasks` | `crates/zetesis-wgpu/src/relation/mod.rs:112` |
| struct | `zetesis_wgpu::relation::RelationGpuStats` | `crates/zetesis-wgpu/src/relation/mod.rs:89` |
| struct | `zetesis_wgpu::relation::device::GpuRelationExecutor` | `crates/zetesis-wgpu/src/relation/device.rs:16` |
| struct | `zetesis_wgpu::relation::device::PreparedGpuRelation` | `crates/zetesis-wgpu/src/relation/device.rs:141` |
| struct | `zetesis_wgpu::selection::GpuInfo` | `crates/zetesis-wgpu/src/selection.rs:70` |
| struct | `zetesis_wgpu::selection::GpuSelection` | `crates/zetesis-wgpu/src/selection.rs:22` |
| function | `zetesis_wgpu::selection::compiled_apis` | `crates/zetesis-wgpu/src/selection.rs:236` |
| function | `zetesis_wgpu::selection::discover_adapters` | `crates/zetesis-wgpu/src/selection.rs:254` |
| struct | `zetesis_wgpu::tight::TightGpuActivity` | `crates/zetesis-wgpu/src/tight/mod.rs:292` |
| struct | `zetesis_wgpu::tight::TightGpuBatchStats` | `crates/zetesis-wgpu/src/tight/mod.rs:157` |
| struct | `zetesis_wgpu::tight::TightGpuCheck` | `crates/zetesis-wgpu/src/tight/mod.rs:114` |
| enum | `zetesis_wgpu::tight::TightGpuError` | `crates/zetesis-wgpu/src/tight/mod.rs:312` |
| struct | `zetesis_wgpu::tight::TightGpuLimits` | `crates/zetesis-wgpu/src/tight/mod.rs:38` |
| struct | `zetesis_wgpu::tight::TightGpuRoutes` | `crates/zetesis-wgpu/src/tight/mod.rs:217` |
| enum | `zetesis_wgpu::tight::TightGpuUpdateUnavailable` | `crates/zetesis-wgpu/src/tight/mod.rs:256` |
| enum | `zetesis_wgpu::tight::TightGpuUpdates` | `crates/zetesis-wgpu/src/tight/mod.rs:232` |
| enum | `zetesis_wgpu::tight::TightSupport` | `crates/zetesis-wgpu/src/tight/mod.rs:27` |
| struct | `zetesis_wgpu::tight::device::GpuTightOracle` | `crates/zetesis-wgpu/src/tight/device.rs:59` |
| struct | `zetesis_wgpu::tight::device::PreparedTightSubmission` | `crates/zetesis-wgpu/src/tight/device.rs:1115` |

## Unused dependencies

`cargo-udeps` 0.1.61, run with nightly as the tool requires. The toolchain is
`rustc` 1.102.0-nightly (`5989b83b125120725b75332ca63d15fe93c912dd`,
2026-12-03), host `x86_64-unknown-linux-gnu`, LLVM 23.1.7. Git HEAD
`afabbe336ad30fac264942ac736bdb882ea0427f`. Started 2026-12-04T20:32:24Z,
finished 2026-12-04T20:34:00Z. Exit 1.

```sh
CARGO_TARGET_DIR=/tmp/survey-targets/udeps \
  cargo +nightly udeps --locked --workspace --all-targets --all-features \
  -j 2 --color never
```

Stdout:

```text
unused dependencies:
`zetesis-wgpu v0.9.0 (/agent/repos/zetesis/crates/zetesis-wgpu)`
└─── dev-dependencies
     └─── "zetesis-test-support"
Note: They might be false-positive.
      For example, `cargo-udeps` cannot detect usage of crates that are only used in doc-tests.
      To ignore some dependencies, write `package.metadata.cargo-udeps.ignore` in Cargo.toml.
```

Stderr is 551 lines. `grep -E '^(warning|error)'` on that file, then
`sort | uniq -c`, printed:

```text
      2 warning: duplicate package mentioned in toml wgpu v30.0.1. wgpu
      1 warning: overflow evaluating the requirement `Session<'static>: std::marker::Send`
      1 warning: overflow evaluating the requirement `std::result::Result<Vec<Candidate>, GpuError>: Send`
      1 warning: overflow evaluating the requirement `std::result::Result<Vec<selection::Candidate>, GpuError>: Send`
      6 warning: use of deprecated method `std::sync::atomic::Atomic::<u64>::fetch_update`: renamed to `try_update` for consistency
      5 warning: use of deprecated method `std::sync::atomic::Atomic::<usize>::fetch_update`: renamed to `try_update` for consistency
      1 warning: `zetesis-ferraris` (lib) generated 1 warning (run `cargo fix --lib -p zetesis-ferraris` to apply 1 suggestion)
      1 warning: `zetesis-ferraris` (lib test) generated 1 warning (1 duplicate)
      1 warning: `zetesis-solve` (test "integration") generated 1 warning
      1 warning: `zetesis-stable` (lib) generated 6 warnings (run `cargo fix --lib -p zetesis-stable` to apply 6 suggestions)
      1 warning: `zetesis-stable` (lib test) generated 6 warnings (6 duplicates)
      1 warning: `zetesis-themelios` (lib) generated 3 warnings (run `cargo fix --lib -p zetesis-themelios` to apply 3 suggestions)
      1 warning: `zetesis-themelios` (lib test) generated 3 warnings (3 duplicates)
      1 warning: `zetesis-validation` (lib test) generated 1 warning (run `cargo fix --lib -p zetesis-validation --tests` to apply 1 suggestion)
      1 warning: `zetesis-wgpu` (lib) generated 1 warning
      1 warning: `zetesis-wgpu` (lib test) generated 1 warning
```

## Other Ruling 3 measurements

CRAP scores and `target/` size after `scripts/check.sh full` are not in this
revision of the file. The macOS `target/` row stays blank until Forge fills
it from gregory-mac.

# 0.10.0 review log

A branch working document. Each topic branch is reviewed before it merges
into `perf/clingo6-lessons/integration`. Severity is the reviewer's: P1 must
fix, P2 should fix, P3 consider.

Review command, run in the branch's worktree:
`codex review --base perf/clingo6-lessons/integration` (model
`gpt-6.2-astra`, read-only sandbox, as its header prints).

## Tally

| Count | Value |
| --- | ---: |
| Defects the review caught | 443 |
| Defects that slipped past it, found later | 3 |

A slip is counted when a later check (Crucible, a Mac or Linux gate, a test)
finds a defect in a change the review passed.

## 1. PR #57, `survey-0012` (the 0012 survey)

- Head reviewed: `5c9bd4b1e99e60ebc0f8efc77e6b1c31a19b4f1d`.
- Verdict: the survey cannot yet serve as the cleanup baseline.
- Disposition: merged unchanged as a dated observation (`6d9bae146`), on
  the owner's word; each finding is fixed as an addition on the WP-00 branch.

| # | Sev. | Finding | Disposition |
| --- | --- | --- | --- |
| 1 | P1 | The API listing omits re-exports and gives definition paths, not importable ones | Fixed in `5b5acd422`: the API baseline lists importable paths; its limits name the unexpanded prelude globs |
| 2 | P1 | No CRAP scores with coverage | Fixed in `0b3fd2bb1`: `crapper` over the workspace coverage LCOV, macOS |
| 3 | P1 | No `target/` size after `check.sh full` on either host | Partly fixed in `0b3fd2bb1` and `199d84da8`: macOS sizes per step of a split run; the uninterrupted-run size is unmeasured on both hosts |
| 4 | P2 | 68 dryer pairs left AMBIGUOUS | Deferred on the owner's word: classified with 43 new pairs at the start of the cleanup package (`41ee08cbc`) |
| 5 | P2 | dryer run at 0.82, not the 0.80 the review asks for | Fixed in `41ee08cbc`: 0.82 reproduces the survey; 0.80 gives 75 more pairs |
| 6 | P2 | Commands carry machine-local paths | Fixed in `41ee08cbc`: the addendum's commands use placeholders |
| 7 | P3 | udeps command does not pin its nightly | Fixed in `41ee08cbc`: run with `+nightly-2026-12-04`; same finding |

## 2. PR #59, `clingo-version-source` (one source for the clingo pin)

- Head reviewed: `1571ebe908b637e0265c5b6f0ca51caa77088b8c`.
- Verdict: the new test breaks non-Unix builds and does not verify that a
  refused oracle leaves no campaign records.
- Disposition: absorbed into `perf/clingo6-lessons/wp-01-clingo-pin`; fixed
  in `0f8ad9385`.

| # | Sev. | Finding | Disposition |
| --- | --- | --- | --- |
| 1 | P2 | Shell-based test calls a Unix-only helper unconditionally | Fixed: the shell test left the crate |
| 2 | P2 | Refusal test reads the wrong stream and runs against the real checkout | Fixed: fixture tests check the message, no campaign and no records |
| 3 | P3 | No test that the shell gate follows a changed pin | Fixed: fixture with pin 9.9.9; two script mutants each fail it |

## 3. `perf/clingo6-lessons/wp-01-clingo-pin`

- Absorbs #59, fixes entry 2, moves the pin to clingo 5.8.3, and keeps the
  sealed scalability manifest's 5.8.2 as history.
- Head reviewed: `06ddc3d23`.
- Verdict: the pin moves, but four live oracle tests still require 5.8.2.
- Disposition: fixed in `cc55d2753`; re-reviewed once, as finding 1 is a
  must-fix (findings 3 and 4).

| # | Sev. | Finding | Disposition |
| --- | --- | --- | --- |
| 1 | P1 | Four oracle tests compare the live `Solver` line with a 5.8.2 capture | Fixed: compared with the pinned `VERSION`; with 5.8.3 the four failed before and pass after |
| 2 | P2 | Pin test asserts shell source text, not gate behavior | Fixed: source-text assertions removed; the fixture refusal names the changed pin |
| 3 | P2 | Re-review: two replay tests no longer check the fixtures' recorded 5.8.2 | Fixed in `556b7a90c`: checked beside the live pin |
| 4 | P3 | Re-review: no test that a missing pin file stops the gate | Fixed in `556b7a90c`: a fallback mutant fails the new test |

- Checks on `556b7a90c` and before it: `scripts/check.sh oracle` with clingo
  5.8.3 passed on `cc55d2753` (15 campaigns, each exit 0); the touched
  ignored oracle tests pass with 5.8.3 on `556b7a90c`; strict Clippy on the
  four touched crates passes. The portable gate has not run on this branch.

## 4. `perf/clingo6-lessons/wp-00-guardrails`

- Byte-identity harness and baseline, API baseline, survey addendum, tool
  readiness, and draft rulings 0015 and 0016.
- Head reviewed: `0b3fd2bb1`.
- Verdict: the harness can certify failed or empty runs as identical and
  reject valid projected answers.
- Disposition: fixed in `8124188d5` (harness) and `199d84da8` (records).
  Findings 1 and 2 are must-fix, so one re-review follows. The harness's
  self-test (`scripts/byte-identity/self-test.sh`) plants a defect for each
  check and passes 17 of 17 rows; with the old receipt selection restored
  in a scratch copy, its false-receipt row fails.

| # | Sev. | Finding | Disposition |
| --- | --- | --- | --- |
| 1 | P1 | A failed solve on both sides compares as identical | Fixed: every `--all` run must exit 0 with an exhausted, error-free outcome |
| 2 | P1 | One varying repeat exempts every many-worker difference | Fixed: text differences pass only as answer order; receipts are judged per field |
| 3 | P2 | `paths(scalars)` drops `false` receipts | Fixed: leaves chosen by type |
| 4 | P2 | Bounded check ignores completion and coverage | Fixed: checked against the bounded-mode outcome |
| 5 | P2 | Bounded run only at many workers | Fixed: at one and many workers |
| 6 | P2 | Projected answers compared by representative | Fixed: by shown output and class counts; representatives and projection work recorded apart; a projected fixture added |
| 7 | P2 | Receipt extraction errors pass as empty receipts | Fixed: each stage's status checked; the run stops with status 2 |
| 8 | P2 | Source bytes not checked against the manifest | Fixed: entry and include digests checked before any run |
| 9 | P2 | An empty population reports identical | Fixed: refused, and verdict rows counted |
| 10 | P2 | Repeats' G receipts not compared | Fixed: each repeat's G must equal the one-worker G |
| 11 | P2 | Listing does not expand the facade's prelude globs | Fixed: claim narrowed; limit recorded |
| 12 | P2 | Split-run sizes presented as the full-build figure | Fixed: marked as per-step; the 20 GiB limit stated as local to this host |
| 13 | P3 | Book links to rulings leave the rendered manual | Fixed: repository links |

Re-review of `b1830ec8a`. Fixed in `0f9b2c61e` (harness) and `5df713e8f`
(records). These fixes follow the one re-review and are not reviewed again.
Checks: the self-test passes 27 of 27 rows; the corpus baseline was re-run
(base against base `identical`; base against head failed S at 14 workers on
one program). After the owner settled draft 0015 Ruling 5 on 2026-12-11, S
at many workers is recorded, and both runs are `identical`.

| # | Sev. | Finding | Disposition |
| --- | --- | --- | --- |
| 14 | P1 | A bounded optimization run must deliver every tie | Fixed: min(2, family size) members; optimum, costs and tie count checked apart from delivery; a four-tie fixture |
| 15 | P1 | Incomplete repeats feed receipts | Fixed: each repeat must complete; S and M at many workers are `incomplete` without samples |
| 16 | P2 | Projected classes compared by display | Fixed: keyed by the `#project NAME/ARITY.` domain; other forms `unsupported`, which fails |
| 17 | P2 | A missing or unknown required cell passes | Fixed: allowed verdicts per column; a failure inside a verdict is recorded; `--summarize` tests a blank cell |
| 18 | P2 | A renumbered answer passes as order | Fixed: answer numbers must run 1, 2, 3; blocks sort within their own section |
| 19 | P2 | jq failures enter comparison files | Fixed: each extraction checked, diagnostics apart; failed runs are not extracted |
| 20 | P2 | Missing statistics yield empty receipts | Fixed: a `--stats` document without statistics is a tooling failure |
| 21 | P2 | Digest list not checked against the include closure | Fixed: includes followed from each entry; every file read must be listed and match |
| 22 | P2 | `--repeats 0` passes repeat checks | Fixed: refused |
| 23 | P2 | Baseline page qualifies an older harness | Fixed: corpus re-run with the delivered harness; page and TSVs replaced |
| 24 | P2 | Self-test state directory relative | Fixed: output resolved to an absolute path |
| 25 | P3 | Case artifact names can collide | Fixed: duplicate names refused |
| 26 | P3 | API listings linked as a directory | Fixed: each crate links to its listing |

Slipped past both reviews, found by the baseline re-run: the harness
required M receipts equal to the base at 14 workers, which draft 0015
Ruling 5 does not ask; one executable differed from itself there. Fixed in
`0f9b2c61e`: M at many workers is recorded.

## 5. `perf/clingo6-lessons/wp-00-semgrep`

- Five proposed semgrep review rules and their fixtures.
- Head reviewed: `6d95761bd`.
- Verdict: the rules miss real work charges and report crate-private
  structs as public API.
- Disposition: fixed in `4a56b7a2c`. Finding 1 is a must-fix, so one
  re-review follows. Checks: rule fixtures 5 of 5; a baseline scan of a
  committed guard-only change reports the function with the new rule and
  nothing with the old; a full scan at `678f57353` has no matching errors.

| # | Sev. | Finding | Disposition |
| --- | --- | --- | --- |
| 1 | P1 | Charge sites compared by text and count miss a charge moved under a guard | Fixed: the finding is the whole charging function |
| 2 | P2 | `Meter::bounded` not matched | Fixed: `bounded` added; methods match any arguments |
| 3 | P2 | One finding per struct field misses removals and unit-struct changes | Fixed: the finding is the whole exported struct, of any shape |
| 4 | P2 | `pub(crate)` structs reported as public API | Fixed: matched by text, `pub struct` only |
| 5 | P2 | Probe markers of the portable check not matched | Fixed: its three spellings added, case-insensitive |
| 6 | P2 | Test-only sources reported | Fixed: one exclusion list for every rule, checked against each file's `cfg(test)` declaration |

Re-review of `4a56b7a2c`. Fixed in `1b6490a99`, after the one re-review and
not reviewed again. Checks: rule fixtures 5 of 5, and the prior rules fail
four of them; a full scan at `678f57353` has no matching errors; in a
scratch tree, the inventory lists a function that lost its charge while
another gained one.

| # | Sev. | Finding | Disposition |
| --- | --- | --- | --- |
| 8 | P2 | Reservations charge without a listed call | Fixed: `Meter::under_reservation` and `Meter::charge_receipt` matched; `with_reservation` reported |
| 9 | P2 | Equal totals hide a lost item | Fixed: `.semgrep/inventory.sh` lists items; `comm -23` shows those only at the base |
| 10 | P2 | A generic default's parentheses end the struct late | Fixed: generic parameters read before the body; `Entry` ends at its brace |
| 11 | P2 | Macro-declared structs not matched | Fixed: `$name` accepted |
| 12 | P2 | Inline test exclusions on one rule only | Fixed: on every rule, with fixtures |
| 13 | P2 | Fixture command finds no rules | Fixed: the configuration is named in both files |
| 14 | P3 | One fixture covers all charging operations | Fixed: one function per operation |
| 7 | P3 | Compiled-regex statics reported as shared state | Fixed: `LazyLock<Regex>` and `OnceLock<Regex>` exempt |

One further defect was found while fixing finding 1, not by the review: the
first whole-function form stopped Semgrep on nine files with an empty
function body (no range for the body). It cost no finding at the reviewed
head and is fixed in the same commit. It is not counted as a slip: the
reviewed rule did not have it.

## 6. `perf/clingo6-lessons/wp-01-const`

- Adds `-c`/`--const NAME=VALUE` through the library's `ConstantBindings`,
  and makes `Options` and `RunError` non-exhaustive (accepted break, see
  [api-changes.md](api-changes.md)).
- Head reviewed: `7b03f13c4`.
- Verdict: values skip source limits; the runner drops a bundle's bindings;
  several cases differ from clingo 5.8.3's `-c`.
- Disposition: fixed in `9f4c2174d`, each clingo case checked with clingo
  5.8.3; re-reviewed once, as findings 1 and 2 are must-fix.

| # | Sev. | Finding | Disposition |
| --- | --- | --- | --- |
| 1 | P1 | Values skip the source byte, node and depth limits | Fixed: checked under the source's `AdmissionOptions`; bytes and nodes counted over all definitions; a mutant without the check fails the depth test |
| 2 | P1 | The runner replaces bindings set on a `SourceBundle` | Fixed: `--const` is merged with them, a shared name refused; a replacing mutant fails both new tests |
| 3 | P2 | A value can end its statement and add a directive | Fixed: exactly one `#const` required in the syntax tree, before raising |
| 4 | P2 | Duplicate names found only after input loading | Fixed: the whole set is checked when the invocation is parsed, under the configured limits |
| 5 | P2 | Errors in a bound value point at the replaced `#const` | Partly fixed: the replaced statement is removed, so it is no longer named. Not fixed: clingo names the argument (`<n=1/0>:1:3-6`); that needs bindings in the diagnostic source catalog, left for later |
| 6 | P2 | `-c n=n` refused as a cycle | Fixed: the identity binding removes the definitions and adds none, giving `p(n)` as clingo |
| 7 | P2 | A binding replaces only the first of several definitions | Fixed: every definition of a bound name is removed and not checked for duplicates |
| 8 | P3 | The refusal test cannot tell refusal before loading | Fixed: run against a missing input; the refusal must name the constant, not the file |
| 9 | P3 | Cost statements are not worst-case | Fixed: parse and bind costs restated |
| 10 | P3 | Manual example names a missing `queens.lp` | Fixed: `examples/scalability/n-queens.lp -c n=4`, 2 answers in zetesis and clingo |

- A difference from clingo is kept on purpose: `-c n=f(n)` is refused as a
  cyclic definition, where clingo 5.8.3 gives `p(f(f(n)))`.
- Checks on `9f4c2174d`: tests of `zetesis-cli` and `zetesis-themelios`
  pass; the three Clippy profiles of `scripts/check.sh` and the workspace
  docs pass with warnings denied. `scripts/check.sh portable` passed on
  `7b03f13c4` (exit 0, 128 test groups).

Re-review of `c8f0393f6`. Fixed in `295b05d84`, after the one re-review and
not reviewed again.

| # | Sev. | Finding | Disposition |
| --- | --- | --- | --- |
| 11 | P1 | `merge` skips the combined limit check | Fixed: bindings keep bytes, nodes and depth; `merge` adds them; preparation checks the totals against the source's limits, or the bundle's remaining node budget and depth |
| 12 | P2 | A line comment swallows the appended period | Fixed: the period stands on its own line; `n=2 %note` gives 2 atoms and `n=1. %note` is refused, as clingo 5.8.3; both tests fail without the fix |
| 13 | P2 | A bound value's error names the input file's span | Fixed: a constructed definition gets a site with its statement and no source span; the CLI test fails without the fix. The clingo form (`<n=1/0>:1:3-6`) is still open, as finding 5 |
| 14 | P2 | A refusal copies an oversized definition whole | Fixed: a limit refusal keeps at most a 64-byte excerpt |
| 15 | P2 | An out-of-range numeral is reported as malformed | Fixed: `ConstantBindingError::NumberOutOfRange` |
| 16 | P3 | Definitions are parsed twice on a successful run | Not fixed: the second parse is bounded by the limits and small; keeping the checked set in `Options` could go stale when a caller changes `constants` afterwards |
| 17 | P3 | `bind` scans every statement when nothing is bound | Fixed: it returns the statements unchanged |

- Checks on `295b05d84`: tests of `zetesis-cli` and `zetesis-themelios`
  pass; the three Clippy profiles of `scripts/check.sh` and the workspace
  docs pass with warnings denied.

## 7. `perf/clingo6-lessons/wp-01-corpus-index`

- Adds the schema 3 corpus index (`validation/corpus/index.json`,
  rulings 0002 and 0017) and `zetesis-corpus index` and `check`, run in
  `scripts/check.sh portable`.
- Head reviewed: `4dac9a816`.
- Verdict: regeneration does not keep ids; the checker accepts inputs the
  campaign loaders refuse.
- Disposition: fixed in `e4805e072`; re-reviewed once, as findings 1 to 3
  are must-fix. Eleven findings are counted as caught; finding 6 is a gap
  in scope, deferred, and not counted.

| # | Sev. | Finding | Disposition |
| --- | --- | --- | --- |
| 1 | P1 | Ids are derived from paths, not kept across changes and moves | Fixed: the committed index is the registry; unchanged bytes and contract keep an id, also when moved; a change or a vanished program is refused until `zetesis-corpus retire` records it; the new program gets `id~N`, named as `replaced_by`. A mutant without the change check fails two tests |
| 2 | P1 | Reads are not confined to the repository | Fixed: every read goes through `corpus_files` (canonical root, confined, regular file); a link to an identical copy outside is refused, and the test fails without the confinement |
| 3 | P1 | Campaign seals are not required; a missing manifest shrinks a panel | Fixed: the correctness, scalability, curated and three corpus bundle seals are required; a missing campaign manifest or a panel without its cases is refused. A mutant without the curated seal fails its test |
| 4 | P2 | The runners' case names are not aliases | Fixed: each entry also has its campaign name; every case name of the seven in-tree panels of the 0.9.0 release record resolves (test) |
| 5 | P2 | Included kr-domains originals are not verified | Fixed: `examples::verify_originals` audits all originals; a changed included original is refused (test) |
| 6 | P2 | The generated `series22` workloads have no ids | Deferred: the approved plan indexes the three panels; generated workloads and the other campaign panels go with the rebuilt panels of WP-01 |
| 7 | P2 | The bundle reader admits what the workload loader refuses | Fixed: each bundle is admitted by `performance::bundles::load` with the campaign's default limits; a member recorded twice is refused |
| 8 | P2 | The byte ceiling is checked on one observation, then read unbounded | Fixed: the opened handle is checked and at most the limit plus one byte is read (`corpus_files`) |
| 9 | P2 | Bundle provenance is inferred from the directory | Fixed: a bundle's own README is its record; the supplied poker programs are `vendored`; the exact Vaelii programs carry their upstream and revision |
| 10 | P2 | `index` can write an index that `check` cannot read | Fixed: the rendered index is refused above the limit before it is written |
| 11 | P3 | Regeneration makes the index owner-readable only | Fixed: written through a staged file with the existing file's permissions, or the umask's (test) |
| 12 | P3 | The stale line is found after line endings are removed | Fixed: the first differing byte is located; a CRLF-only difference is reported on line 1 (test) |

- Checks on `e4805e072`: the `zetesis-validation` and `zetesis-bench` tests
  pass (25 index tests); Clippy on `zetesis-validation` and its docs pass with
  warnings denied; `zetesis-corpus check` verifies 164 entries, 183 files and
  3 panels.

Re-review of `8b155a044`. Fixed in `bfdd6f54a`, after the one re-review and
not reviewed again. All thirteen are counted as caught.

| # | Sev. | Finding | Disposition |
| --- | --- | --- | --- |
| 13 | P1 | One change to a shared include cannot be retired id by id | Fixed: `retire` takes several ids and applies them together; a test changes two programs and shows one id alone is refused and both together pass |
| 14 | P1 | Contracts built in code are identified by the function's name | Fixed: the entry records the SHA-256 of the contract the campaign constructor builds |
| 15 | P1 | The staging file is truncated and followed, not created exclusively | Fixed: a uniquely named file created exclusively in the confined index directory, permissions set on its handle |
| 16 | P2 | The runners' own entry names and curated ids are not aliases | Fixed: each bundle's manifest entry and each curated id are aliases (test) |
| 17 | P2 | A second revision at one path leaves the earlier link empty | Fixed: a retirement records its program, and the new id links to the retirement at its place; a mutant linking by proposed id fails the test |
| 18 | P2 | A program back at an earlier path is refused as changed | Fixed: registered entries are compared by content (digests and contract) at any place they have had (test) |
| 19 | P2 | The originals directory may be a link outside the repository | Fixed: every directory given to a loader is confined first; a mutant without it fails the test |
| 20 | P2 | The bundle loader reads before the root is confined | Fixed: the root is resolved and confined before admission (test) |
| 21 | P2 | Rows with other constants point at the default-size contract | Fixed: such rows carry `"qualification": "reference"` (test) |
| 22 | P2 | The contract digest follows the build's map order | Fixed: keys are sorted by the index itself (test) |
| 23 | P2 | A missing provenance record passes | Fixed: every record must be a regular file in the repository (test) |
| 24 | P2 | Replacement links are not checked | Fixed: each link must name an id and chains must not cycle (tests) |
| 25 | P3 | A test finds the retirement by position | Fixed: by id |

- Checks on `bfdd6f54a`: the `zetesis-validation` and `zetesis-bench` tests
  pass (37 index tests); Clippy on `zetesis-validation` and its docs pass with
  warnings denied; `zetesis-corpus check` verifies 164 entries, 183 files and
  3 panels.

## 8. `perf/clingo6-lessons/wp-01-corpus-ruling`

- Proposes ruling 0018: an ASP corpus in kr-domains form, complete before
  the 0.10.0 solver work (documentation only).
- Head reviewed: `0fc8ab21f`.
- Verdict: the rules cannot keep vendored bytes while requiring annotations
  in them, and a case name can certify the wrong historical workload.
- Disposition: answered in `59b6009d4`, which also adds the owner's rule on
  the copy's annotation syntax; re-reviewed once, as findings 1 and 2 are
  must-fix. All twenty findings are counted as caught.

| # | Sev. | Finding | Disposition |
| --- | --- | --- | --- |
| 1 | P1 | Contracts required inside byte-exact sources that lack them | Fixed: an authored scenario includes the vendored file and carries its contract |
| 2 | P1 | Case names resolve historical workloads ambiguously | Fixed: workloads are looked up by panel position |
| 3 | P2 | A panel digest is not a program identity | Fixed: `unresolved` entries where only a panel digest is known |
| 4 | P2 | No state for a case without a verdict | Fixed: `unqualified` entries, out of qualified panels |
| 5 | P2 | Queens variant 01 has a literal board | Fixed: an authored parameterized form for other sizes |
| 6 | P2 | Removed measurement interfaces not named as breaking | Fixed: named under 0008, with the replacement and stage |
| 7 | P2 | Shared graphs do not supply every encoding's inputs | Fixed: each scenario supplies its encoding's inputs |
| 8 | P2 | Unindexed cells cannot be retired | Fixed: registered first; only existing ids retire |
| 9 | P2 | The completeness scan would reject teaching examples | Fixed: declared exclusion |
| 10 | P2 | The owner's decisions and the drafter's rules are not separated | Fixed: one `Picked:` line each; the rules credited to the drafter |

Re-review of `59b6009d4`. Answered in `308ca8f48`, after the one re-review
and not reviewed again.

| # | Sev. | Finding | Disposition |
| --- | --- | --- | --- |
| 11 | P1 | zetesis does not admit `#const ... [override]` | Fixed: native admission of `#const` policies is a prerequisite change; sized scenarios are checked with both solvers |
| 12 | P1 | The retained 0.8.0 manifests do not have the 0.9.0 digests | Fixed: `external` needs evidence tying a hash to the run, otherwise `unresolved` |
| 13 | P2 | elenctic counts distinct displays, not tied models | Fixed: that multiplicity stays a native check beside the annotation |
| 14 | P2 | Editing the sealed copy breaks its seals | Fixed: the edit lands with the move of its readers and seals, a named exception to 0002 Ruling 4 |
| 15 | P2 | A position is not a workload identity | Fixed: occurrences map many-to-one, checked against the release's aliases |
| 16 | P2 | Unscheduled release entries are not checked | Fixed: they resolve to ids, in no qualified panel |
| 17 | P2 | Replacements are linked only when the path is unchanged | Fixed: a retirement may name its replacement explicitly, verified by the index |
| 18 | P2 | No 0.9.x deprecation step for version 2 manifests | Fixed: stated as needing the owner's decision under 0008 |
| 19 | P2 | `Workload::authored` also takes amendments | Fixed: named in the break |
| 20 | P2 | The oracle gate population is undefined for absent sources | Fixed: verified local sources only; the rest reported apart |

The owner then recast the ruling (one corpus tree filed by problem;
items from other sources as edited copies; a procedure for adding items;
the manifest forms removed without a deprecation release), and allowed a
third review, beyond the kickoff's limit, of `5287978ef`. Answered in
`bd1c8382d`, not reviewed again.

| # | Sev. | Finding | Disposition |
| --- | --- | --- | --- |
| 21 | P1 | Completeness by id does not make the baseline runnable | Fixed: catalog and runnable completeness reported apart; an unresolved baseline workload blocks unless the owner records an exception |
| 22 | P1 | Moving files leaves the sealed readers on old paths | Fixed: a branch that moves a program migrates its readers and seals in the same branch |
| 23 | P1 | Edited clingo copies lose the upstream assertion check | Fixed: the original is decoded from the retained excerpt and checked as today; the copy is qualified by its own contract |
| 24 | P2 | Contract refusals ignore qualification | Fixed: qualified programs need contracts, unqualified ones none; qualified batches refuse unqualified and unresolved ids |
| 25 | P2 | Occurrences of two release records collide | Fixed: keyed by release record, panel and position |
| 26 | P2 | A list of ids loses the execution budgets | Fixed: a batch records or names its execution profile |
| 27 | P2 | Intake copies without checking redistribution rights | Fixed: licence check first, else `external`; one notice file per source |
| 28 | P2 | No authoritative input for new provenance | Fixed: `zetesis-corpus add` records origin in the committed index |
| 29 | P2 | Per-instance elenctic runs fail on sibling includes | Fixed: `--root corpus` |
| 30 | P2 | The unindexed-file refusal catches metadata | Fixed: ASP files and their includes only; metadata validated apart |
| 31 | P2 | Decision fields do not follow the ruling format | Fixed: one timed `Picked` per message, verbatim; `Meaning` credited |

After the third review the owner asked for one source for each fact,
which commands also respect; rule 9 of 0018 (`19197cbf4`, `6475cc647`)
states it. That rule is not reviewed.

- Checks: documentation only; `git diff --check` passes; portable passed
  on `a350d3df5` (exit 0, 128 suites ok, none failed).

## 9. `perf/clingo6-lessons/wp-01-corpus-tree`

- Moves the ASP corpus into `corpus/` (ruling 0018): the kr-domains copies,
  the authored and Vaelii programs, the curated clingo programs, one index and
  the correctness batch; removes the old trees and their loaders.
- Head reviewed: `7e152d203`.
- Verdict: the registry cannot retire or replace a changed or vanished
  program, the documented curated comparison stops before any solver runs,
  and the comparison verdict is tied to a fixed count of 94.
- Disposition: answered in the next commit; re-reviewed once, as findings
  1 to 3 are must-fix. All twelve findings are counted as caught.

| # | Sev. | Finding | Disposition |
| --- | --- | --- | --- |
| 1 | P1 | `retire` and `add --replaces` reconcile first and refuse a changed or vanished program | Fixed: the ids being retired are set aside before reconciling; the tests drive both commands, not an edited index |
| 2 | P1 | The publication guard protects the whole checkout, so a report under `target/` is refused | Fixed: the guard protects the input folders (`corpus/` and the curated folder), not the repository |
| 3 | P1 | The comparison requires a fixed 94 cases, not the batch's population | Fixed: the batch's length, named by its digest; a verdict also needs at least one case |
| 4 | P2 | Retired ids drop their aliases | Fixed: a retired record keeps its entry's aliases, which stay unique; the three retired records regain theirs |
| 5 | P2 | The comparison ignores the batch profile's limits | Fixed: the request's limits are optional and default to the profile's; the report records the limits used |
| 6 | P2 | `@count` is compared with model occurrences, not distinct displays | Fixed: an annotation's count is a shown-set count, checked against distinct displays |
| 7 | P2 | `check` does not verify batch membership | Fixed: every batch must list live ids; one batch reader serves `check` and the loader |
| 8 | P2 | A taken program's licence file and taken digest are not verified | Fixed: the licence must be a file under `corpus/licenses/`; unedited bytes must have the taken digest |
| 9 | P2 | Includes may leave the corpus | Fixed: an include must name a file under `corpus/domains/` or `corpus/shared/` |
| 10 | P2 | Loading a batch scans the whole tree without a bound | Fixed: the loader verifies only the selected closures, within the batch's limits |
| 11 | P2 | An included file's annotations are not checked on a cache hit | Fixed: checked on every use; an include of a runnable program is refused |
| 12 | P3 | The scalability options' root is documented as `corpus` | Fixed: both options name the repository root |

Re-review of `d1d1d0245`. Fixed in the next commit, after the one re-review
and not reviewed again. All eleven are counted as caught.

| # | Sev. | Finding | Disposition |
| --- | --- | --- | --- |
| 13 | P1 | Replacement links are checked before the set-aside ids return | Fixed: links are checked after every id is back; a replacement may itself be replaced or retired (tests) |
| 14 | P1 | Performance comparisons read the batch seal as the corpus identity, but the batch holds only ids | Fixed: every input seal after the executables (batch, index, sources) must be equal across reports (test) |
| 15 | P2 | A cached file's record is not compared with another entry's record of it | Fixed: each record is compared with the verified file on every use, in either batch order (test) |
| 16 | P2 | An entry may list files its program does not reach | Fixed: the list must equal the files reached through the verified includes, in discovery order (test) |
| 17 | P2 | The batch loader skips the index's schema and uniqueness checks | Fixed: one index parser checks both for every reader (test) |
| 18 | P2 | The index is read beyond the caller's metadata limit | Fixed: the smaller of the caller's limit and the index's own (test) |
| 19 | P2 | An include may name a folder and cancel it (`missing/..`) | Fixed: refused, as clingo would refuse a missing folder (test) |
| 20 | P2 | The old names of the 94 replaced ids sit on their replacements | Fixed: moved to the retired records, whose links name the replacements; every old name still resolves |
| 21 | P2 | The 14 taken domain models have no origin record | Fixed: the index records the origin of every domain and shared file; `check` refuses a file without one; `add` records a new one (tests) |
| 22 | P2 | A taken digest with edits is not checked for form | Fixed: always 64 lowercase hexadecimal digits (test) |
| 23 | P2 | Comparison guides use the old root and case paths | Fixed: `.` as root and `corpus/...` case paths |

## 10. `perf/clingo6-lessons/wp-01-curated-contracts`

- Makes the corpus index the registry only (owner's cleanup, ruling 0018):
  no digests or closures in the index, an edited program keeps its id, runs
  seal the bytes they read; the curated campaign goes and the 24 curated
  programs become a batch with header contracts; manifest contracts move
  into program headers.
- Head reviewed: `fdf9c13b8`.
- Verdict: comparison reports lose the identity of included files, and the
  loader reads a whole include closure before charging the batch limits.
- Disposition: answered in the next commit; re-reviewed once, as findings
  1 and 2 are must-fix. All ten findings are counted as caught.

| # | Sev. | Finding | Disposition |
| --- | --- | --- | --- |
| 1 | P1 | Comparison reports record only the program's digest, not its includes' | Fixed: each case result lists every included file with the digest of the bytes read (tests) |
| 2 | P1 | The loader follows every include before it charges the file and byte limits | Fixed: a new file is charged before it is read and its bytes as soon as they are (test) |
| 3 | P2 | `einstein-riddle` is taken from kr-domains but not in `correctness` | Fixed in the documents: it joins the batch in its kr-domains form when zetesis reads `@query`; the two answer regressions cannot yet read its quoted answers |
| 4 | P2 | No command runs the `curated` batch against both solvers | Deferred to the next branch, `zetesis-corpus test BATCH` |
| 5 | P2 | Batch mode of `byte-identity.sh` keeps only the last `#include` of a line | Fixed: every directive of a line is read |
| 6 | P2 | A failed hash is recorded as an empty digest | Fixed: a digest must be 64 hexadecimal digits, and a failure stops the run |
| 7 | P2 | `check` passes a corpus with no registry | Fixed: `check` reads the registry itself; only `add` starts from an empty one (test) |
| 8 | P2 | Two live ids may name one program | Fixed: the index parser refuses a file two live records claim (test) |
| 9 | P3 | The removed module's `cfg` now limits `series_cells` to two platforms | Fixed: removed |
| 10 | P3 | The shared-file test counts retained files, not reads | Fixed: it checks that the shared file is charged once against the file limit |

Re-review of `939e8271a`. Fixed in the next commit, after the one re-review
and not reviewed again. All eight are counted as caught.

| # | Sev. | Finding | Disposition |
| --- | --- | --- | --- |
| 11 | P1 | Batch mode of `byte-identity.sh` misses an `#include` whose path is on the next line | Fixed: the scan reads code as clingo's lexer does (line and block comments, strings, directives across lines); a form it cannot read stops the run |
| 12 | P2 | `check` passes an included file that is not a domain or shared program, without an origin | Fixed: every included file must be a collected domain or shared file (test) |
| 13 | P2 | `check` and `add` keep every file's bytes of a closure | Fixed: the traversal keeps paths only; each caller's visit reads, checks and releases a file |
| 14 | P2 | The loader copies and parses a shared file again on each visit | Fixed: a source keeps its resolved include targets, which later visits traverse |
| 15 | P2 | The manifest of a batch run cannot be replayed with `--manifest` | Fixed: batch mode writes every case's files and digests into the manifest first, then verifies against it (a replay of a correctness run was identical) |
| 16 | P2 | The README and the `examples::load` documentation still promise pinned digests | Fixed: both say that the bytes read are recorded, not checked against an earlier seal |
| 17 | P3 | Vanished programs are found by a linear search per entry | Fixed: a set lookup |
| 18 | P3 | The typed case result does not expose the included files | Fixed: `CaseResult::includes`, which the JSON view uses (test) |

Review counts for this branch: 18 caught, 0 slipped so far.

## 11. `perf/clingo6-lessons/wp-01-corpus-runner-spec`

- Specifies the corpus runner, `zetesis-corpus test BATCH`
  (`docs/0.10.0/corpus-runner.md`), before any code.
- Head reviewed: `e81a56653`.
- Verdict: the runner could attribute a verdict to bytes or an executable
  that did not produce it, and a header-only check is weaker than the
  comparison it replaces where a header lists no answers.
- Disposition: the design was revised to a client of `zetesis-solve`
  (owner's ruling), which removes findings 1, 2, 5 and 8 by construction;
  contracts list complete answer sets where practical (owner's ruling).
  Re-reviewed once, as findings 1 to 3 are must-fix. All eleven are counted
  as caught.

| # | Sev. | Finding | Disposition |
| --- | --- | --- | --- |
| 1 | P1 | A child process reopens files, so a verdict may not concern the bytes sealed | Fixed: the runner solves the bundle built from the bytes the loader read |
| 2 | P1 | An answer is accepted without a completed capture and a successful exit | Fixed: no child process; completeness comes from the typed outcome |
| 3 | P1 | A header-only check misses wrong answers where a header names none | Fixed: contracts list complete answer sets where practical; `correctness_answers` keeps the exact comparison and the `full` stage runs it on the release build |
| 4 | P2 | An exhausted unsatisfiable optimization program would be inconclusive | Fixed: an exhausted enumeration with no answer set is complete |
| 5 | P2 | A GPU solve runs a binary whose identity is not recorded | Fixed: the runner is CPU only in 0.10.0 (open decision 1) |
| 6 | P2 | A case that never started has no outcome | Fixed: `not-started` |
| 7 | P2 | A failed report write is not distinguished from success | Fixed: exit 2; exit 0 requires every requested output written |
| 8 | P2 | A child whose cleanup does not finish is not handled | Fixed: no child process |
| 9 | P2 | The human-output reader has other users | Fixed: only the corpus adapter to it goes |
| 10 | P2 | The oracle test checks the `correctness` contracts only | Fixed: extended to every batch |
| 11 | P2 | The stated cost of the contract check is too low | Fixed: the check's actual cost is stated |

### Re-review of `cbc35b01b`

- Verdict: the revised design still checked the wrong family for
  optimization programs, reopened files to build the bundle, weakened the
  hard time limit, and left the exact comparison unbound to the batch.
- Disposition: all fixed in the specification, without a further review,
  as the rule requires. The owner's rulings of the same hour (the full
  elenctic reader; claim evaluation in `zetesis-solve`, built to move to
  themelios) were written in with the fixes and are reviewed with the code
  branch. Twelve findings, all counted as caught. The specification wrongly
  said that grounding ignores cancellation (finding 3).

| # | Sev. | Finding | Disposition |
| --- | --- | --- | --- |
| 1 | P1 | `collect` selects every answer set, not the optimal ones | Fixed: AS(P) and Opt(P) are separate searches, per claim range |
| 2 | P1 | `SourceBundle` has only path constructors, which reopen files | Fixed: a sealed-bundle constructor; tested by changing an include on disk |
| 3 | P1 | A polling deadline is not a hard limit; grounding does observe cancellation | Fixed: deadline plus a fixed grace on a worker thread; profile version 2 |
| 4 | P1 | `correctness_answers` is not tied to the batch or the source closure | Fixed: the fixture records membership and closure digests, checked by the test |
| 5 | P2 | The exact comparison drops display multiplicities | Fixed: multisets and occurrence counts; the multiplicity test ported |
| 6 | P2 | A validation-to-solve dependency makes clingo comparisons compile the solver | Fixed: a crate `zetesis-corpus` above both (open decision 8) |
| 7 | P2 | The oracle test covers the batch union, not the registry | Fixed: every live program, exclusions reported |
| 8 | P2 | A per-case deadline token does not observe the run's cancellation | Fixed: a linked case token, tested through the caller's handle |
| 9 | P2 | No typed adapter from solver answers to the checker | Fixed: the answer adapter, no rendering |
| 10 | P2 | The output limit has no defined meaning in a library run | Fixed: an answer budget charging every occurrence's canonical display |
| 11 | P2 | A completed unsatisfiable case loses its summary | Fixed: unsatisfiable, zero, no cost |
| 12 | P3 | The construction cost omits repeated occurrences | Fixed: stated over all occurrences |

## 12. `perf/clingo6-lessons/wp-01-corpus-runner`

- Implements the corpus runner, `zetesis-corpus test BATCH`, as the
  specification of section 11 describes; judges every live contract with
  elenctic; removes the clingo comparison of the corpus (`zetesis test
  corpus`, `zetesis-validate`), as the 0.10.0 break allows.
- Head reviewed: `329791d8a`.
- Verdict: the runner can judge a different family from elenctic, reject
  valid witnesses, or pass a case after its deadline.
- Disposition: all fixed, each with a test where one is honest; one
  re-review, as findings 1 to 4 are must-fix. All nineteen are counted as
  caught. The contract reader was also stricter than elenctic: it required
  an `@expect` without assumptions (fixed with finding 1).

| # | Sev. | Finding | Disposition |
| --- | --- | --- | --- |
| 1 | P1 | Scenario assumptions are spelled into the program before `#const` replaces names | Fixed in `62c3facf9`: an assumption naming a program constant is decided, not spelled (no answer set holds it); `SourceBundle::constant_names` (tests) |
| 2 | P1 | Claims are judged on every shown value, not on the shown literals | Fixed in `691682825`: `Shown` keeps classical literals only, as elenctic does (tests) |
| 3 | P1 | Claim evaluation does not observe the case's deadline | Fixed in `ca31bbfd0`: queries poll the case token, and a verdict reached after a stop is inconclusive (test) |
| 4 | P1 | A binding join has no memory bound | Fixed in `ca31bbfd0`: `BindingLimits` bounds the rows; excess is `QueryError::Rows`, inconclusive (test) |
| 5 | P2 | A failed count is reported before a cost claim's missing objective | Fixed in `691682825`: every claim's precondition is checked first (test) |
| 6 | P2 | `-f(1+1)` loses its sign | Fixed in `000c17e34`: the operand is evaluated before the sign applies (test) |
| 7 | P2 | A malformed `@assign` or `where` is taken for a clingcon claim | Fixed in `c93f98764`: `term = integer` lists are read as elenctic reads them (tests) |
| 8 | P2 | Included files recognize tags with a different rule | Fixed in `c93f98764`: one recognizer, `zetesis_validation::tags::tag_line` (tests) |
| 9 | P2 | Admission and bundle ceilings read as unsupported or a fault | Fixed in `2fcb026fa`: `FormulaFailure::is_resource_limit`; both are inconclusive (test of the classifier) |
| 10 | P2 | A stop or value limit while a display is evaluated is a solver fault | Fixed in `2fcb026fa`: inconclusive, by its typed cause |
| 11 | P2 | Shown terms ignore the caller's value limits | Fixed in `2fcb026fa` (test) |
| 12 | P2 | An interrupt in the watcher's last sleep is lost | Fixed in `825150f41`: the flag is read again after the run; no honest test of the race |
| 13 | P2 | A deadline beyond the clock panics | Fixed in `825150f41`: refused before any case, and checked per case (test) |
| 14 | P2 | The interrupt import does not compile off Linux and macOS | Fixed in `825150f41`: gated; elsewhere an interrupt ends the process. Not compiled for another target here |
| 15 | P2 | The version-first batch parse accepts a repeated field | Fixed in `916fa65cc`: the strict reading is from the bytes again (test) |
| 16 | P2 | Query variable numbers can overflow | Fixed in `ca31bbfd0`: refused as a shape error (test) |
| 17 | P2 | The shown-set index is rebuilt for each claim | Fixed in `691682825`: built once per family |
| 18 | P2 | The recorder runs clingo on the files, not the bytes hashed | Fixed in `651733a5e`: a snapshot of the hashed bytes; a new recording equals the fixture |
| 19 | P2 | The elenctic test does not check the process's exit status | Fixed in `4c9caa5ac` |

### Re-review of `73bfd7d17`

- Verdict: the runner could accept a verdict after its deadline, misclassify
  exhausted allowances, and disagree with elenctic on valid and malformed
  contracts.
- Disposition: ten fixed without a further review, as the rule requires;
  one deferred to the owner (finding 27). All eleven are counted as caught.
  Every live contract still reads (`zetesis-corpus check`).

| # | Sev. | Finding | Disposition |
| --- | --- | --- | --- |
| 20 | P1 | A poll samples the clock now and then, so a verdict can be accepted past the deadline | Fixed in `cd581f92f`: the verdict reads the clock against the case's absolute deadline (test) |
| 21 | P1 | A repeated variable is copied into a query instance before its value limits are checked | Fixed in `50b14db5a`: nodes and text are charged before each copy; a value limit is inconclusive (test) |
| 22 | P2 | The new ceiling classifier is partial; aggregate ceilings read as refusals | Fixed in `a2855e29d`: `is_resource_limit` is the grounding account's exhaustive classifier; the partial one is removed |
| 23 | P2 | Each search has a fresh atom allowance, though every family is held to the end | Fixed in `9e451ecf7`: one allowance of display bytes and atoms for the case (test, which fails under the old rule) |
| 24 | P2 | A cancelled query with no match returns an empty answer | Fixed in `50b14db5a`: the query polls before it scans and at each model (test) |
| 25 | P2 | `where` hides a missing witness | Fixed in `2aef03827`: the witness is read first (test) |
| 26 | P2 | A comment in a literal group swallows the terminator, and a `;` in a comment separates a query | Fixed in `2aef03827`: the terminator is on its own line; separators are read from tokens (tests) |
| 27 | P2 | Contract terms are evaluated with checked arithmetic; elenctic wraps at 32 bits | Deferred to the owner, then done in `77e30c171` on his ruling: contract terms take elenctic's 32-bit wrapping arithmetic (a negative exponent gives 0); program admission stays checked, and refuses a negative exponent by design (`4b4c445b4`) (tests) |
| 28 | P2 | The fixture's `path` is not checked against the case | Fixed in `c7b6afae6` (test, which fails on a swapped path) |
| 29 | P2 | An interrupt while the report is written is swallowed | Fixed in `24eab4ddd`: each publication step reads the flag; an interrupt there exits 2. No honest test of the race |
| 30 | P2 | Overflowing arities wrap in pattern validation | Fixed in `50b14db5a`: checked, a shape error (test) |

### Milestone design review of `8993b7a1b`

A design review at the end of the runner milestone, on the owner's word:
the runner against its goals and against what a solid, elegant corpus
runner is. It is a prompted, read-only `codex exec` review, not
`codex review`; its findings are a list for the owner to rule on, and no
review follows their fixes. The owner took all seven, in the order 1, 5,
2, 3, 4, 6, 7.

- Verdict: a solid replacement for the clingo comparison; keep the
  milestone open until the seven are done.
- Tally: findings 1 and 5 are defects in code both reviews above passed,
  so they are counted as slips. Finding 5's exit status for a single
  interrupt came from the fix for finding 29, which no review read. The
  other five are design changes, not counted.

| # | Weight | Finding | Disposition |
| --- | --- | --- | --- |
| 1 | must | A malformed literal group passes once equal statements are merged: `@answer-set { a. :- a }` reads as `a` | Fixed in `8d956a161`: each group is parsed once and checked as written, before lowering; separators and variable order come from the same tree (test) |
| 2 | must | Claims the runner cannot execute lose their meaning; finding 27 | Done in `77e30c171`: `@assign` and `where` claims are typed assignments, refused as clingcon claims; contract terms wrap as elenctic's (tests) |
| 3 | must | The judge takes a family and an index built apart from it; the report conflates two counts | Done in `662c4f3fa`: the family derives its shown sets and answers witness, cautious and brave questions; the report names answer sets, displays and shown sets apart (tests) |
| 4 | must | Twenty-two correctness cases with one or two optimal displays have no witness | Done in `574966a7a`: each display is witnessed, upheld by elenctic and by zetesis on the batch; the clingo fixture is recorded again, answers unchanged |
| 5 | must | A single interrupt exits 2, not 1; the report file is created before the batch loads | Fixed in `33ce95f8b`: the path is checked first, the report is published whole from a synced temporary file, and only a second interrupt fails publication (tests) |
| 6 | should | A sparse interpretation keeps its whole catalog alive under a small atom charge | Done in `8826e2d37`: one `ModelRetention` ledger for the case charges each catalog once and each selection (tests, one fails under a ledger per search) |
| 7 | should | Progress names the previous case and repeats the table's rows | Done in `4d5f719f4`: `[position/total] id` as each case starts; outcomes once, in the table (test) |

## 13. `perf/clingo6-lessons/wp-01-older-crap`

Long functions older than the runner, split to keep each under the
measured complexity bound, with the tests mutation asked for.

- Head reviewed: `4ad720682ea6b4f046fb0b3ada1748c3a66678fe`.
- Verdict: the cache change makes acceptance of an annotated include depend
  on batch order.

| # | Sev. | Finding | Disposition |
| --- | --- | --- | --- |
| 1 | P2 | A cached file is not checked again when a later case includes it; a hand-edited index can name an annotated domain file as a program | Fixed in `46741fe97`: the check on every use is restored; both orders are tested, and the earlier order fails under the mutant that survived |
| 2 | P3 | The add refusal tests accept a panic's exit status | Fixed in `46741fe97`: both require exit 2 |

## 14. `perf/clingo6-lessons/wp-01-bench-proposal`

- Proposes the design of `zetesis-bench` (`docs/0.10.0/bench.md`), before
  any code.
- Head reviewed: `b672cd9d55d6f730f0474df9bf4ae269b91fea9f`.
- Verdict: the example commands do not produce the complete families the
  design requires, and the comparison rules permit claims about different
  workloads or incomplete evidence.
- Re-reviewed once, as findings 1 to 7 are must-fix.

| # | Sev. | Finding | Disposition |
| --- | --- | --- | --- |
| 1 | P1 | The example commands pass the include closure; a file given twice is refused | Revised in `df914506a`: the program alone is passed, in a private copy of its sealed closure |
| 2 | P1 | The example commands do not enumerate every optimal tie | Revised in `df914506a`: `--all` and `--opt-mode=optN`; a reader refuses output that does not state completeness |
| 3 | P1 | One printed family is judged against claims of other ranges and scenarios | Revised in `df914506a`: only the claims that family can establish are judged; the rest are recorded as unchecked |
| 4 | P1 | Agreement ignores how often each display occurs | Revised in `df914506a`: equal displays with equal occurrences |
| 5 | P1 | The answer bytes are confused with the raw capture limit | Revised in `df914506a`: answer bytes on decoded displays; a separate capture allowance; the stopping limit is reported |
| 6 | P1 | The scalability replacement loses its clingo check | Revised in `df914506a`: clingo is its reference; a missing comparison is no pass |
| 7 | P1 | `compare` could compare different workloads or settings | Revised in `df914506a`: cases match by id and file digests, systems by command; what is left out is listed |
| 8 | P2 | A failing exit status with readable output could qualify | Revised in `df914506a`: each reader checks the exit status with the document |
| 9 | P2 | A reference timeout is not defined | Revised in `df914506a`: the pair table of section 5, after ruling 0009 |
| 10 | P2 | Size classes follow whichever reference the report has | Revised in `df914506a`: classes come from a 5.8.3 report, or are not shown |
| 11 | P2 | Milestones are scored without their evidence | Revised in `df914506a`: `not evaluated` when a prerequisite is absent |
| 12 | P2 | A version string does not pin the reference or the build | Revised in `df914506a`: claim runs: expected versions and a zetesis build record |
| 13 | P2 | Warmups are not told from measured rounds | Revised in `df914506a`: each observation has a role |
| 14 | P2 | The CLI's statistics types live in the matrix to be removed | Revised in `df914506a`: they move first; the order of work says so |
| 15 | P2 | The removals need a compatibility ruling, not only a changelog line | Revised in `df914506a`: put to the owner by name, decision 9 |
| 16 | P2 | The hyperfine experiment compares different output handling | Revised in `df914506a`: both sides read a pipe; the stated limitation is corrected |

Re-review of `97deb040e`; its findings are fixed and not reviewed again.

| # | Sev. | Finding | Disposition |
| --- | --- | --- | --- |
| 1 | P1 | A bounded win needs a qualified system, but qualification needs the timed-out reference | Revised in `9f911dfd3`: process, pair and case verdicts are separate levels |
| 2 | P1 | clingo's completion fields do not show every tie was enumerated | Revised in `9f911dfd3`: the reader is today's `answers::clingo_json`, kept |
| 3 | P1 | The scalability replacement loses the execution-route check | Revised in `9f911dfd3`: the zetesis reader checks the reported route |
| 4 | P1 | `compare` could call a change of limits a regression | Revised in `9f911dfd3`: a verdict only under the same limits in force |
| 5 | P1 | Milestones could be scored on another batch or build | Revised in `9f911dfd3`: scored only for the mandate's own configuration and build |
| 6 | P1 | The launcher is attested, not the solver that ran | Revised in `9f911dfd3`: both executables are recorded; version and build come from the solver |
| 7 | P2 | The report lacks the profile values | Revised in `9f911dfd3`: the limits in force are recorded |
| 8 | P2 | A raw-output hash cannot support an audit of agreement | Revised in `9f911dfd3`: canonical families are kept in sealed files |
| 9 | P2 | A solver-reported deadline reads as a partial enumeration | Revised in `9f911dfd3`: read as a deadline, with its clock |
| 10 | P2 | Rounds that disagree have no case verdict | Revised in `9f911dfd3`: every scheduled pair must be a ratio; else `inconsistent` |
| 11 | P2 | A claim run may lack an independent reference | Revised in `9f911dfd3`: required |
| 12 | P2 | clingo 6 membership can go stale | Revised in `9f911dfd3`: both clingos run and must agree; decision 11 |
| 13 | P2 | Two more consumers of the matrix | Revised in `9f911dfd3`: the solver test and the manual example move first |
| 14 | P2 | The residual-evidence campaign has no replacement | Revised in `9f911dfd3`: it stays until Phase 2; decision 5 |
| 15 | P2 | The example fails its own claim preflight | Revised in `9f911dfd3`: each system states its version |

## 15. `perf/clingo6-lessons/wp-01-corpus-graphs`

- Factors the graph programs over shared graphs, adds a readable vertex
  cover, and rewrites the three supplied programs (corpus items 1 and 2).
- Head reviewed: `7d5c76f9d85051958c5efaebef43b7d69485bd2c`.
- Verdict: the registry check and bundle loading pass; one new instance does
  not complete under the oracle gate, and the poker model admits impossible
  deals.
- Re-reviewed once, as finding 1 is must-fix.

| # | Sev. | Finding | Disposition |
| --- | --- | --- | --- |
| 1 | P1 | The 90-vertex cover is undecided under the oracle gate's limit | Fixed in `aa23f194a`: the instance and its graph leave; the ground program states that case |
| 2 | P2 | Two poker players can hold the same card | Fixed in `aa23f194a`: one deck: a constraint; two royal flushes give 12 deals |
| 3 | P2 | The retired ids lost the reasons for their retirement | Fixed in `aa23f194a`: the first reasons restored, links kept |
| 4 | P2 | The reachability witnesses are not in the old bench's manifest | Fixed in `aa23f194a`: copied from the headers; seal refreshed |
| 5 | P2 | The Mastermind count does not pin the guess's order | Fixed in `aa23f194a`: a witness code that another order refuses |
| 6 | P3 | The migration note still says the rewrites are pending | Fixed in `aa23f194a`: it names the three replacements |

Re-review of `20ad1106a`; its findings are fixed and not reviewed again.

| # | Sev. | Finding | Disposition |
| --- | --- | --- | --- |
| 1 | P2 | A graph instance passes with the other graph | Fixed in `7a9beecd7`: cautious claims that the other graph refuses, where one exists; the 1k answers of three problems are a subset of the 10k ones, and say so |
| 2 | P2 | No contract detects the loss of the single-deck rule | Fixed in `7a9beecd7`: a two-player instance, 12 deals |
| 3 | P2 | One Mastermind witness does not pin the guess's order | Fixed in `7a9beecd7`: five witnesses; every other order refuses one |

## 16. `perf/clingo6-lessons/wp-01-corpus-linden`

- Takes linden's corpus: 266 cases over 41 problems, with their encodings
  and shared inputs.
- Head reviewed: `a2e7f93ef7d8299cd938f9748186ba714a9f6a52`.
- Verdict: the registry check passes under the corpus tool; the library's
  own check does not read every claim, one program is refused by zetesis,
  and three encodings are questioned.
- Re-reviewed once, as findings 1 and 2 are must-fix.

| # | Sev. | Finding | Disposition |
| --- | --- | --- | --- |
| 1 | P1 | The registry test no longer reads headers through the library's check | Answered: the owner confirmed that the corpus tool's check judges the headers; the library's `check` now states that its older reader does not read every claim. The older reader leaves with the old bench |
| 2 | P1 | zetesis refuses the perfect-number rule as unsafe | Not changed here, by the owner's word: the rule is safe, and admission is corrected on `wp-01-interval-guard` |
| 3 | P2 | A value and its negative in opposite parts are counted once | Fixed: each term of the sum carries its value; recorded as an edit |
| 4 | P2 | An instance cannot set the size of a shared family | Fixed: each size constant moves into the instances that include the family (ruling 0018, rule 2); 22 families, 136 instances, each recorded as an edit |
| 5 | P2 | The cheapest Hamiltonian path reads `cost/3`, not the edge weight | Not changed: the Petersen instance includes the shared unweighted graph and states its own costs, so the costs stay a relation of this problem |
| 6 | P2 | Two vertices and one edge are accepted as a Hamiltonian cycle | Not changed: the reading of the two-vertex graph is the encoding's own; brought to the owner |

Re-review of `a8af0568146463c76a26bd0525177dbb81d5385e`; its findings are answered and not reviewed
again.

| # | Sev. | Finding | Disposition |
| --- | --- | --- | --- |
| 1 | P1 | The batch's perfect-number case needs the admission fix | Order of merging: `wp-01-interval-guard` is absorbed first, and the batch is run again after it |
| 2 | P2 | A skipped duplicate states two optimal claims that the corpus copy lacks | Deferred: `task-allocation/variant-03/03`'s `@brave optimal` and `@query optimal` claims join the corpus copy when the old bench's seals of that file go, as ruling 0018's note 3 does for the Einstein riddle. Of the 95 pairs, these two are the only ones where linden claims more |
| 3 | P2 | Six queens encodings exist as domain files and inside the standalone programs | Deferred: the standalone programs are sealed by the old bench and the `correctness` batch; they become instances of the domain files when those seals go |
| 4 | P2 | No instance tells the corrected partition sum from the first | Fixed: an instance with a value and its negative, two splits |
| 5 | P2 | The powers-of-two scale claim holds only while 2 to the n is representable | Fixed: the two headers state n from 1 to 30 |
| 6 | P3 | With no variable the sign-pattern input states no clause | Fixed: the header states n of 1 or more |

## 17. `perf/clingo6-lessons/wp-01-interval-guard`

- Admits an aggregate equality whose elements read its variable, when
  another body element binds the variable.
- Head reviewed: `c83a7b260f65afc848f37aa35a82b2924e192ede`.
- Verdict: the new tests pass and the example is answered; the new scan is
  not charged and looks a name up too early.
- No re-review: no finding is must-fix.

| # | Sev. | Finding | Disposition |
| --- | --- | --- | --- |
| 1 | P2 | The scan of the aggregate's elements is not charged to the work budget | Fixed: one unit of term work for each subterm visited, charged before it is read. No test isolates this charge from admission's other per-term charges |
| 2 | P2 | The name is looked up before the negation check, and twice | Fixed: the negation and function checks come first; one lookup serves both uses |
| 3 | P3 | The manual states the alias refusal as general, and it depends on the plan | Fixed: stated as a refusal the binding plan may give. The reviewer's example shows that the plan depends on the variables' names; listed for the owner |
| 4 | P3 | Both pool alternatives name the variable | Fixed: only the second alternative names it |

## 18. `perf/clingo6-lessons/wp-01-corpus-planning`

- Adds the planning suite: the blocks world and missionaries and cannibals
  in AL, plan verification for three domains, and the `planning` batch.
- Head reviewed: `b07f31474623073b839c01917857472d0f7c130d`.
- Verdict: the contracts pass, and the verification cases do not verify: a
  given plan could be completed or continued by the solver.
- Re-reviewed once, as finding 1 is must-fix.

| # | Sev. | Finding | Disposition |
| --- | --- | --- | --- |
| 1 | P1 | A given plan that lacks a move is completed by the planning module | Fixed: the plan is the input `plan(A,T)`; with a plan given, its actions occur and no others. A case for each domain gives a prefix that stops short |
| 2 | P2 | A given plan may go on after the goal is reached | Fixed: a given plan has no action at the horizon or once the goal holds; a case moves a block after the goal |
| 3 | P2 | The bank counts leave their range during grounding | Fixed: both laws bound the new count by `number/1` |
| 4 | P2 | The horizons are literal facts | Fixed: each instance sets its horizon with one `#const` |

Re-review of `d6c05e2a7f772e40079c0f99fa7295331cda68b9`; its findings are fixed and not reviewed again.

| # | Sev. | Finding | Disposition |
| --- | --- | --- | --- |
| 1 | P1 | A given plan may name an action outside the signature | Fixed: a given action must be an action of the domain; checked with the reviewer's example |
| 2 | P2 | A given plan may skip a step before the goal | Fixed: a given plan has an action at every step until the goal holds |
| 3 | P2 | A given action may have a time before the start, or a symbolic one | Fixed: its time and the next are both steps |
| 4 | P2 | The failing bridge plan is refused for being short, not for the torch | Fixed: the full plan with one crossing from the wrong end; without the torch law clingo accepts it |
| 5 | P2 | The failing missionaries plan is refused for being short, not for the loss | Fixed: a plan whose every crossing is possible and that leaves two outnumbered; without the law clingo accepts it |
| 6 | P3 | The reversal argument leaves out the lowest block | Fixed in both headers |

## 19. `perf/clingo6-lessons/wp-01-corpus-rulings`

- Carries out the owner's rulings of 2026-12-14 on the corpus: a batch of
  the cases that are not decided, and no tour over one edge used twice.
- Head reviewed: `e42157785162b789a3c0356f3df1d92cd3febcd8`.
- Verdict: the contracts pass; the new cases are in no batch, and the large
  batch claims more than its runs establish.
- Not re-reviewed: no finding is must-fix.

| # | Sev. | Finding | Disposition |
| --- | --- | --- | --- |
| 1 | P2 | The three two-vertex cases are in no batch | Fixed: the batch `comprehensive` lists every registered program, and a test holds it to the registry. 53 programs were in no batch before it |
| 2 | P2 | "None has a wrong answer" is more than an inconclusive run establishes | Fixed: the batch and the README say that each run stopped before a verdict |
| 3 | P3 | The linden batch's description still claims every program | Fixed |

A run of `comprehensive` passed 447 cases and left 12 inconclusive: the eight
of `large` and four that no batch ran before, which join it.

## 20. `perf/clingo6-lessons/wp-01-assignment-uses`

- First element of the quality pass: the reads of an aggregate assignment's
  outer slots. Its behaviour is pinned by tests, then each literal kind gets
  its own read. No function of the file has a CRAP score over 9, each of its
  44 mutation sites is killed, and it has no duplicate at 0.8.
- Head reviewed: `4c92b99728cfde46bea065c6e2fed6a57507ad1e`, before the branch was rebased on the
  integration branch.
- Verdict: behaviour is kept; the new dispatch gives up the compiler's
  check of exhaustiveness, and two tests do not detect what they claim.
- Not re-reviewed: no finding is must-fix. All three are counted as caught.

| # | Sev. | Finding | Disposition |
| --- | --- | --- | --- |
| 1 | P2 | The dispatch over literal kinds ends in a catch-all, and its helper in `unreachable!` | Fixed: every match over a compiled literal names each kind. A kind added for trial is refused by the compiler at all four matches |
| 2 | P2 | The fixture of the family charge leaves the assignment target out of the frame | Fixed: the frame holds the target, as rule compilation builds it; the charge is unchanged at 12 units |
| 3 | P2 | The pooled-consequent test passes when only the first alternative is read | Fixed: the second alternative alone reads a slot; a scan of the first alternative only fails the test |

The total match of finding 1 added one mutation site, a positive atom that
reads a proposal value. Rule compilation builds no such literal, so a test
calls the classification directly and pins the refusal.

The `zetesis-meter-charge-changed` cue marks two functions, `inputs_where`
and `pattern_atom_uses`. Both hold charges that the file made before: the
first is the count, storage charge and collection that the continuation and
family summaries each wrote out, and the second is the node charge of a
structural pattern, moved out of the literal dispatch. Tests pin the amounts
of both. The same cue on `aggregate_reads`, from the branch of section 17,
is answered by that section's finding 1: the charge is new and intended.

## 21. `perf/clingo6-lessons/wp-01-corpus-panel`

- Closes the corpus's list: a family that is not tight, with a tight control;
  graceful graphs and a disjunctive colouring in the graph form; the batch
  `panel` at measured sizes; and a proposal for rule 10 of ruling 0018.
- Head reviewed: `d2d9ab8f212dfd2a9d50c67cca28bec97157944d`.
- Verdict: the registry and the new contracts pass; the checks miss a wrong
  encoding on a loop, a batch membership that depends on the worker count, and
  wrong counts in the proposal.
- Not re-reviewed: no finding is must-fix. All nine are counted as caught.

| # | Sev. | Finding | Disposition |
| --- | --- | --- | --- |
| 1 | P2 | `large` was classified from runs at 14 and at 4 worker threads; the runner's default is one | Fixed: membership is decided by the runner at one worker thread, and the batch and the README say so. A run of every program at one thread left 21 without a verdict; four of them join `large` |
| 2 | P2 | The graceful-labelling encoding accepts a vertex joined to itself | Fixed: a constraint refuses a loop; a case with one vertex and one loop is unsatisfiable |
| 3 | P2 | The proposal counts measurement rows as occurrences | Fixed: 419 positions, each measured four times |
| 4 | P2 | The coverage table has wrong counts | Fixed: 21 panels; 149 of 365 names known by the exact rule the note now states |
| 5 | P2 | The oracle gate skips an excluded program entirely | Fixed: each is run, and passes only if every claim passes or is cut at the time limit. 12 pigeons with 12 holes fails the gate |
| 6 | P2 | No satisfiable case reads the shared rectangle | Fixed: the 2 by 3 rectangle, with its two tours stated |
| 7 | P2 | The triangle cases do not pin their shown answers | Fixed: both state every answer set |
| 8 | P3 | The tag `v0.9.0` is not a fallback for every unmatched name | Fixed: 8 of the 216 names end a path of the tag; the note says that the others were never in the repository |
| 9 | P3 | Two new Tseitin cases reuse scenario number 05 | Fixed: renumbered 06 and 07 before any report named them |

## 22. `perf/clingo6-lessons/wp-01-binding-plan` (not merged)

- Second element of the quality pass: the binding plan's dependence on the
  names of variables. The branch is held and is not part of the integration
  branch; its reviews are logged here so that the tally is complete.
- First review, of `c81a9d9c7`: 1 must-fix, 2 P2, 2 P3. The patch admitted the
  four reported forms and refused two programs that 0.9.0 answers.
- Re-review, of `1b1db147e`: 2 must-fix, 2 P2. Three more programs follow the
  names of variables or the order of a tuple, and a scan of rival aggregates
  is quadratic.
- Disposition of all nine: open. Two rounds of fixes failed the same check,
  so no third was started. The choice of the literal that binds a variable is
  visible only because a head is evaluated for a value that a decided
  aggregate guard excludes (proposed ruling 0019, rule 3). That is to be fixed
  first; the binding plan then needs only that its choice makes no cycle.
- The nine findings are counted as caught.

Review counts for this branch: 271 caught, 3 slipped so far.


## 23. `perf/clingo6-lessons/wp-01-corpus-rule-10`

- Rule 10 of ruling 0018 as ruled, and `zetesis-corpus check` holding the
  batch `comprehensive` to the live ids.
- One review, of `2262d197e`: 3 P2, 2 P3. No must-fix, so no re-review.
- P2, the ruling's consequences still asked for historical panel positions
  and for an owner's exception: fixed; they now state rule 10.
- P2, rule 5 still named an `unqualified` status that rule 10 removes:
  fixed.
- P2, rule 10 asks a run to name its commit and the report of
  `zetesis-corpus test --json` names none: recorded as implementation note 4
  of the ruling; the field comes with the bench's build record.
- P3, the refusal said "it lists every live id" of a batch that does not:
  fixed to "it must list every live id".
- P3, the test of the ten named ids accepted a wrong list and a wrong count:
  fixed; it compares the whole line.
- The five findings are counted as caught.

Review counts for this branch: 276 caught, 3 slipped so far.


## 24. `perf/clingo6-lessons/wp-02-work-not-clock`

- The small leaf's learned search and its root probe no longer read the
  clock, so at one worker thread the regions a walk visits no longer depend
  on machine speed or load.
- One review, of `fc727e10b`: 2 P2, 2 P3. No must-fix, so no re-review.
- P2, a search that stopped for an idle peer counted as spent, so a root
  probe could follow it instead of sharing work: fixed; the search's outcome
  tells a yield from a spent allowance, only a spent search can be followed
  by a probe, and `SmallStatistics::yielded` counts the yield.
- P2, `docs/0.10.0/api-changes.md` records neither the acceptance nor the
  migration for the removed `SmallPolicy::amortize` and
  `SmallStatistics::deferred` (ruling 0016): fixed; the owner accepted the
  removal and the record states it with the migration.
- P3, the test of the adapted size gave it a region that narrowing never
  sends to the learned search: fixed; a test through the public narrowing
  refutes an admitted region, sees a wider one read, and fails when the
  verdict is not applied.
- P3, the changelog promised a root probe after each spent search: fixed; it
  states that elapsed time no longer holds back an otherwise eligible probe,
  and names what still does.
- The four findings are counted as caught.

Review counts for this branch: 280 caught, 3 slipped so far.

## 25. `perf/clingo6-lessons/proofs-01-readers-path`

- A comparison of the proof records of two commits that refuses a lost
  theorem, and a page that gives the proof library one order of reading.
- One review, of `b490af7fb`: 1 must-fix, 7 P2.
- P1, two earlier theorems could resolve to one later theorem and both count
  as kept: fixed in `34ea84dac`; the resolution is one to one, and a renamed
  theorem whose later name another earlier theorem has or reaches is a named
  loss.
- P2, a theorem name repeated in an axiom audit was collapsed to its last
  entry: fixed in `14dc42d2e`; a name repeated in the index or in the audit
  of either record is refused.
- P2, `scripts/proofs-preserved.sh` with an empty argument read the staging
  index, so a missing baseline could pass: fixed in `5d5750115`; the script
  resolves its argument once to a commit, and its paths are tested in a
  scratch repository.
- P2, a link without its opening bracket and a link inside inline code each
  placed a module in a chapter: fixed in `1ebfaeac9`; a module is placed by a
  complete link outside inline code.
- P2, for arbitrary constraints form 5 cited
  `ConstrainedPositive.stable_iff_frozen_least`, a theorem about one candidate
  and a positive presentation of its frozen reduct: fixed in `d3072f181`; the
  row cites `ConstrainedPositive.positive_stable_iff`, which states its claim
  for constraints `¬F` of any formulas `F`.
- P2, form 6 did not say that its theorem has no head that is a disjunction:
  fixed in `d3072f181`; the row gives the grammar of the theorem's producers.
- P2, form 9 did not say that its definitions are one layer over base atoms:
  fixed in `d3072f181`.
- P2, the chapter on the search said that a complete search establishes the
  world view: fixed in `d3072f181`; a complete walk establishes the members
  of its class, and the world view needs candidates that hold every answer
  set.
- With the fixes, every other row and chapter paragraph of the page was
  compared with the statements of its theorems; forms 4, 7 and 10 and the
  chapters on classes of programs, kept consequences, constructs, grounding
  and stored data were restated (`d3072f181`). The three modules that the
  page kept under "Not placed" form chapter 9, and a heading without a
  number takes no modules (`11a070f8f`).
- The eight findings are counted as caught.
- Re-review, of `03f734b41`, since the first had a must-fix: 1 must-fix,
  4 P2, 1 P3. The stop rule holds: no third review.
- P1, the test fixtures' git inherited the caller's `GIT_*` variables, so a
  test run from a hook could write into the caller's repository: fixed in
  `3fd49f484`; one helper clears them for every fixture command.
- P2, theorems renamed to one later name were each reported with a copy of
  the whole group: fixed in `bb36bd9fd`; the group is one loss, and the
  count is the number of its theorems.
- P2, an axiom list with an empty field, as `[propext,]`, was accepted:
  fixed in `f37cbbad5`; each field has the shape of a name.
- P2, `scripts/proofs-preserved.sh` wrote an earlier record to disk before
  its length was checked: fixed in `00365a119`; the script checks that the
  record is a file and admits its length through the tool's own limit
  before it extracts it.
- P2, a link inside a code span of two backticks placed a module: fixed in
  `065fc5714`; a run of backticks closes at a run of equal length, and a
  chapter line with a run it does not close is refused.
- P3, form 6 omitted a choice written `¬a ∨ a`: fixed in `8799fe727`.
- The Source column was checked against the cited papers; five cells now
  name the papers that cover what the first citation does not.
- The six findings are counted as caught.

Review counts for this branch: 294 caught, 3 slipped so far.

## 26. `perf/clingo6-lessons/wp-01-bench-model`

- Step 1 of the bench: `zetesis-bench measure FILE` runs a run file's
  systems over a corpus batch and writes one report.
- One review, of `7168d9a01`: 2 must-fix, 11 P2, 2 P3.
- P1, a zetesis document of exit 0 with a publication stop was read as
  complete, and on exit 3 a deadline code was read without the document's
  schema or status: fixed; `answers::native_json::stopped` checks a stopped
  run's whole outcome, `parse` refuses a publication stop, and the reader
  refuses either incoherent document. The matrix's footer check is private to
  the matrix, which step 5 removes, so it was not reused.
- P1, the schedule was collected, and its observations reserved, before the
  first check for cancellation: fixed; the plan makes each process as it is
  run, and a run whose number of processes is not a `usize` is refused.
- P2, an executable that changed during the run went unnoticed: fixed; each
  is sealed again when the run ends, and a change makes the system's
  measurements unavailable and the run not pass.
- P2, the executable that solved was not recorded apart from the one
  launched: partly fixed; each process records the one its zetesis document
  names, sealed once per system, or records it as unknown. Not fixed: the
  version is still asked of the launched executable; the design takes the
  version and the build record from the one that solved, and the build
  record is step 2's.
- P2, a case's directory could be read by other users: fixed; every
  directory a run makes has mode 0700.
- P2, cancellation waited for a version command to end: fixed; a version
  command runs under the run's flag, and a run cancelled then is refused
  with nothing measured and exits 1.
- P2, an executable was hashed whatever its kind and size: fixed; it is
  sealed by the validation crate's bounded read, a regular file of at most
  256 MiB, one ceiling for every caller.
- P2, a process that could not start was counted as run, and the run exited
  0: fixed; it is counted apart, and the run does not pass.
- P2, a publication deadline was lost behind a search interruption: fixed;
  the publication's stop ends the run and is read first.
- P2, the host's tests asserted the live machine's values: fixed; the
  probes' outputs are read without effects, and fixtures of known and
  missing outputs test the reading on every platform.
- P2, a path that is not UTF-8 failed only when the report was written:
  fixed; the seal before the run refuses an executable's, and the case paths
  come from the corpus index, which is JSON.
- P2, a run of three or more rounds was not labelled exploratory: fixed;
  every run is, since no contract is checked yet.
- P2, the summary scanned every observation for each cell: fixed; it groups
  the observations once.
- P3, the cancellation test set its flag on a timer: fixed; it waits, for
  at most 10 s, for the child's start signal.
- P3, the real-clingo test could not tell its two cases apart: fixed; the
  second is unsatisfiable only when its include is loaded.
- The fifteen findings are counted as caught.

### Re-review of `fc728a4d2`

- P2, a tie pass stopped after its strict search proved the optimum was
  refused as a contradiction: fixed in `773eb6277`; a proved optimum is
  read after an interrupted search, tested on the producer's documents.
- P2, the reader did not know the `prepared_objective` interruption: fixed
  in `773eb6277`. Not fixed: no shared table ties the reader's spellings to
  the producer's; the two crates share no type.
- P2, a version command could run another executable than the one sealed:
  fixed in `b79e58ccb`; it must resolve to the sealed file, of the same
  SHA-256, or the run is refused.
- P2, a system whose output named an executable that could not be sealed
  kept its measurements, and the run could pass: fixed in `61eef5163`; its
  measurements are unavailable and the run does not pass.
- P2, a FIFO held the seal open: fixed in `91318bbb7`; the seal opens it
  without waiting for a writer and refuses it by its kind.
- P2, a child reaped in its retry kept no exit, and cleanup failures were
  lost: fixed in `60dc3568b`; a child left pending has one more cleanup
  interval before it is observed, and the observation keeps its exit and
  each cleanup failure.
- P2, a host probe that could not be reaped was abandoned with its process
  id: fixed in `4a4022342`; the run is refused with the probe and its
  process id. A probe that is not found still leaves its field absent.
- P2, the host probes ignored cancellation: fixed in `4a4022342`; no probe
  starts once the flag is set, and the run ends as cancelled, exit 1.
- P2, a complete report could hold fewer observations than it planned and
  pass: fixed in `e781330ea`; `Report::new` refuses observations that do
  not fit the run's status and plan, a typed error.
- P2, the run file was read without a ceiling: fixed in `96f981d96`; the
  validation crate's bounded read, now public as `files::read`, reads it,
  a regular file of at most 1 MiB, and refuses more before it is parsed.
- P3, the JSON report was built for the summary alone: fixed in
  `8ddb2944b`; it is built for `--json` or `--report`. No honest test.
- P3, each case's files were found by a scan of the batch's files: fixed in
  `c452f1595`; they are looked up by path in the run's map.
- P3, the summary counted a round that could not start as run: fixed in
  `b8a35299d`; it counts started rounds and keeps the failed start among
  the verdicts.
- P3, the test of the most rounds overflowed `usize` on a 32-bit target:
  fixed in `4f6a4226b`; it plans one case. Not shown failing here, which
  has no 32-bit target.
- P3, an `os-release` value was read without its shell quoting: fixed in
  `d44f3acb4`; it is read as the shell word os-release(5) writes.
- The thirty findings of the two reviews are counted as caught. The stop
  rule holds: no third review.
- After the reviews, the portable check of the branch with the integration
  line failed: the check of ignored tests refuses an ignore under
  `cfg_attr`, which the first fix round had put on a test that macOS cannot
  set up. Fixed in `373c76110`; the test is compiled where the file system
  can make its path. The fix rounds had not run the maintenance crate's
  tests. Not a review finding, so the counts stand.

Review counts for this branch: 324 caught, 3 slipped so far.

## 27. `perf/clingo6-lessons/wp-04-used-allowance`

- The capture mode `Used` lent one attempt the tier's whole remaining work,
  so a walk made one or two attempts and refused every later capture. Each
  attempt now receives the whole allowance.
- One review, of `3a14923d7`: 1 P3. No must-fix, so no re-review.
- P3, the helper `with_used_conflict_cores` and the manual's page on
  sessions still said that selecting `Used` leaves the work allowance
  unchanged: fixed in `cc87bfffa`; both state the bound of a tier's
  captures in each mode.
- The finding is counted as caught.
- Two further defects of `Used` were reproduced and diagnosed, and are not
  fixed here: a fact too wide for a row is left without a reason, so a
  conflict that rests on it reads as a missing reason; and the replay may
  not grow the walker's node worklist, so a worker that narrows from copied
  knowledge refuses every capture. Both belong to the replay's design.

Review counts for this branch: 325 caught, 3 slipped so far.

## 28. `perf/clingo6-lessons/proofs-02-theory-words`

- The parts of a rule's body take the literature's names in the proof
  library: `positive`, `negative` and `doubleNegative` for the atoms without
  `not`, under `not` and under `not not`; the test that was `Gate` is
  `Remains`, and `GateCarrier` is `NegatesWithin`. Eight theorems are kept
  by rename.
- One review, of `aebb04620`: 2 P2. No must-fix, so no re-review.
- P2, the docstring of `Remains` said that a rule remains in the reduct
  exactly when the predicate holds, which is false of the reduct of
  Lifschitz, Tang and Turner (1999), where no rule is deleted: fixed in
  `38ed9fd50`; the text says which reduct is formed by deletion and what
  the predicate says of the other.
- P2, a guide page stated the test of a rule's negated atoms as a
  condition on the interpretation: fixed in `41c37b1d8`; it is a condition
  for that part of the rule to hold, and its failure makes the body false.
- The two findings are counted as caught.

Review counts for this branch: 327 caught, 3 slipped so far.

## 29. `perf/clingo6-lessons/wp-03-engage-by-work`

- A parallel region walk starts its workers once its coordinator's charged
  search work reaches a threshold of work per configured worker, in place of
  a delay of wall time, so where a walk engages depends on the program, the
  worker count and the threshold, not on the host's speed or load; a
  worker's subset query is published by work too. The coordinator's work is
  recorded (`coordinator_work`), and the JSON document is schema 4.
- One review, of `7992168c2`: 6 P2, 1 P3. No must-fix, so no re-review.
- P2, the coordinator's walker was not given the walk's designation for the
  size-specialized learned search and fell back to its thread's name, so the
  same walk charged other work before engaging on a thread named `main`:
  fixed in `2e51b5da0`; the coordinator's workspaces carry the walk's
  settings, as each worker's do, and `f95d47a3d` corrects the policy's
  account of which walker a walk designates.
- P2, the coordinator's recorded work omitted charges settled outside its
  steps, such as the delivery of what it learned and the permits a refused
  charge left in the ledger: fixed in `9f6917c11`; the record takes the
  ledger's settled work over the coordinator's part of each pull and over
  each delivery, never the caller's charges between pulls.
- P2, the JSON document kept schema 3 although its statistics replaced
  `engagement_delay_ns`: fixed in `d51501979`, with `c2ef7d30c` for a test
  that still expected 3 and `0d7f62326` for the reader's refusal tests; the
  document is schema 4, and zetesis-validation's native reader reads schemas
  1 to 4.
- P2, the design's protocol measured `w` workers at `--threads w`, although
  the solve command keeps one thread for the coordinating caller: fixed in
  `eb6a720d1`; a cell at `w` workers passes `--threads w+1` and uses a
  sample only when its record configures `w` workers.
- P2, the design classified a walk's reach by its terminal work, although a
  walk can end at or above its threshold without engaging: fixed in
  `7a745bcb1`; the class is read from the recorded engagement.
- P2, the record of the coordinator's work rate, on which the default
  threshold rests, could not be reproduced from the revision it named: fixed
  in `ee24d9568`, `940871380` and `f9d286c3b`; `scripts/engagement-rate.sh`
  repeats the calibration with a named build, per program and with the
  spread across programs, and the record said the value was provisional
  until a run on a quiet host.
- P3, the public documentation of `with_region_workers_engaging` bounded the
  completion time that engaging later adds: fixed in `6b4551c1c`; it states
  where the threshold is asked and leaves that cost to measurement.
- The seven findings are counted as caught.

Review counts for this branch: 334 caught, 3 slipped so far.

## 30. `perf/clingo6-lessons/wp-06-names-and-levels`

- Ruling 0020 is proposed and the table of names is added; documentation
  only. Section 29 belongs to the engagement branch, which is not merged.
- First review, of `40ae6a1d6`: 2 P1, 8 P2. All ten fixed in `f39952d2d`.
  - P1, *feasible* was defined on the fixed point, not on its closure;
    for `p. :- p.` the empty set would have been accepted.
  - P1, the approved sentence was made the specification of both
    searches; the inner one seeks counterexamples, not answer sets.
  - P2: false was not kept apart from strong negation; the closure's laws
    omitted the inconsistent result; an operator owed one law of three;
    the three-part body was claimed for every nested expression; two
    meanings of partial model were given one source; `filter` was called
    a set of atoms; a preference was marked decided; a proposed ruling
    was cited as permission to change a printed label.
- Second review, of `f39952d2d`, because the first had a P1: 10 P2, 1 P3.
  All fixed in the commit that adds this section.
  - P2: the binder fault also holds for a quotient (reproduced); the
    Lean `Region` admits bounds that no partial interpretation denotes,
    so its change is one of shape; the two guarantees of a partial model
    do not imply each other; a restricted fixed point is defined by
    `Γ(z) ∩ S = z`; the closure's laws hold for a fixed family of
    operators; the law for `assign` admitted the identity; the law for
    the least fixed point stated existence only; the binder's reference
    schedule needs a domain for each generated slot; the rule forms were
    marked decided as one row; the query type `Literal` admits `not p`.
  - P3, the Meaning line's credit lacked its colon.
- No third review. The 21 findings are counted as caught.

Review counts for this branch: 355 caught, 3 slipped so far.

## 31. `perf/clingo6-lessons/wp-09-elenctic-floor`

- `validation/elenctic-version` is a floor: the oracle gate and the
  contract test admit that release and each later release of the same
  major version, and refuse a later major version and text that is not a
  release.
- One review, of `40f3a8d46`: 1 P2 and 1 P3. No must-fix, so no re-review.
- P2, a successful oracle run recorded clingo's report only, so with a
  floor the run no longer said which elenctic judged the contracts: fixed
  in `21ba6fe37`; the run directory holds elenctic's report.
- P3, the gate refused a floor file with a blank after the release and
  the contract test admitted it: fixed in `cb4e80cbf`; both readers take
  one release followed by at most one newline, and both are tested on the
  same nine texts.
- The two findings are counted as caught.

Review counts for this branch: 357 caught, 3 slipped so far.

## 32. `perf/clingo6-lessons/wp-07-remove-counted-visit`

- The region walk loses its counted visit: `Counting`, `Step::Counted`,
  `Visit::Counted` and `RegionStatistics::counted` are removed. Its last
  solver caller was the closure route, removed in 0.7.0; every walk since
  has split every open region.
- One review, of `bafa50bbe`: 1 P3. No must-fix, so no re-review.
- P3, the migration note and the walk's module text promised leaves in
  counter order without saying that a narrowing which defers a region
  changes the order: fixed in `1a2d97484`.
- The finding is counted as caught.

Review counts for this branch: 358 caught, 3 slipped so far.

## 33. `perf/clingo6-lessons/wp-08-glossary`

- The manual gains a glossary: each term of answer set programming that
  the manual, the code and the proof library use, with the source in which
  its sense was read, and the project's own terms marked.
- One review, of `7fefbbad9`: 8 P2 and 2 P3. No must-fix, so no re-review.
- All ten fixed in `7aa04f859`.
  - P2, six statements were wider than what is proved or defined: the
    determining-set result holds for rules with at most one head atom; a
    feasible set is tested against the constraints of the reduct; the
    reduct of 1988 acts on ground instances; an inconsistent closure
    includes a constraint forced true; the definition of 1991 gives
    `p. -p.` an answer set that the solver does not return; inclusion of
    the well-founded model in a stable model needs one representation on
    both sides.
  - P2, `not not L` and `L` differ under replacement in a rule, not in
    truth value under one interpretation.
  - P2, three links pointed outside the published manual.
  - P3, tightness was given by its consequence and not by its condition;
    the Rust path of `Region` did not resolve.
- The ten findings are counted as caught.

Review counts for this branch: 368 caught, 3 slipped so far.

## 34. `perf/clingo6-lessons/wp-05-binder-range`

- A rule that binds variables by ranges and relates them by an arithmetic
  equality no longer derives instances outside a range: a slot that a test
  produces is kept within every domain declared for it. The fault is in
  0.9.0.
- First review, of `31c447e3f`: 1 P1, 2 P2, 1 P3.
  - P1, the generator of multiples accepted the least integer as a multiple
    of `-1` and the filter rejected it, so the order of two remainder tests
    decided the answer.
  - P2, the two schedules differ for a range bounded only by its own slot:
    the precondition is stated and pinned by a test (`06deedbaa`).
  - P2, a template with a statically empty domain was walked: it returns no
    rows at once (`b28b497b6`).
  - P3, a test could not detect a removed membership check: its facts now
    can (`588e561b3`).
- Second review, of `c316b8a36`, because the first found a P1: 1 P1, 3 P2.
  - P1, the fix of the first P1 sent such a rule to the join, where the
    side of a false equality decided between a refusal and an answer.
  - P2, the generating schedule lost duplicate rows of a fact column
    (`59bc97d16`); a lifted dependent range was charged twice
    (`42a4430be`); the generator tested every multiple again.
- Both P1 rested on one premise, that a remainder of the least integer by
  `-1` is refused. The clarification of ruling 0019 on 2026-12-19 removes
  it: that remainder is 0. The special cases and the decline to the join
  are removed (`150ce99b0`, `5de8499a0`, `4d8861fe7`, `0e227aaff`), closed
  terms take the same evaluator (`e36e27778`), and the proof library
  states the law (`b111275d2`). The third P2 of the second review went
  with the special case.
- No third review. The work after the second review was read by the
  integrator. The 8 findings are counted as caught.

## 35. The move to Rust 1.100.1

- Branch `perf/clingo6-lessons/wp-10-rust-floor`: the toolchain pin moves
  from 1.97.1 to 1.100.1 and the minimum from 1.97 to 1.100, with the
  findings the newer Clippy adds fixed in the code.
- One review, of `f411c1064`: 2 P2, 1 P3.
  - P2, the move reopens the forced inlining of the twelve closure
    kernels, as the contributor guide says, and the branch did not measure
    it again. The set is measured under 1.100.1 and recorded for the
    maintainers' decision (`adff1fb16`).
  - P2, the rerun recipe for the current checkout named the old toolchain
    (`64a2084ae`).
  - P3, the changelog did not record the raised minimum (`64a2084ae`).
- No second review: no finding was a P1. The 3 findings are counted as
  caught.

## 36. A floor for cargo-llvm-cov

- Branch `perf/clingo6-lessons/wp-11-coverage-floor`: the coverage gate
  admits cargo-llvm-cov by a floor, as the oracle gate admits elenctic,
  and both read their floor by one library rule.
- One review, of `8c63f862d`: 1 P2, 1 P3.
  - P2, the gate trimmed the version banner, so it admitted a banner with
    white space around it that the exact check had refused. It now removes
    only the newline that ends the banner (`bfa146d47`).
  - P3, the floor file was read without a bound of its grammar, the parse
    collected every number of a malformed file, and a refusal showed the
    whole file. The read stops one byte past the longest floor file and
    the parse at a fourth number (`b169ce764`, `5a900107d`).
- No second review: no finding was a P1. The 2 findings are counted as
  caught.
- Open: the oracle gate's shell reads `validation/elenctic-version` whole
  and shows it whole in a refusal.

## 37. Term order in the columnar join

- Branch `perf/clingo6-lessons/wp-12-join-order`: support completion's
  columnar join decides `<`, `<=`, `>` and `>=` in term order, where it
  used storage order.
- One review, of `d6912a546`: no finding.
- The defect is in code of 2026-11-20, older than this log, so it is
  not counted as a slip. A census of the concepts that zetesis and
  themelios both hold found it.

## 38. Duplication in zetesis-core

- Branch `perf/clingo6-lessons/wp-14-core-duplication`: an assignment
  slot is read in one place, a store failure is translated in one
  place, and a term key is named from its reader in one place. No
  behaviour, failure value, work charge or public item changes.
- An extra reading of `8a03b0f08`, before the review: 9 P3. Four were
  fixed: tests of the slot reads beyond a frame of three slots
  (`871fa5a98`), comments of the new helpers (`4ec907ebd`) and two
  names (`2ac1d427c`, `e81989686`). The other five were remarks on code
  that the branch does not change.
- One review, of `e81989686`: no P1, no P2, 4 P3.
  - P3, `owner_failure` and `catalog_failure` took words that name other
    things in `zetesis_core::relation`. They are `in_owner_numbers` and
    `in_store_numbers` (`bdbd8d189`).
  - P3, the comments of the three translations gave two tests, and only
    one decides. Each now gives that one: whether the step can refuse
    bytes under the owner's ceiling (`bdbd8d189`).
  - P3, the precondition of `TermKey::new` named the issuing store and so
    excluded a writer over a closed catalog. It names the vocabulary
    (`e6074926b`).
  - P3, the message of `8a03b0f08` calls two lookups admissions. Not
    changed: the commit stays as it is.
- No second review: no finding was a P1. The 13 findings are counted as
  caught.
- Open, in code that the branch does not change: near the byte limit
  `finish_facts_with` states a refused trim in store numbers, and can
  refuse a finish that fits the owner's limit. It has a failing test
  written down and goes on its own branch.

## 39. The search takes the names of record

- Branch `perf/clingo6-lessons/wp-13-partial-interpretation`: the decided
  names of `names.md` for the search (`PartialInterpretation`, `Search`,
  `Candidate`, `Pending`, `choose`, `RefinementOperator`, `Family`), the
  Lean module `Zetesis.PartialInterpretation` with its bridge to
  `Region`, and one simplification of 43 assignments.
- One review, of `ea39a4ff1`: no P1, 2 P2, 15 P3. No finding is in code.
  - P2, `proofs/README.md` said that the Lean uses the implementation's
    names and listed retired ones (`f73780e33`).
  - P2, a Lean comment and a row of the manual named `Entry`, which no
    longer exists (`f73780e33`, `12f16fa9f`).
  - P3, ten fixed: retired words in the prose of `Algebra.lean`, in the
    guide, in the correspondence page, in the crate and module comments
    and in one test name; the CHANGELOG gave paths that no release had;
    `api-changes.md` named one `Debug` output where each renamed type
    changes; two senses of "literals" in one comment; one comment that
    did not tell two roles apart (`f73780e33`, `12f16fa9f`, `bffbbd400`,
    `0827e0da4`).
  - P3, two recorded in `names.md` with the branch that takes each: Lean
    names that say "countermodel", and a private `Candidate` of
    themelios that need not be total (`8718d02d0`).
  - P3, three not changed: a vocabulary row that names fields that do
    not exist (fault 4 of `names.md`, for its own branch); a commit that
    records a direction on fixes in this branch; two senses of
    "counterexample" in the Lean.
- No second review: no finding was a P1. The 17 findings are counted as
  caught.
- Open: the Lean laws owed for `assign`, for `choose` across the bridge
  and for a total partial interpretation; `names.md` says where they go.
  Retired words remain in the prose of other Lean modules and of the
  correspondence page.

## 40. A fact block's finish is bounded by its own limit

- Branch `perf/clingo6-lessons/wp-15-trim-bytes`: the defect that
  section 38 left open. `finish_facts_with` trimmed its buffers under
  the byte ceiling that the last import left, so it could refuse a
  finish that fits the owner's limit, and it stated the refusal in store
  numbers. The fault is in 0.9.0. It was a wrong refusal, never a wrong
  answer.
- First review, of `50a3b0fed`: 1 P1, 3 P2, 4 P3.
  - P1, the CHANGELOG named a command-line flag that no binary has. It
    names `FormulaLimits::max_support_bytes` (`0bba66222`).
  - P2, the finish did not enter the owner's peak. The trim runs through
    the import's route, and a test gives the least limit that admits it
    (`4cb4b9829`).
  - P2, a refused shrink of a store buffer had already started. The old
    and the new capacity are admitted first (`ded832ab2`).
  - P2, the shrink of the discovery positions had no admission and no
    record. It has both, and an owner over its limit shrinks nothing
    (`4e583398a`).
  - P3, three fixed: what the CHANGELOG entry states (`0bba66222`,
    `0891a89eb`, `034998cee`), the asserted permits and peak
    (`03e465ff0`, `4cb4b9829`) and the names of the test's sizes
    (`03e465ff0`).
  - P3, a test in which the finish is the first step over the support
    limit of a program. Not written: in twelve programs, at every limit
    of a dense scan, the 0.9.0 code and the branch give the same
    outcome, so no program measured reaches it. The CHANGELOG claims it
    of the core's interface only, where the tests fail on the old code
    (`229917ea4`).
- Second review, of `034998cee`, because one finding was a P1: no P1,
  no P2, 6 P3.
  - P3, `budget::trim_rows` counted a buffer twice when its capacity was
    within the target. It only checks then, and its precondition is
    stated (`dfda024f3`).
  - P3, `shrink` recorded one number and admitted another. It admits the
    capacity that it records (`f831620a6`).
  - P3, the refusal of an owner beyond its limit with nothing to give
    back had no test that fails on the old code. It has one
    (`5ccce87ba`).
  - P3, three comments of the tests were inexact (`a4b0fe813`), and one
    binding had the name of another thing (`1a30764a8`).
  - P3, not changed: the finish of the support in `zetesis-themelios`
    shrinks its pending rows with no admission and no record, so the
    support peak can be below the least limit that admits a run. It is
    older than the branch and goes on its own.
- No third review. The 14 findings are counted as caught.
- No answer, verdict, work receipt or support peak of the 94 programs of
  the `correctness` batch differs from the integration branch.
- Open: below the least limit, a refusal can state a need that is up to
  256 bytes above the least. The 0.9.0 code does the same.

## 41. The well-founded operator as a specification

- Branch `perf/clingo6-lessons/wp-17-well-founded`: the well-founded
  operator of a program stated in Lean, its model, the alternating
  fixpoint and the operator of the possibly founded atoms, with
  examples. Lean and prose only; no Rust.
- First review, of `8a73e5e18`, by reading: the theorems hold under the
  hypotheses they state; no `sorry`, no new axiom. 5 P1, 2 P2, 2 P3,
  all in prose that claimed more than a theorem proves.
  - P1, the alternating fixpoint was said to give a least fixed point of
    the squared operator for every program. With double negation it need
    not: the claim is under its hypothesis, and an example of three
    rules proves the failure (`0f6c7ebc5`).
  - P1, extensivity was given to `W`. It is the narrowing's
    (`209f909af`).
  - P1, a total fixed point was said to model the reduct. It leaves at
    most one answer set; the constraints decide whether there is one
    (`7d5d0d24e`, `ade6e4d03`).
  - P1, `MayRemain` was described as exact. It is an upper bound
    (`875c46135`).
  - P1, the docstring of `reached_consistent` was wider than its
    statement.
  - P2, the saturation premise ranges over every region, consistent or
    not, and the text did not say so. P2, "reaches" where the law says
    "lies inside".
  - P3, "no finiteness is assumed" (`100dc7cc6`). P3, the examples
    covered less than the guide claimed; six examples were added.
  - All nine fixed by `bac53bb42`, with 17 example theorems that prove
    the counterexamples.
- Second review, of `8a73e5e18..bac53bb42`, because findings were P1:
  eight of nine settled; no unsound proof; the records agree. 2 P1,
  3 P2, 1 P3, all sentences beside the examples.
  - P1, two summaries dropped the hypothesis that the region admits the
    atom (`22ff80ae6`).
  - P2, the three-cycle summary gave three of four interpretations
    (`8f266439d`). P2, a closure docstring left the class of rules
    implicit (`a1603d4cd`). P2, a headline about one program read as a
    claim about every program with `not not` (`39434c827`).
  - P3, "without its premise" of a definition that has none
    (`444f44bd4`).
- No third review. Found in the last reading and fixed: two headlines
  that read wider than their statements (`4dff3f1f7`, `177e8bf44`).
  The 15 findings of the two reviews are counted as caught.
- No theorem of the base was renamed, weakened or deleted: 2,553 kept.
  The branch adds 122 theorems.
- Open: the saturation lemma that `containment` assumes; the citations
  of the papers were not checked against the papers.

## 42. Small items: dependency tables, a survey cell, the semgrep inventory

- Branch `perf/clingo6-lessons/wp-19-small-items`. The 41 warnings of
  an unused workspace dependency that `cargo test` prints name no unused
  entry: the compile-fail harness copies the root table into the project
  it generates. Nothing was removed for them; the contributor guide says
  so, and the matter is revisited before the release. Found on the way:
  one unused dev-dependency, two entries in the wrong table, a table
  cell read as an HTML tag, and a semgrep inventory that lost findings
  under load because a rule is stopped on a file after five seconds.
- One review, of `fdeead05e`, by reading: no P1, 1 P2, 2 P3.
  - P2, older than the branch: the inventory returned the status of its
    last stage, so a failure before it gave an empty inventory and
    status 0. Each stage is checked now (`00593d58e`).
  - P3, the comment on the removed time limit did not state its cost
    (`10398513b`).
  - P3, not changed: two commit messages say slightly more than their
    diffs (`fdeead05e`, `6c6b31299`: one doc comment of the library
    names `clap`).
- No second review: no finding was a P1. The 3 findings are counted as
  caught.
- Open: the 41 harness warnings, before the release of 0.10.0.

Review counts for this branch: 443 caught, 3 slipped so far.

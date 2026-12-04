# 0012 The 0.10.0 cleanup and optimization pass

**Status:** Accepted. Gregory gave the direction (11:00 to 11:02 AM), queued the M0 question and its two caveats
(11:27 AM), and decided the API rule and the build-size rule by card (11:32 AM) on 2026-12-04. Removals from the
public API are deprecated in 0.9.x and removed in 0.10.0; build size is reported per pull request. At 11:38 AM he decided that zetesis
joins themelios's shared engine test as a 0.10.0 acceptance test (Ruling 11).

**Date:** 2026-12-04

## Decision

Card: none (typed)
Asked: none (typed)
Picked, 11:00 AM America/Chicago: "when it comes to our zetesis work, as we move towards version 0.10.0, we should also do a systematic cleanup, dedup effort etc. and use ub-mode crap tools etc. to kind of "Marie Kondo" and streamline the codebase to make it an exemplary and lean system. This can also in principle apply to the themelios work and I would like to complete the themelios-solve clingo and clingcon integration."
Meaning: operationalization by Zetesis Architect: zetesis gets a systematic pass for 0.10.0 that removes dead code, duplicate mechanisms and needless complexity, guided by the ub-mode CRAP tooling. themelios gets its own pass and its clingo and clingcon work under themelios rulings 0002 and 0003; this ruling covers zetesis only.

Card: none (typed)
Asked: none (typed)
Picked, 11:01 AM America/Chicago: "zetesis has in particular gone through a signifcant amount of code churn and work, and while themelios has been stagnant, i suspect there's a lot of room for not only simplification but optimization as well"
Meaning: operationalization by Zetesis Architect: the pass has two goals, simplification and optimization, and zetesis gets the closer attention. Both are measured before they are claimed.

Card: none (typed)
Asked: none (typed)
Picked, 11:02 AM America/Chicago: "the agents given that they run on linux can have access to not only samply but also valgrind and all manner of other tools to aid in this"
Meaning: operationalization by Zetesis Architect: the Linux tools of Ruling 6 are admitted, as investigation tools and, where deterministic, as gates. macOS stays a first-class gate host.

Card: none (typed)
Asked: none (typed)
Picked, 11:27 AM America/Chicago: "you can queue that open question/two caveats for zetesis"
Meaning: operationalization by Zetesis Architect: the open question is why zetesis 0.9.0 is 13 to 22 times slower than clingo 6.0.0 on two grounding-heavy programs in Skunkworks' unverified measurement, and what to change. It becomes the named goal of Ruling 9, with attribution before any lever. The two caveats (the binary was not the release binary; `php-11` at 0.006 s is unexplained) are queued after the attribution step, by Ruling 10. Nothing here touches 0.9.0.

Card: "How far may the zetesis 0.10.0 cleanup cut the public API?", 2026-12-04 11:32 AM America/Chicago
Asked: How far may the zetesis 0.10.0 cleanup cut the public API? Options: "Deprecate in 0.9.x, remove in 0.10.0
(recommended)" / "Internal only" / "Remove without deprecation"
Picked: "Deprecate in 0.9.x, remove in 0.10.0 (recommended)"
Meaning: operationalization by Zetesis Architect: the cleanup may remove or rename public items, but only in 0.10.0, and only after a 0.9.x release has shipped each item's deprecation naming its replacement and removal version, as 0008 Rulings 4 and 5 require (Ruling 5). Nothing is removed without a deprecation first.
Card: "What build-size limit should the zetesis cleanup hold?", 2026-12-04 11:32 AM America/Chicago
Asked: What build-size limit should the zetesis cleanup hold? Options: "Report per PR, justify growth over 10%
(recommended)" / "A fixed cap on target/" / "Report only"
Picked: "Report per PR, justify growth over 10% (recommended)"
Meaning: operationalization by Zetesis Architect: there is no fixed cap. Each pull request reports `target/` size after `scripts/check.sh full` against the survey's figure on the same host, and growth over 10 percent needs a written reason that Crucible accepts (Ruling 8).
Card: "Should the shared clingo/clingcon test include zetesis?", 2026-12-04 11:38 AM America/Chicago
Asked: Should the shared clingo/clingcon test include zetesis? Options: "Yes, as a 0.10.0 acceptance test
(recommended)" / "Yes, and 0003 isn't complete without it" / "No; the engine-free stub is enough"
Picked: "Yes, as a 0.10.0 acceptance test (recommended)"
Meaning: operationalization by Zetesis Architect: the shared test of themelios ruling 0003, row C15, stays clingo, clingcon and an engine-free stub. The same program through zetesis is an acceptance test of zetesis 0.10.0, once zetesis adopts the new themelios with a zetesis adapter (Ruling 11). It is 0.10.0 work and touches nothing in 0.9.x or `v0.9.0`.

## Context

**Size.** At `bb42bacc` the workspace has 22 crates and 687,421 lines of Rust, 532,395 of them under the
crates' `src/` (line counts include comments and documentation; 356 files are named `tests.rs`). Two crates
hold more than half the source:

| Crate | `src/` lines |
| --- | ---: |
| `zetesis-themelios` | 196,115 |
| `zetesis-ferraris` | 111,294 |
| `zetesis-core` | 48,803 |
| `zetesis-validation` | 35,624 |
| `zetesis-stable` | 34,295 |
| `zetesis-wgpu` | 27,503 |
| `zetesis-solve` | 23,153 |
| `zetesis-cli` | 16,438 |
| `zetesis-algebra` | 13,741 |
| the other 13 crates | 25,429 |

The lock file resolves 228 packages. `cargo machete` 0.9.1 finds no unused dependency.

**Public surface.** 3,852 lines open with a `pub` item across the crates' `src/`. For the four crates the
0.9.0 API diff covers ([0008](0008-preserve-0.9.0.md) Ruling 7) the counts are `zetesis` 18, `zetesis-solve`
247, `zetesis-cli` 120 and `zetesis-engine` 10 (`pub use` included). This is a proxy; the survey replaces it
with the rustdoc-JSON listing 0008 already requires.

**Complexity.** `crapper --no-coverage` (cyclomatic complexity only; no coverage profile was on the box)
reports 12,848 functions: 1,587 at complexity 10 or more, 420 at 20 or more, 100 at 30 or more. By crate,
functions at 10 or more: `zetesis-themelios` 700, `zetesis-ferraris` 352, `zetesis-validation` 136,
`zetesis-core` 94, `zetesis-cli` 59, `zetesis-wgpu` 50. The highest:

| Function | Complexity | Site |
| --- | ---: | --- |
| `execution_statistics` | 78 | `crates/zetesis-cli/src/output.rs:1134` |
| `GroundingWork::record` | 62 | `crates/zetesis-themelios/src/grounding_observer/profile.rs:528` |
| `region_statistics` | 58 | `crates/zetesis-cli/src/output.rs:995` |
| `summary` | 56 | `crates/zetesis-cli/src/output.rs:130` |
| `Builder::build` | 55 | `crates/zetesis-ferraris/src/support.rs:248` |
| `reason_code` | 54 | `crates/zetesis-cli/src/output.rs:334` |
| `search_statistics` | 54 | `crates/zetesis-cli/src/output.rs:845` |
| `Solver::node_lit` | 51 | `crates/zetesis-ferraris/src/regions/small.rs:3509` |
| `activity` | 51 | `crates/zetesis-themelios/src/formula_objective_dependencies/presence/flat.rs:281` |

Five of the nine are in one file, `zetesis-cli/src/output.rs`, the CLI's statistics view. A view that branches
78 ways is a sign that rendering and model are mixed, which [0010](0010-standing-bar.md) Ruling 4 forbids.
Complexity alone condemns nothing: a covered `match` over a closed enum may be the clearest form.

**Duplicate mechanisms found so far.**

- The clingo version is stated in five live places: `scripts/check.sh:108-109`, `CONTRIBUTING.md:373`,
  `docs/book/reference/validation.md:88`, `crates/zetesis-clingo-support/src/lib.rs:26` (`VERSION`) and
  `crates/zetesis-validation/src/performance/scalability.rs:104`. [0009](0009-performance-mandate.md)'s move to
  5.8.3 edits all five by hand. One source should feed the rest.
- `ResidualQuantiles` is defined twice, with the same three variants:
  `crates/zetesis-solve/src/residual_handovers/sampling.rs:15` (the model) and
  `crates/zetesis-validation/src/performance/matrix/residual_samples.rs:7` (a serde copy). `zetesis-validation`
  does not depend on `zetesis-solve`, so the copy may be a deliberate wire type; either way 0010 Ruling 4 asks
  for it to be argued.
- Four small support crates (`zetesis-reference-support`, `zetesis-test-support`, `zetesis-theory-support`,
  `zetesis-clingo-support`; 3,090 lines together) are candidates to check for overlap.
- `dryer crates` did not finish on zetesis within its 15-minute limit on the box (exit 124), so no
  duplicate-pair report exists yet. The survey runs it per crate (Ruling 3).

**Skunkworks' M0 measurements (unverified).** Skunkworks ran a release build of zetesis at the `v0.9.0` tag
(`7da81a06`) against clingo 6.0.0 at `d8a41fb1` on iron's five M0 instances: one thread, five alternating
rounds, all answers matching. The write-up is iron's `docs/architecture/zetesis-lessons.md` §Z7 and the rows are
`bench/out/zetesis-m0.json` (copies in `/workspace/iron-zetesis/files.tar.gz`; SHA-256 `ad9f36d0…` and
`a9cebf4e…` in its `MANIFEST.txt`). Median wall, as reported there:

| Instance | Shape | zetesis 0.9.0 | clingo 6.0.0 |
| --- | --- | ---: | ---: |
| `gj-1600` | one cartesian join, `#count` | 29.5 s (27.5 s grounding, 1893 MiB) | 1.35 s |
| `reach-4000` | positive recursion, `#count` | 7.3 s (6.2 s grounding) | 0.56 s |
| `php-11` | pigeonhole, unsatisfiable | 0.006 s | 12.4 s |
| `queens-12` | all 14,200 models | 0.95 s | 14.9 s |
| `opt-queens-12` | optimization, cost 78 | 1.77 s | 2.50 s |

These are Skunkworks' numbers, not zetesis facts, and nothing cites them until Ruling 10's re-run. Two
reasons. The binary's SHA-256 (`9e9036ce…`) is not the recorded 0.9.0 release binary (`706665ba…`), by the
write-up's own account. And on `php-11` zetesis reports zero decisions and zero candidates on 131 atoms; the
write-up says it did not audit the certificate that refuted the root. The write-up also records that on
`gj-1600` the JSON model view refuses the 2,560,000-atom model (`model JSON view refused: Bytes`), and that the
CLI's grounding counters leave relational grounding unmeasured (`crates/zetesis-cli/src/grounding_timing.rs:93`).

**The columnar hypothesis.** `docs/design/columnar-fact-relations.md` stores facts as column-major relation rows.
Stages 1 to 3a are implemented with their acceptance runs owed, and stage 4, the ground program's facts as a
fixed-true set, needs its own design (its Status table, lines 23-28). Skunkworks names it the likely lever for
`gj-1600` and `reach-4000`. Nobody has measured that.

**The instances.** The five are iron's own lab programs, 188 to 390 bytes each (`bench/instances/*.lp`, hashes
in `/workspace/iron-m0/MANIFEST.txt`). iron is MIT, copyright 2026 Gregory Gelfond, the same licence and holder
as zetesis ([0003](0003-license-mit.md); iron's `LICENSE`, and `zetesis-lessons.md` §Z1).

**Performance baseline.** [0009](0009-performance-mandate.md) set the milestones M1 to M7 against clingo over the
0.9.0 panels (`docs/book/reference/observations/cpu-0.9.0-release-cases.json`, 21 panels) and orders its work:
reproducible panels, then metrics and a fresh 5.8.3 baseline, then the `chain-N`, fixed-cost and planning
plans. criterion benches exist only in `zetesis-ferraris` (`crates/zetesis-ferraris/benches/`, six targets).

**Build size.** The `dev` profile already keeps only line tables (`Cargo.toml`, `[profile.dev]
debug = "line-tables-only"`); release uses fat LTO and one codegen unit. On the box, `target/` after the
maintenance tests alone is 796 MB. There is no recorded size for `scripts/check.sh full`.

## Ruling

### 1. Goal

0.10.0 ships a zetesis that is smaller and no slower: fewer duplicate mechanisms, less dead code, lower CRAP
scores in the hot spots, and the 0009 milestones advanced. Simplification and optimization are both goals; a
change claims one or the other and shows it.

### 2. Method

Forge loads the ub-mode skill and uses its CRAP tooling with coverage (`crapper` over the LCOV of the 0007
coverage report), its duplicate finder (`dryer`), `cargo machete` and `cargo udeps` for dependencies, and the
compiler's own dead-code lints, which the workspace already denies. Every duplicate mechanism that survives is
argued under 0010 Ruling 4 (single source of truth). Removing comes before adding: a pull request that adds an
abstraction first removes what it replaces.

### 3. Measure first

The first pull request changes no code. It commits an observation under `docs/book/reference/observations/`
with: the CRAP scores with coverage; the public API listing of the four 0008 crates and of every other crate;
the `dryer` report filtered to pairs of ten lines or more, each classified as mechanism, fixture or argued
parallel; `cargo udeps` output; `cargo llvm-lines` and `cargo bloat` for the `zetesis` binary; and `target/`
size after `scripts/check.sh full` on each host. Each number records the command that produced it, so Crucible
can reproduce it.

### 4. Nothing gets slower, every speedup is a number

Performance is measured against 0009: its panels, its metrics and its milestones, at one worker and many.

- A cleanup pull request shows no case slower beyond 0009's 5% band, and no new timeout, loss or memory
  growth beyond M7's 25%. Where 0009 action 2's metrics are not yet available, the pull request compares the
  affected panels before and after on one machine.
- A claimed speedup names what was measured, by which tool, on which host and toolchain, the run count, the
  spread, the before and the after, and why the change explains the difference (benchmark-checklist and
  explain-the-number discipline). A speedup within noise is not claimed.

### 5. 0.9.0 safety

- Removing or renaming a public item is breaking. It lands only in 0.10.0, after a 0.9.x release has shipped
  its deprecation naming the replacement and the removal version (0008 Rulings 4 and 5; Decision, 11:32 AM).
  No removal without a deprecation first, and no removal in 0.9.x.
- Cleanup that is internal or additive may land on `main` for 0.9.x only if the CPU corpus's `--all` output and
  the grounding receipts stay byte-identical at one and many workers (0008 Ruling 6) and the API diff of the
  four 0008 crates lists additions only (0008 Ruling 7).
- `release/0.9` is the hotfix line, cut from the last 0.9.x tag when a fix is needed. `v0.9.0` is never touched.

### 6. Tools

| Tool | Purpose | Gate or investigation | Platform |
| --- | --- | --- | --- |
| samply | Sampling CPU profiles of a corpus run | Investigation | macOS and Linux |
| Instruments | Time, allocations and counters on the owner's machine | Investigation | macOS |
| Valgrind callgrind | Exact instruction counts and call graphs | Investigation | Linux |
| Valgrind cachegrind | Cache and branch simulation per line | Investigation | Linux |
| Valgrind massif | Heap over time, peak attribution | Investigation | Linux |
| Valgrind DHAT | Allocation counts, lifetimes, short-lived churn | Investigation | Linux |
| Valgrind memcheck | Invalid reads and leaks, mainly in FFI and unsafe code | Investigation | Linux |
| `perf` | Hardware counters, `perf stat` and sampled profiles | Investigation | Linux |
| heaptrack | Allocation profiling with low overhead on long runs | Investigation | Linux |
| iai-callgrind (or its successor gungraun) | Instruction-count benches, deterministic | Gate | Linux |
| criterion | Wall-clock micro-benches with statistics | Gate where a bench guards a claimed speedup | macOS and Linux |
| `zetesis-bench compare` over the 0009 panels | Wall-clock and memory against clingo | Gate (0009) | macOS and Linux |
| `cargo llvm-lines` | Monomorphization bloat, compile time | Investigation | macOS and Linux |
| `cargo bloat` | Binary size by crate and function | Investigation | macOS and Linux |
| `cargo machete` | Unused dependencies, fast, no build | Gate | macOS and Linux |
| `cargo udeps` | Unused dependencies, exact, nightly | Investigation | macOS and Linux |
| `cargo semver-checks` | Semver breaks against `v0.9.0` | Gate on 0.9.x releases, with the 0008 rustdoc-JSON diff | macOS and Linux |
| `cargo llvm-cov` | Coverage and the floor of 0007 | Gate | macOS and Linux |
| AddressSanitizer, UndefinedBehaviorSanitizer | Memory and UB errors in unsafe and FFI code | Gate under 0004's `check.sh ub` once it lands (the mode is not in `scripts/check.sh` yet); investigation elsewhere | Linux (ASan also macOS) |
| Miri | UB in pure-Rust unsafe code | Gate under 0004's `check.sh ub` once it lands | macOS and Linux |

Rules for the table:

- Deterministic instruction-count gates may run on Linux only.
- Every wall-clock or memory gate, and the coverage gate of 0007, must also be green on macOS, which stays
  first-class. On macOS the investigation tools are samply and Instruments.
- [0000](0000-standing-rulings.md)'s local floor holds: local `scripts/check.sh` on macOS and Linux decides
  landing; hosted CI corroborates.
- A new gate enters `scripts/check.sh` in its own pull request with its runtime on each host.

### 7. Sequencing

Small verifiable pull requests, each one mechanism or one hot spot, in three phases:

1. **Dead code and duplication.** The clingo version to one source, which also carries 0009's 5.8.3 move;
   `ResidualQuantiles` argued or unified; the support crates checked for overlap; the `dryer` mechanisms. Each
   byte-identical by Ruling 5.
2. **CRAP hot spots**, highest score with coverage first, starting with `zetesis-cli/src/output.rs` (a view to
   be made a reader of the model, 0010 Ruling 4). A refactor that leaves the score no lower is not merged.
3. **Optimization against the panels.** These are 0009's plans (`chain-N`, fixed cost, planning) and any hot
   spot the survey ties to a 0009 loss cluster. There is no separate optimization track competing with 0009.

Interleaving: phase 1 runs alongside 0009 actions 1 and 2, which change infrastructure, not solver code.
Phase 2 starts once 0009 action 2's baseline exists, so a refactor in solver crates is measured against it.
Phase 3 is 0009 actions 3 to 5, plus Ruling 9's goal, whose attribution step and Ruling 10's caveats run in
phase 1 because they change no solver code. For [0011](0011-gpu-backends.md), this pass removes only dead code from
`zetesis-wgpu`: its host layer is to be replaced, so refactoring it would be wasted. 0011's new contract crate
is written under this ruling's discipline from its first pull request.

### 8. Build size

There is no fixed cap (Decision, 11:32 AM). Each pull request reports `target/` size after `scripts/check.sh full`
next to the survey's figure on the same host. Growth beyond 10 percent needs a written reason in the pull request,
which Crucible accepts or rejects. Scratch target directories for baseline and
candidate builds are removed when the run ends. Profile changes that shrink the build land with before and
after sizes and keep source lines in backtraces.

### 9. Named goal: grounding-heavy Horn and stratified programs

Close the gap Skunkworks reported on grounding-heavy Horn and stratified programs, `gj-1600` (about 22x) and
`reach-4000` (about 13x), once Ruling 10 confirms it.

- **Attribution first.** Before any lever is chosen, profile both programs at one worker and split the time into
  parsing and lowering, grounding joins, filters and emission, fact and atom storage, the `#count` aggregate,
  and solving, with samply and Instruments on macOS and callgrind, `perf` and DHAT on Linux. Where the CLI's
  counters leave a phase unmeasured (`relational_grounding=unmeasured`), add the counter first, additively. The
  result is an observation with the share of each phase and the tool that measured it.
- **Hypothesis, not decision.** Finishing columnar fact storage (stage acceptance runs, then a stage 4 design) is
  the hypothesis to test against the attribution. If the attribution puts the time elsewhere, the lever follows
  the attribution.
- **Gate metric.** 0009's speed ratio `S` (clingo time over zetesis time, median wall of the 0009 method) at one
  worker and at many, against 0009's primary reference, clingo 5.8.3, with clingo 6 reported separately on the
  identical-syntax subset and never mixed. Grounding time and peak memory are reported beside it. The goal is
  `S >= 1` on both programs and on a size sweep of each (`n` doubled at least three times), with memory within
  0009's M7 rule and outputs byte-identical. Progress short of `S >= 1` is reported as the measured `S`, not as
  closed.
- **Panels.** iron's licence lets zetesis vendor the five instances with their MIT notice and provenance (iron
  path and SHA-256). `gj-1600` and `reach-4000` join the 0009 panels now, with the size sweeps generated by a
  checked-in generator rather than stored. `queens-12` and `opt-queens-12` join as reference points. `php-11`
  joins only after Ruling 10's verification. The panel goes into the [0002](0002-corpus-consolidation.md) corpus
  with ids, like the other panels.
- The JSON model view's refusal on `gj-1600` is recorded as a separate finding for the 0009 harness and the CLI,
  not part of this goal.

### 10. Two caveats, queued after attribution

1. **Re-run from the tag.** The Skunkworks binary did not match the 0.9.0 release binary. Before any document
   cites these numbers, the five instances are re-run from a release build of `v0.9.0` (`7da81a06`) with its hash
   recorded, under the 0009 method against clingo 5.8.3 and clingo 6.0.0. Owner: Forge.
2. **Verify `php-11`.** 0.006 s against 12.4 s is unexplained: a class shortcut or an artifact. Zetesis Architect
   verifies it, read-only, on 0.9.0: which certificate or path refuted the root, whether the refutation is sound,
   and whether the same answer comes back on pigeonhole variants (`n` from 8 to 13, satisfiable and
   unsatisfiable). Until then it is not a win, and it is not cited.

Both are queued after the attribution step of Ruling 9 and run before any lever pull request. Neither
changes 0.9.0.

### 11. Acceptance: one program through themelios-solve on three engines

Once zetesis adopts the new themelios (a themelios pin bump that carries themelios 0003, a separate zetesis pull
request) and has a zetesis adapter behind themelios-solve's `Backend`, an acceptance test runs the same program
through `themelios-solve`'s `dyn Backend` on clingo, clingcon and zetesis, with no downcast and no crate-private
item, and the outputs agree across the shared corpus: the answer sets, the shown output, and the optimum where
the program has one, compared by canonical rendering. The corpus is the whole zetesis corpus (400+ programs, as
[0011](0011-gpu-backends.md) Ruling 8 states), restricted for clingcon to the programs it can evaluate, and
each exclusion is listed with its reason.

- The example it extends is row C15 of themelios ruling 0003 (`docs/rulings/0003-potassco-integration.md` in the
  themelios repository), which runs clingo, clingcon and the stub only. This test adds zetesis; it does not
  change C15 and C15 does not wait for it.
- It lands in 0.10.0. It changes no 0.9.x line, no `release/0.9` branch and not `v0.9.0`, and it is not a gate
  for any 0.9.x release. zetesis 0.9.0 keeps its themelios pin `4c163d0d`.
- Zetesis ruling 0006 makes the Cargo pin the source of truth; the pin bump that adopts 0003 is its own pull
  request, under 0008's rules for what a dependency change may break.

## Consequences

- 0.10.0 gains a recorded API listing, CRAP scores with coverage and a size figure, so the next pass starts from
  numbers.
- 0009's 5.8.3 move is done once, through one source, not five edits.
- Some hot spots stay, reviewed and recorded, so a later survey does not raise them again.
- Forge spends its first pull request measuring. Every later claim can be checked against it.

## 0.9.0 compatibility

Not breaking by itself. Ruling 5 keeps every 0.9.x change internal or additive with byte-identical outputs and
an additions-only API diff; removals wait for 0.10.0 after a deprecation in 0.9.x. `v0.9.0` and its release are
untouched, and `release/0.9` is the hotfix line.

## Implementation notes

Owners: Forge implements through cloud agents, Crucible reviews, Chief merges, and Gregory decides the open
items. The next action is Forge's survey pull request (Ruling 3).

1. **Survey.** Ruling 3's observation. *Accept:* every number reproducible from its recorded command.
2. **Phase 1.** One mechanism per pull request. *Accept:* `scripts/check.sh full` green on macOS and Linux;
   `--all` output and receipts byte-identical at t1 and tN; API diff additions-only; coverage not lower.
3. **Phase 2.** One function or file per pull request. *Accept:* as phase 1, plus a lower CRAP score.
4. **Phase 3.** Through 0009's plans and their accept criteria, plus Ruling 4's numbers.
5. **Ruling 9 and 10, in order.** The M0 panel and its generator; the attribution observation; the tag re-run
   (Forge); the `php-11` verification (Zetesis Architect, read-only); then the lever, one pull request per
   change, each reporting `S` on both programs and their sweeps. *Accept:* Ruling 9's gate metric.
6. **Shared-engine acceptance (Ruling 11).** After the pin bump that adopts themelios 0003 and a zetesis
   adapter, in 0.10.0. *Accept:* Ruling 11's test is green on macOS and Linux with the exclusions listed.
7. **Gates.** `cargo machete` and an instruction-count bench gate each enter `scripts/check.sh` in their own
   pull request, after the survey shows they run clean.

## Open items

None. The API rule and the build-size rule were decided on 2026-12-04 (Decision).

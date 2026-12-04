# 0001 One session API, one `WorldView`, one `Grounder`

**Status:** Accepted-deferred-to-0.10.0. The additive stage (A) is accepted for 0.9.x and lands first. The
breaking stage (B) waits for 0.10.0. Stage B is the only part that breaks anything; the section
"0.9.0 compatibility" says exactly what.

**Date:** 2026-12-04

## Decision

Card: "Zetesis public API and WorldView?", 2026-12-04 8:48 AM America/Chicago
Asked: Zetesis public API and WorldView? Options: "Session only, facade becomes adapter (recommended)" / "Keep both,
rename the facade's type" / "Facade only, folds behind it"
Picked: "Session only, facade becomes adapter (recommended)"
Meaning: recommendation he selected, prepared by Chief of Staff and Zetesis Architect: Session is the
only API; the themelios Backend becomes a thin adapter; there is one WorldView where an empty complete
family means Inconsistent; and there is one Grounder.

Card: none (typed)
Asked: none (typed)
Picked, 8:50 AM America/Chicago: "I want to make sure that we don't break the version 0.9.0 release in any way though"
Meaning: recorded in [0008](0008-preserve-0.9.0.md); do not break the 0.9.0 release.

Card: "Approve the two-stage plan (additive in 0.9.x, breaking in 0.10.0)?", 2026-12-04 9:14 AM America/Chicago
Asked: Approve the two-stage plan (additive in 0.9.x, breaking in 0.10.0)? Options: "Yes, two stages as proposed" /
"Keep it all additive for now; no 0.10.0 yet"
Picked: "Yes, two stages as proposed"
Meaning: recommendation he selected, prepared by Chief of Staff and Zetesis Architect: additive changes
in 0.9.x, breaking changes in 0.10.0, with `release/0.9` kept for hotfixes. This confirms the staging
already written in this ruling.

## Context

### What the survey found

zetesis presents two entry points, and the repository's own words call them separate
(`crates/zetesis/src/lib.rs:6–10`, `56–60`):

- **The native session API** in `zetesis-solve`: `PreparedInput`, `SessionBuilder`, `Session`, `AnswerSet`,
  `WorldView`, `WorldViewVerdict` and the world-view questions. It owns candidate coverage, residual
  completion, objectives, statistics and GPU execution.
- **The themelios backend** in `zetesis-engine`, re-exported by the `zetesis` facade: `Solver` implements
  `themelios_solve::contract::Backend` (`crates/zetesis-engine/src/backend.rs:33`, `72`).

Two corrections to the survey's framing matter for the plan:

1. **`Solver` is already an adapter over `Session`.** `backend.rs:13` and `run.rs:14` import
   `zetesis_solve::Session`; `Run` wraps one `Session` (`run.rs:25–32`). What is missing is not the layering but
   the *statement* of it and the removal of the duplicated vocabulary around it.
2. **The facade does not define a `WorldView`.** `zetesis::prelude::WorldView` is themelios's
   `themelios_query::WorldView<'a>` (pinned `4c163d0d`, `crates/themelios-query/src/lib.rs:220`), re-exported
   through the glob at `crates/zetesis/src/lib.rs:65`. It is a live, borrowed reading, nonempty by
   construction: an inconsistent program is `Determination::Inconsistent`, never an empty `WorldView`. zetesis
   cannot deprecate or edit that type. It can only choose what its own prelude exports.

### The duplicated vocabulary

| Concept | Items | Where |
| --- | --- | --- |
| Complete family of answer sets | `zetesis_solve::WorldView` (owned, may be empty; empty means inconsistent) | `crates/zetesis-solve/src/world_view.rs:204`; documented at `docs/book/rust/sessions.md:463–475` |
| | `themelios_query::WorldView<'a>` (live, borrowed, never empty), also `Snapshot` | `themelios-query` `lib.rs:220`, `306`; facade glob `crates/zetesis/src/lib.rs:65`; pinned by `crates/zetesis/tests/fixtures/consumer/tests/integration/prelude.rs:32` |
| Verdict of a question over the family | `WorldViewVerdict::{Decided, Complete, Inconsistent}` | `crates/zetesis-solve/src/world_view/fold.rs:38–57` |
| Grounding policy | `zetesis_solve::Grounder { Auto, Lazy, Eager }` (canonical, has `label()`) | `crates/zetesis-solve/src/policy.rs:79–101`; re-exported at `lib.rs:128` |
| | `zetesis_engine::Grounder { Auto, Eager, Lazy }`, mapped one-to-one by hand | `crates/zetesis-engine/src/config.rs:15–27`, `69–73`; facade re-export `crates/zetesis/src/lib.rs:37` |
| | `zetesis_bench::Grounder` (clap `ValueEnum`) | `crates/zetesis-bench/src/run.rs:81–89`, converted at `91–98` |
| | `zetesis_validation::selected::Grounder` (serde; **default `Eager`**, unlike the others' `Auto`) | `crates/zetesis-validation/src/selected.rs:76–97` |
| Resource and execution policy | `zetesis_engine::Config { grounder, workers, memory }` beside `zetesis_solve::SolveConfig` | `crates/zetesis-engine/src/config.rs:36–77`; `SolveConfig` re-exported at `crates/zetesis-solve/src/lib.rs:142` |

The CLI uses the canonical `Grounder` and `WorldView` and re-exports them (`crates/zetesis-cli/src/lib.rs:75–80`,
`options.rs:75`).

### Questions and objects, KR-first

The fundamental objects are those a logic programmer names. They already exist in the native API:

| Object | Meaning | Native type |
| --- | --- | --- |
| Program, in a prepared form | A program admitted for solving, owned by its preparer | `PreparedInput` (`session.rs:56`) with `PreparedProfile` (`33`) |
| Answer set | A checked interpretation, a member of the reduct's solutions | `AnswerSet` (`session.rs:277`; `SessionModel` is an alias, `308`) |
| World view | The **complete** family of the program's answer sets | `WorldView` (`world_view.rs:204`) |
| Verdict | What a question established: decided early, complete, or inconsistent | `WorldViewVerdict<V>` (`fold.rs:38`) |
| Session | One bounded, cancellable run over a prepared input | `Session`, `SessionBuilder` (`session.rs:584`, `324`) |

The questions are operations of the builder or session, each folding over answer sets as they arrive:

| Question | Operation | Reference |
| --- | --- | --- |
| Collect the complete family | `SessionBuilder::collect(limits)`, `WorldView::collect` | `session.rs:413`; `world_view.rs:236` |
| How many answer sets | `SessionBuilder::counting()` then read the outcome's complete count | `session.rs:347` |
| Is a literal in every answer set (known) | `known(&Atom)` | `fold.rs:213` |
| Is it in some answer set (possible) | `possible(&Atom)` | `fold.rs:231` |
| Cautious consequences | `cautious()` | `fold.rs:257` |
| Brave consequences | `brave()` | `fold.rs:279` |
| Three-valued answer to a literal | `answer(&Atom) -> QueryAnswer::{Yes, No, Unknown}` | `fold.rs:303` |

Semantics stay reduct-defined: a candidate is an answer set only by the reduct check, and an exhausted
enumeration, not an iterator's end, establishes a complete family. Nothing in this ruling changes admission,
the reduct check, search, resource accounting or outputs.

## Ruling

1. **`Session` is the only API.** Every question about a program's answer sets is asked through
   `zetesis_solve`'s prepared input, builder and session. No other entry point answers a question; adapters
   translate to and from it.
2. **The themelios `Backend` is a thin adapter.** `zetesis_engine::Solver` stays, as the adapter that
   implements `themelios_solve::contract::Backend` over `Session`. It owns only what the themelios contract
   requires: lowering, the request deadline and cancellation window, the `#show` display rule and the export of
   models. It decides no semantics. The adapter maps a native verdict to a themelios determination, and never the
   reverse.
3. **One `WorldView`: `zetesis_solve::WorldView`.** It is the complete family. An exhausted enumeration that
   found no answer set is an **empty complete family, and that means Inconsistent**. It differs from the
   singleton family holding the empty answer set. A partial or interrupted enumeration is not a `WorldView`.
   themelios's `WorldView<'a>` is themelios's live reading, a different object under the same word; zetesis
   does not export it as its own `WorldView`.
4. **One `Grounder`: `zetesis_solve::Grounder`.** The materialization policy has one definition, one `label()`
   and one default (`Auto`). The clap and serde spellings in tooling derive from it and keep the spellings
   `auto`, `eager` and `lazy`.
5. **One configuration vocabulary.** `Solver`'s `Config` is built from, or converts to, `SolveConfig`. It adds
   no second policy enum.

### Target types and signatures (sketch)

These are shapes, not final code. They show that the target needs one new method pair and the removal of
duplicates.

```rust
// zetesis-solve: the one WorldView, with its empty family named for what it means.
impl WorldView {
    /// An exhausted, empty family: the program has no answer set.
    #[must_use]
    pub fn is_inconsistent(&self) -> bool { self.is_empty() }

    /// The family as a verdict: empty is `Inconsistent`, otherwise `Complete`.
    #[must_use]
    pub fn into_verdict(self) -> WorldViewVerdict<Vec<AnswerSet>>;
}

// zetesis-solve: the one Grounder (unchanged; its labels are the tooling spellings).
pub enum Grounder { Auto, Lazy, Eager }
impl Grounder { pub const fn label(self) -> &'static str; }

// zetesis-engine: the adapter. Config converts to the native policy, with no enum of its own.
pub struct Config { pub grounder: zetesis_solve::Grounder, pub workers: NonZeroUsize, pub memory: u64 }
impl From<Config> for zetesis_solve::SolveConfig { /* backend Cpu, models 0, resources */ }

impl themelios_solve::contract::Backend for Solver {
    // solve(): build one Session over the prepared input (as run.rs does today), then
    //   WorldViewVerdict::Inconsistent         => Determination::Inconsistent
    //   WorldViewVerdict::{Complete, Decided}  => Determination::Consistent(Models)
    // An empty themelios WorldView is never constructed.
}
```

## Consequences

- One place defines each concept. A reader of the facade finds `Solver` documented as an adapter and the
  session API documented as the API, instead of "two APIs."
- Tooling crates stop carrying private copies of `Grounder`. `zetesis-validation`'s default of `Eager`
  versus the others' `Auto` becomes an explicit argument at each call site, not a hidden difference.
- The themelios live reading remains reachable as `zetesis::query::WorldView` for callers who want the
  themelios contract. They no longer meet it under an unqualified `WorldView` in the prelude.
- The facade must depend on `zetesis-solve` (it is a dev-dependency today, `crates/zetesis/Cargo.toml:23–25`)
  to re-export the session vocabulary.

## 0.9.0 compatibility

Staged so that the 0.9.0 tag, release and every public item it exposes stay as they are
([0008](0008-preserve-0.9.0.md)). 0.9.0 published source only: see 0008 for what that covers.
Gregory confirmed this staging on the 9:14 AM America/Chicago card "Approve the two-stage plan (additive in 0.9.x, breaking in 0.10.0)?", picking "Yes, two stages as proposed":
additive changes in 0.9.x, breaking changes in 0.10.0, with `release/0.9` kept for hotfixes.

### Stage A: additive, in 0.9.x (not breaking)

Every item below adds; none removes, renames or changes a signature, so a program that compiles against 0.9.0
compiles against 0.9.x with the same behavior.

1. `WorldView::is_inconsistent` and `WorldView::into_verdict` on `zetesis_solve::WorldView` (new methods).
2. `impl From<zetesis_engine::Grounder> for zetesis_solve::Grounder` and the reverse; `zetesis_engine::Config`
   gains `with_grounder(self, impl Into<zetesis_solve::Grounder>)` and `solve_grounder(&self)`.
3. The facade gains a `zetesis::session` module re-exporting the session vocabulary (`PreparedInput`,
   `SessionBuilder`, `Session`, `AnswerSet`, `WorldView`, `WorldViewVerdict`, `QueryAnswer`, `SolveConfig`,
   `Grounder`) so a facade consumer need not name `zetesis_solve`. The facade's crate docs
   (`lib.rs:1–10`, `56–60`) state that `Solver` is the themelios adapter over `Session` and that
   `prelude::WorldView` is themelios's live reading.
4. `#[deprecated(since = "0.9.1", note = "use zetesis_solve::Grounder")]` on `zetesis_engine::Grounder`, with
   the facade re-export and `Config::grounder` field noted. Existing callers keep compiling and behave
   identically; they get a warning with the replacement. The in-crate uses (field, mapping, default) need
   `#[expect(deprecated, reason = …)]`, which [0005](0005-deny-allow-attributes.md) admits as a compatibility
   shim with a stated removal version.
5. Tooling: `zetesis-bench` and `zetesis-validation` use `zetesis_solve::Grounder` with parser functions, as the
   CLI already does (`zetesis-cli/src/options.rs:418–422`). These crates are `publish = false` tooling; their
   command-line and JSON spellings are unchanged.

`#[deprecated]` is **not** applied to `Solver` (it stays as the adapter) and **cannot** be applied to the
prelude's themelios `WorldView`: rustc ignores deprecation on a glob re-export and the type is not zetesis's.
Stage A therefore warns about `Grounder` through the compiler and about `prelude::WorldView` through
documentation and the CHANGELOG only.

### Stage B: breaking, in 0.10.0

Only after the 0.9.x release carrying Stage A exists. Exactly these break, and why:

| Break | Who it affects | Why it cannot be additive |
| --- | --- | --- |
| `zetesis_engine::Grounder` is removed; `engine::Grounder` and `zetesis::Grounder` become re-exports of `zetesis_solve::Grounder`, and `Config::grounder` has that type | Ordinary callers still compile: the paths, the variant names and a `Config { grounder: Grounder::Eager, .. }` literal resolve unchanged. Code that casts the enum with `as` (`Eager` and `Lazy` swap discriminants), implements one trait for both the engine and solve enums, or uses the Stage A `From` conversions between them (they become reflexive) | A type cannot become another type's re-export without changing its identity and discriminants. This is a SemVer break that is source-compatible in practice |
| `zetesis::prelude` stops exporting themelios's `WorldView` under that name | Code that writes `use zetesis::prelude::*;` and names `WorldView` expecting the themelios reading must write `zetesis::query::WorldView`. The consumer fixture test `prelude.rs:32` encodes the current export and changes | The prelude is a glob; one member cannot be removed from a glob without replacing it with an explicit list |

Nothing else breaks: `Solver`, its `Backend` implementation, `Session`, `SessionBuilder`, `WorldView`,
`WorldViewVerdict`, `OutputLimits` and the CLI are unchanged in 0.10.0 by this ruling. The CLI's flags,
`--grounder` values and output are untouched.

A caveat on Stage A: a deprecation is a compiler warning. A downstream build that denies warnings or
`deprecated` fails when it moves to 0.9.1, although its code is unchanged. That is the cost of the deprecation
path the owner asked for; the CHANGELOG entry for 0.9.1 says so and names the replacement.

## Implementation notes

For Forge, in order, each a scoped PR:

1. **Stage A (0.9.x):** items 1–5 above. Acceptance: `scripts/check.sh portable` passes; the consumer fixture
   test `crates/zetesis/tests/fixtures/consumer` passes unmodified; a new test compiles a 0.9.0-shaped caller
   (struct literal `Config { grounder: Grounder::Eager, .. }`, `Solver::new(config)`) with only deprecation
   warnings; `--all` output is byte-identical on the CPU corpus at one worker.
2. A public-API diff of `zetesis`, `zetesis-solve`, `zetesis-engine` and `zetesis-cli` against the `v0.9.0`
   baseline (rustdoc-JSON based, for example `cargo semver-checks --baseline-rev v0.9.0` or equivalent) lists
   only additions for the 0.9.x release. This is the machine check behind [0008](0008-preserve-0.9.0.md).
3. Update `docs/book/rust/agent.md:202` and `docs/book/rust/sessions.md:463–475` so "one `WorldView`" and the
   adapter statement read the same everywhere; add the migration entries to CHANGELOG "Unreleased".
4. **Stage B (0.10.0):** remove the engine `Grounder`, retype `Config::grounder`, replace the prelude glob with
   an explicit list that omits `WorldView`, update `prelude.rs:32` and CHANGELOG "Breaking". Acceptance: the
   semver diff against `v0.9.0` lists exactly the two breaks in the table and nothing else.

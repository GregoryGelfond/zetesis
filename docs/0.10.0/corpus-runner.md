# The corpus runner

Status: accepted for 0.10.0; every open decision ruled. Readers are assumed to know answer set programming,
zetesis's library map and the corpus of ruling 0018.

## 1. What it is

`zetesis-corpus test BATCH` checks that zetesis meets the contract of every
program in a corpus batch, and only that. It is a client of `zetesis-solve`: it
solves each program in its own process through the library, and runs no other
solver. A contract is confirmed against clingo when it is written (ruling 0018,
rule 6); the runner takes the contract as the specification.

It replaces `zetesis test corpus`, the `zetesis-validate` binary and
`scripts/validate.sh`. Each of those runs clingo and the `zetesis` executable
on the fixed `correctness` batch and compares their answers. Timing is not the
runner's job: measurement belongs to `zetesis-bench`.

A contract checks no more than it states. Contracts therefore list their
complete answer sets, every optimal tie included, wherever the count makes that
practical; the exact comparison with clingo's complete answers stays in the
gates (section 9).

## 2. Contracts

The runner reads every contract the elenctic 1.1.0 reference defines, and checks
every claim it reads; the meaning of each claim is elenctic's (reference,
"Contract syntax"; explanation, "Semantics"), which this section does not
restate.

- **Reading.** A claim is a `% @tag` line anywhere in the file, as elenctic
  reads it; a brace group may continue over following comment lines. A file
  with a claim and no `@expect` is refused. Where a contract sits (header or
  footer) is a convention, open decision 7, and the reader accepts either.
- **Representation.** A contract is its `@expect` and a list of claims. Each
  claim carries its range, every answer set AS(P) or the optimal ones Opt(P),
  and its scenario, the literals of its `assuming` group (empty without one).
  Today's `Contract`, with one family for all its claims, is replaced.
- **Preconditions.** A contract that elenctic would refuse as misread (its
  "Preconditions") is an `error` of its case, never a verdict.
- **clingcon.** `@assign`, `where` and `% @elenctic solver clingcon` need a
  solver that zetesis is not. They are read whole, typed as elenctic types
  them (`Reading::Assigns`, a witness's `assignment`), so that a native
  elenctic needs no second reading; a case using them is `refused` with that
  reason.
- **Terms.** A contract term's integer arithmetic is elenctic's: clingo's, on
  32 bits, wrapping on overflow, a negative exponent giving 0. Program
  admission keeps its checked arithmetic; the contract language is not the
  program's. Division or modulo by zero, or of the least integer by -1, has
  no value and the contract is refused.

- **Home.** The reader and the claim model are in `zetesis-corpus`. Every
  claim is parsed once, by themelios's parser through `zetesis-themelios`,
  into zetesis values: witnesses, consequences and query parts, with
  variables at any depth. `zetesis-validation` keeps the loader and refuses
  an annotation in an included file, which needs no parser.

Claims are evaluated over a complete family of answer sets. The evaluation is a
set of pure functions in `zetesis-solve`, with their own pattern type, over a plain family (each answer set's
full atoms and its shown display), with no session types in their signatures,
so that it can move to a solver-neutral home in themelios later (owner's
ruling); `zetesis-solve`'s existing brave, cautious and answer folds are
extended to Opt(P), to patterns and to bindings joined on shared variables.
`@query` reads full answer sets; every other claim reads shown displays.

## 3. A case

Each step is a library call; the runner only sequences them.

| Step | Call | Crate |
| --- | --- | --- |
| Load the batch, read each file once within the batch's limits, record the digest of the bytes read | `examples::load_sources` | `zetesis-validation` |
| Build the source bundle from those bytes and their resolved include edges, reading no file | a sealed-bundle constructor (new) | `zetesis-themelios` |
| Admit the bundle, with the command line's default limits and joins | `prepare_bundle_formula_with_cancellation` | `zetesis-themelios` |
| Choose the execution route and materialize | `prepare_bundle_execution` | `zetesis-solve` |
| Enumerate each family the claims read, once per scenario | `Session` | `zetesis-solve` |
| Convert the answers to the checker's family, without rendering | an answer adapter (new) | `zetesis-solve` |
| Read the contract | the reader (section 2) | `zetesis-corpus` |
| Evaluate the claims | the query functions (section 2) | `zetesis-solve` |

- **Families.** AS(P) is enumerated with every answer set selected. Opt(P) is
  enumerated with optimal selection and no model limit, and is complete only
  when the optimum is proved and the ties are exhausted. A program without an
  objective has Opt(P) = AS(P), one search. An exhausted search with no answer
  set is complete whether or not the program optimizes.
- **Scenarios.** A claim's scenario adds `:- not l.` for each `l` and `:- l.`
  for each `not l`, which selects exactly the answer sets agreeing with the
  assumptions. An assumption whose atom has among its arguments a name the
  program's `#const` defines is decided without being spelled: the program
  replaces that name throughout, so no answer set holds the atom, and the
  assumption selects no answer set (`:- #true.`) or every one. Claims
  sharing a scenario and a range share a search.
- **The adapter** evaluates each answer set's view once: its full atoms for
  `@query`, its shown atoms and terms as the canonical display, with symbol
  multiplicity and the number of answer sets per display kept, and the
  selected cost and completion attached.

A case has exactly one outcome:

| Outcome | Meaning |
| --- | --- |
| `passed` | every family read is complete; every claim holds |
| `failed` | every family read is complete; the first claim that does not hold, with what was expected and what was found |
| `refused` | zetesis refused the program at admission, or the contract needs clingcon: a typed refusal, never a pass |
| `inconclusive` | a family read is not complete: the time limit, an exhausted allowance or cancellation stopped it; the reason is named |
| `error` | a misread contract, a solver failure, a panic, or a case that did not return within its bound (section 6) |
| `not-started` | the run stopped before the case began |

An incomplete result is `inconclusive` even when it already shows a
violation: one rule, no special case. The run passes only if it was not
cancelled, every case passed and every requested output was written.

## 4. The report

One model, `Report`: the batch's name and digest, the index digest, the
runner's version and the digest of its executable, the profile, the settings,
and one `CaseResult` per batch member in batch order: id, path, the digest of
each file read, the outcome with its detail, and the summary of every complete
family (satisfiability, and three counts by name: answer sets, distinct
displays and distinct shown sets, the last as `@count` counts; cost); a completed unsatisfiable case reports unsatisfiable, zero and no cost.
A case with no complete family has no summary; absence is represented as
absence. Views are functions of the model:

- a terminal table on standard output, the default;
- JSON, schema `zetesis-corpus-test` version 1, on standard output with
  `--json` or written to `--report PATH`. The path is checked before any
  case runs and refused if a file is there; nothing is created until the
  report is fixed, then it is written to a synced temporary file beside the
  path and published without replacing one, so a refused run leaves no file.

Progress and diagnostics go to standard error: as each case starts,
`[position/total] id`, so a slow case is named while it runs; outcomes and
totals are the table's, once. A case that never starts is not announced. Exit status: 0, the run passed
and its outputs were written; 1, it ran and did not pass; 2, it could not be
made or its report could not be written (usage, corpus refused, write or flush
failed).

## 5. Library and binary

The orchestration is a library crate, `zetesis-corpus`, above
`zetesis-validation` (corpus, registry, loader) and `zetesis-solve`. The
`zetesis-corpus` binary moves into it from `zetesis-validation`, which gains no
solver dependency: clingo-only comparisons do not compile the solver. The
binary maps arguments, presents the report and sets the exit status.

```rust
pub mod test {
    pub struct Request { /* root, batch, settings */ }
    pub fn run(
        request: &Request,
        cancellation: &Cancellation,
        progress: impl FnMut(&CaseResult),
    ) -> Result<Report, Error>;
    pub struct Report { /* batch and runner identity, profile, settings, cases */ }
    pub enum Outcome { Passed, Failed(Mismatch), Refused(Refusal),
                       Inconclusive(Stop), Error(Fault), NotStarted }
}
```

`Error` is returned only when no case can run (the corpus is refused). Every
per-case fault is a `CaseResult`.

```
zetesis-corpus test BATCH [--root DIR] [--threads N] [--json] [--report PATH]
```

## 6. Limits, failure and cancellation

The batch profile is the only source of limits. Its two process limits have no
meaning in a library run, so the runner reads profile version 2, and every
batch moves to it:

- **Deadline.** Each case gets a token linked to the run's: it observes the
  run's cancellation and its own deadline, both through every poll, grounding
  included. Cancelling through the caller's handle stops the running case at
  its next poll.
- **Hard bound.** A case runs on a worker thread. If it has not returned at
  its deadline plus a fixed grace, it is `error` (did not return), the run
  schedules nothing more, the remaining cases are `not-started`, the report
  is written and the process exits 1, which ends the thread. A solver that
  stops polling therefore delays the run by at most one grace, never
  indefinitely.
- **Answer budget.** Every answer set occurrence a search yields is charged
  the bytes of its canonical display (clingo's text form, one symbol per
  space, one line). Exceeding the budget is `inconclusive`, never a
  truncated family that is then checked.
- **Memory** is bounded by the solver's named allowances (`SolveConfig`),
  not by resident size; exhausting one is `inconclusive`. The families a
  case holds until its claims are judged are charged to one retention
  ledger (`ModelRetention`): each distinct atom catalog once, unselected
  atoms included, and each answer set's selection, against one byte
  ceiling for the whole case.
- **Panics** are caught and are that case's `error`; the next case runs. An
  abort or a stack overflow ends the process: the run reports nothing and
  does not pass.
- **An interrupt** cancels the run: the running case is `inconclusive`, the
  rest `not-started`, and the report is still written, marked cancelled,
  also when it arrives after the last case. One that arrives while the
  report is written ends the command with exit 2, never 0, after the step
  that sees it. This holds on Linux and macOS;
  elsewhere no handler is installed and an interrupt ends the process.
- **A deadline** that the clock cannot represent, with its grace, is refused
  before any case runs.

## 7. Cost

Loading reads each distinct file once: linear in the batch's source bytes. A
search yielding `n` answer set occurrences of total display size `S` costs
`O(S log d)` to project and index into `d` distinct displays, whose retained
size `s` is bounded by the answer budget. `@answer-set` and `@optimal` look
their witness up in that index; `@cautious`, `@brave` and ground `@query` fold
once over the family; a binding query costs its candidates (unification with
the brave consequences, joined on shared variables) times the family's size.
The solve dominates on the corpus. Cases run one at a time.

## 8. What goes

- `zetesis test corpus`, its view and options; the `zetesis-validate`
  binary; `scripts/validate.sh`.
- In `corpus_comparison`: the clingo run, the answer-parity comparison, the
  adapter to the human-output reader and the device-telemetry qualification.
  The human-output reader itself stays: `performance::run` and the CLI's
  tests use it.
- Today's single-family `Contract`, its leading-block reader and its
  checker, from `zetesis-validation`, as the corpus runner's model. The
  performance matrix and the scalability runs still build and check that
  `Contract`, so it stays for them until the benchmark work replaces it;
  the runner loads with `examples::load_sources`, which reads no contract,
  and reads each header itself. Whether the old `Contract` goes with the
  benchmark work is open.
- Their tests and documentation, rewritten for the runner.

## 9. What keeps the gates whole

- `correctness_answers` (CLI tests) compares zetesis with clingo's recorded
  complete answers: every answer set as a multiset of symbols, each display's
  number of occurrences, the count and the cost. Its fixture records the
  batch's membership and each case's source-closure digest, and the test
  fails when either differs from the corpus, so an added case or a changed
  include forces the fixture to be recorded again from clingo 5.8.3. It ports
  `equal_display_sets_and_total_counts_do_not_hide_different_multiplicities`.
  The `full` stage runs it against the release build in place of
  `validate.sh`, beside `zetesis-corpus test correctness`.
- The `oracle` stage's contract test runs elenctic 1.1.0 or a later 1.x
  release, with clingo 5.8.3, on the contract of every live program of the
  registry, and reports each program it excludes and why. elenctic defines
  what a contract means, so it is the oracle for contracts as clingo is for
  answer sets; the test does not restate its semantics.

## 10. Tests

Each test names one proposition and is written, and seen to fail, before the
code it covers. Each outcome is reached by a small batch built for it: a
satisfied contract; each kind of violated claim, over AS(P) and over Opt(P)
in one program with an objective; an unsatisfiable optimization program; a
claim with assumptions; a clingcon contract; a refused program; a time limit;
a solver that does not return; an exhausted allowance and answer budget; an
interrupt between cases and during one; and a report that cannot be written.
A sealed bundle is shown to solve the sealed bytes after an include is changed
on disk. One test runs the `correctness` batch. Mutation testing covers the
reader, the claim functions, the outcome classification and the pass rule.

## 11. Decisions

| # | Decision | Ruling |
| --- | --- | --- |
| 1 | Device backends | Ruled: CPU only. The device backends are revisited in Phase 2 of 0.10.0, and the runner's device support with them; until then device correctness stays with `scripts/check.sh hardware`. |
| 2 | `--threads` | Keep: correctness at 1 and at 14 workers are distinct claims, and it maps to `SolveConfig`'s workers. Default 1. |
| 3 | A command-line override of the batch's limits | None. A different limit is a different profile. |
| 4 | Cases one at a time, or several at once | One at a time: parallel cases contend with the solver's own workers and change what a time limit means. |
| 5 | `--stats`, `--color`, `--backend` and the elapsed-time table of `zetesis test corpus` | Dropped. Timing is `zetesis-bench`'s; the table is plain text. |
| 6 | The grace after a deadline | 10 seconds, fixed: long enough for a poll interval on the slowest corpus case, short enough that a hung case does not hold the run. |
| 7 | Where a contract sits in its file | Decided with the work on complete answer sets. The reader accepts either. |
| 8 | The library's home | A crate `zetesis-corpus` above validation and solve, rather than an optional solver dependency of `zetesis-validation`: one crate per job, and no feature that changes what a crate is. |

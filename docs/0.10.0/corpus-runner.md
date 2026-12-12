# The corpus runner

Status: proposed for 0.10.0. Readers are assumed to know answer set programming,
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
practical; a program whose answers cannot be listed keeps an exact comparison
with clingo's complete answers in a separate gate (section 8).

## 2. A case

Each step is a library call; the runner only sequences them.

| Step | Call | Crate |
| --- | --- | --- |
| Load the batch, read each file once within the batch's limits, record the digest of the bytes read | `examples::load` | `zetesis-validation` |
| Build the program's source bundle from those same bytes, so the program solved is the program sealed | `SourceBundle` | `zetesis-themelios` |
| Admit the bundle, choosing relational source joins | `prepare_bundle_formula_with_cancellation` | `zetesis-themelios` |
| Choose the execution route and materialize | `prepare_bundle_execution` | `zetesis-solve` |
| Enumerate the complete family of answer sets, optimal ones for an optimization program | `Session`, `collect` | `zetesis-solve` |
| Project each answer set onto its shown atoms and terms | `shown_atoms`, `shown_terms` | `zetesis-themelios` |
| Check the contract | `Contract::check` | `zetesis-validation` |

The contract is checked only on a complete result: the enumeration was
exhausted, and, for a satisfiable optimization program, the optimum was
proved and every optimal answer set was found. An exhausted enumeration with no
answer set is complete whether or not the program optimizes.

A case has exactly one outcome:

| Outcome | Meaning |
| --- | --- |
| `passed` | complete result; every claim of the contract holds |
| `failed` | complete result; the first claim that does not hold, with what was expected and what was found |
| `refused` | zetesis refused the program at admission: a typed refusal, never a pass |
| `inconclusive` | the result is not complete: the time limit, an exhausted allowance or cancellation stopped it; the reason is named |
| `error` | the solve failed for any other reason, a panic included |
| `not-started` | the run was cancelled before the case began |

An incomplete result is `inconclusive` even when it already shows a
violation: one rule, no special case. The run passes only if it was not
cancelled, every case passed and every requested output was written.

## 3. The report

One model, `Report`: the batch's name and digest, the index digest, the
runner's version and the digest of its executable, the settings, and one
`CaseResult` per batch member in batch order: id, path, the digest of each file
read, the outcome with its detail, and, when an answer exists, its summary
(satisfiability, count of shown answer sets, cost). Absence is represented as
absence. Views are functions of the model:

- a terminal table on standard output, the default;
- JSON, schema `zetesis-corpus-test` version 1, on standard output with
  `--json` or written to `--report PATH`, which is refused if the file exists.

Progress and diagnostics go to standard error. Exit status: 0, the run passed
and its outputs were written; 1, it ran and did not pass; 2, it could not be
made or its report could not be written (usage, corpus refused, write or flush
failed).

## 4. Library and binary

The capability is a library API in `zetesis-validation`, which then depends on
`zetesis-solve`; neither depends on the other today, and no cycle arises. The
binary maps arguments, presents the report and sets the exit status.

```rust
pub mod corpus_test {
    pub struct Request { /* root, batch, settings */ }
    pub fn run(
        request: &Request,
        cancellation: &Cancellation,
        progress: impl FnMut(&CaseResult),
    ) -> Result<Report, Error>;
    pub struct Report { /* batch and runner identity, settings, cases */ }
    pub enum Outcome { Passed, Failed(Mismatch), Refused(Refusal),
                       Inconclusive(Stop), Error(Fault), NotStarted }
}
```

`Error` is returned only when no case can run (the corpus is refused). Every
per-case fault is a `CaseResult`.

```
zetesis-corpus test BATCH [--root DIR] [--threads N] [--json] [--report PATH]
```

## 5. Limits, failure and cancellation

- The batch profile is the only source of the per-case time limit. It becomes
  the deadline of the case's `Cancellation`. Preparation and solving observe
  it; grounding inside `prepare_bundle_execution` does not, so a case can
  overrun its limit while it grounds. Every corpus program's grounding is
  finite (its contract was confirmed by clingo), so an overrun delays the run
  and never ends it or passes a case.
- Memory is bounded by the solver's named allowances (`SolveConfig`), not by
  the process's resident size; exhausting one is `inconclusive`.
- The profile's output ceiling bounds the shown answer sets retained for a
  case; exceeding it is `inconclusive`, never a truncated answer that is then
  checked.
- A panic in a solve is caught and is that case's `error`; the next case
  runs. An abort or a stack overflow ends the process: the run reports nothing
  and does not pass.
- An interrupt cancels the run: the running case stops at its next check and
  is `inconclusive`, later cases are `not-started`, and the report is still
  written, marked cancelled.

## 6. Cost

Loading reads each distinct file once: linear in the batch's source bytes,
within the batch's limits. Building the set of `d` distinct shown answer sets
of total size `s` costs `O(s log d)`. `Contract::check` as it stands scans the
distinct answer sets for each of `w` witnesses and searches each answer set for
each of `r` required symbols: `O(w·d)` set comparisons and `O(r·d·log a)`
symbol searches for answer sets of size `a`. Corpus contracts are small, and
the solve dominates; if a contract's size ever makes the check matter, the
witnesses are looked up in a set instead, without changing what is checked.
Cases run one at a time.

## 7. What goes

- `zetesis test corpus`, its view and options; the `zetesis-validate`
  binary; `scripts/validate.sh`.
- In `corpus_comparison`: the clingo run, the answer-parity comparison, the
  adapter to the human-output reader and the device-telemetry qualification.
  The human-output reader itself stays: `performance::run` and the CLI's
  tests use it.
- Their tests and documentation, rewritten for the runner.

## 8. What keeps the gates whole

- `correctness_answers` (CLI tests) compares every `correctness` case with
  clingo's recorded complete answers: every shown answer set, the count and
  the cost. It stays, and the `full` stage runs it against the release build
  in place of `validate.sh`, beside `zetesis-corpus test correctness`.
- The `oracle` stage's `batch_contracts` test runs clingo 5.8.3 on every
  contract. It loads only `correctness` today; it is extended to every batch,
  so a change to any contract is checked against clingo.

## 9. Tests

Each test names one proposition and is written, and seen to fail, before the
code it covers. Each outcome is reached by a small batch built for it: a
satisfied contract, each kind of violated claim, an unsatisfiable optimization
program, a refused program, a time limit, an exhausted allowance, an
interrupt between cases and during one, and a report that cannot be written.
One test runs the `correctness` batch. Mutation testing covers the outcome
classification and the pass rule.

## 10. Open decisions

| # | Decision | Lean |
| --- | --- | --- |
| 1 | Device backends | CPU only in 0.10.0. A device solve goes through `zetesis-wgpu` and the separately built device executable, which the runner would have to link or start; device correctness stays with `scripts/check.sh hardware`. |
| 2 | `--threads` | Keep: correctness at 1 and at 14 workers are distinct claims, and it maps to `SolveConfig`'s workers. Default 1. |
| 3 | A command-line override of the batch's limits | None. A different limit is a different profile. |
| 4 | Cases one at a time, or several at once | One at a time: parallel cases contend with the solver's own workers and change what a time limit means. |
| 5 | `--stats`, `--color`, `--backend` and the elapsed-time table of `zetesis test corpus` | Dropped. Timing is `zetesis-bench`'s; the table is plain text. |
| 6 | Where a contract sits in its file | Open, decided with the work on complete answer sets. The reader is to accept annotations anywhere, as elenctic does; the placement convention (header, footer) is a separate choice. |

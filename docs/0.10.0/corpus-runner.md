# The corpus runner

Status: proposed for 0.10.0. Readers are assumed to know answer set programming,
zetesis's command line and the corpus of ruling 0018.

## 1. What it is

`zetesis-corpus test BATCH` checks that zetesis meets the header contract of
every program in a corpus batch, and only that. It runs zetesis and no other
solver. A contract is confirmed against clingo once, when it is written (ruling
0018, rule 6); a run of the runner takes the contract as the specification.

It replaces `zetesis test corpus`, the `zetesis-validate` binary and
`scripts/validate.sh`. Each of those runs clingo and zetesis on the fixed
`correctness` batch and compares their answers; the runner keeps one job and
one code path. Timing is not its job: measurement belongs to `zetesis-bench`.

## 2. Inputs

- The repository root and a batch name. The batch is read through
  `examples::load`, the one loader: it reads the index, the batch, each
  program and its includes once, within the batch's limits, and records the
  SHA-256 of the bytes it read.
- The batch profile supplies the per-case time limit and the output ceiling.
  It is the only source of both (decision 4).
- The zetesis executable to test (decision 2).

## 3. A case

For each program, in batch order:

1. Run `zetesis solve --all --json` on the program, with the run's settings,
   as a child process under the profile's time limit and output ceiling.
2. Read the JSON answer with the existing reader of zetesis's machine view
   (`answers::native_json`).
3. If zetesis reports a complete result (enumeration exhausted; for an
   optimization program, the optimum proved), check it with
   `Contract::check`, the one definition of what a header claims.
4. Otherwise the case is inconclusive. An incomplete result never passes and
   never fails: a count, an unsatisfiability claim or a cost cannot be
   decided from part of the answer sets.

A case has exactly one outcome:

| Outcome | Meaning |
| --- | --- |
| `passed` | complete result; every claim of the contract holds |
| `failed` | complete result; the first claim that does not hold, with what was expected and what was found |
| `refused` | zetesis refused the program (exit 2 with an admission diagnostic): a typed refusal, reported as such and never as a pass |
| `inconclusive` | the time limit, the output ceiling, zetesis's own resource limit (exit 3) or cancellation stopped it; the reason is named |
| `error` | zetesis could not be started, ended abnormally, or wrote output the reader refuses |

The run passes only if it was not cancelled and every case passed.

## 4. The report

One model, `Report`: the batch's name and digest, the index digest, the
executable's path, digest and version line, the settings, and one `CaseResult`
for each case (id, path, the digest of each file read, the outcome with its
detail, and the answer summary zetesis gave: satisfiability, count, cost).
Views are functions of the model:

- a terminal table on standard output, the default;
- JSON with `--json`, or written to `--report PATH` (refused if the file
  exists), schema `zetesis-corpus-test` version 1.

Progress lines and the run's diagnostics go to standard error. Exit status:
0 the run passed; 1 it ran and did not pass; 2 it could not be made (usage,
corpus refused, executable not found).

## 5. Library and binary

The capability is a library API in `zetesis-validation`; the binary maps
arguments, presents the report and sets the exit status.

```rust
pub mod corpus_test {
    pub struct Request { /* root, batch, executable, settings */ }
    pub fn run(
        request: &Request,
        cancelled: &AtomicBool,
        progress: impl FnMut(&CaseResult),
    ) -> Result<Report, Error>;
    pub struct Report { /* batch identity, executable identity, settings, cases */ }
    pub enum Outcome { Passed, Failed(Mismatch), Refused(String), Inconclusive(Stop), Error(Fault) }
}
```

`Error` is returned only when no case can run (the corpus is refused, the
executable cannot be resolved). Every per-case fault is a `CaseResult`.

Command line:

```
zetesis-corpus test BATCH [--root DIR] [--zetesis PATH]
                          [--threads N] [--backend NAME]
                          [--json] [--report PATH]
```

## 6. Failure semantics and cancellation

- An interrupt cancels the run: the running child's process group is
  terminated, the case is `inconclusive` (cancelled), no later case starts,
  and the report is still written, marked cancelled. A cancelled run does not
  pass.
- A crash of zetesis (a signal, an abort) is that case's `error`; the runner
  continues with the next case.
- The output ceiling bounds what is retained for a case; exceeding it is
  `inconclusive`, never a truncated answer that is then checked.

## 7. Cost

Loading reads each distinct file once: time and memory linear in the batch's
source bytes, bounded by the batch's limits. A case retains at most the output
ceiling of bytes. Checking a complete answer of `m` displays of total size
`s` builds the set of distinct displays in `O(s log m)`; each witness and each
required symbol is then a lookup. The solver run dominates; the runner adds
one process start per case. Cases run one at a time (decision 6).

## 8. What goes

- `zetesis test corpus`, with its view and options; `zetesis-validate`;
  `scripts/validate.sh` and the `full` stage's use of it, which runs
  `zetesis-corpus test correctness` instead.
- `corpus_comparison`: the clingo run, the answer-parity comparison, the
  legacy human-output reader and the device-telemetry qualification
  (decision 5). What the runner keeps of it (process capture, the JSON
  reader, the contract check) already lives outside it.
- Their tests and documentation, rewritten for the runner.

Kept: the `oracle` gate's test that runs clingo 5.8.3 on every header
contract (`batch_contracts`), which is how a contract stays confirmed.

## 9. Tests

Each test names one proposition and is written before the code it covers.
The runner is exercised through its library API against a stub executable
that prints recorded JSON or misbehaves on purpose (wrong answer, extra
answer set, wrong cost, incomplete result, refusal, crash, silence past the
deadline, output past the ceiling), so that each outcome is shown to be
reachable and correctly named. One integration test runs the real `zetesis`
on a small batch. Mutation testing covers the outcome classification and the
pass rule.

## 10. Open decisions

| # | Decision | Lean |
| --- | --- | --- |
| 1 | Run zetesis as a child process, or call its driver in-process | Child process. `zetesis-cli` depends on `zetesis-validation`, so an in-process runner there would form a cycle; elsewhere it would need a new crate above `zetesis-cli`. A child process also gives a hard deadline (cancellation inside the driver is cooperative), contains a crash, and tests the executable users run, through its documented JSON view. This revises the earlier phrase "built on the zetesis API": the runner is built on zetesis's machine-readable interface. |
| 2 | Which executable is tested | `--zetesis PATH`, defaulting to the `zetesis` beside the `zetesis-corpus` binary, never a `PATH` lookup: a run must not silently test another build. The report records its digest and version. |
| 3 | `--threads` and `--backend` | Keep both: correctness at 1 and at 14 workers, and on CPU and GPU, are distinct claims, and each maps to one zetesis option. Defaults: 1 worker, CPU. |
| 4 | A command-line override of the time limit or output ceiling | None. The batch profile is the single source; a different limit is a different profile. |
| 5 | The device-telemetry qualification `corpus_comparison` performs for GPU runs | Not carried. A corpus run on a GPU backend reports the backend asked for; qualifying a device stays with `scripts/check.sh hardware`. |
| 6 | Cases one at a time, or several at once | One at a time. Parallel cases would contend with the solver's own workers and change what a timeout means. |
| 7 | `--stats`, `--color` and the elapsed-time table of `zetesis test corpus` | Dropped. Timing is `zetesis-bench`'s; the table is plain text. |
| 8 | A case whose result is incomplete but already shows a contract violation (an answer set outside a complete `@answer-set` family) | Inconclusive, as every incomplete result: one rule, no special case. |

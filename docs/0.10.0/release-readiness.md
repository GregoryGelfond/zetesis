# 0.10.0 release readiness

Criteria that 0.10.0 must meet before it is ready, beside the work packages.
Each checkpoint report states where each criterion stands.

## Friendly to users, developers and language models

Gregory Gelfond, 2026-12-11: "before version 0.10.0 is ready, we will have to
ensure that the CLI and zetesis library are user and developer friendly (and
also LLM friendly/discoverable)".

The checks below are proposed; each is open until a check for it exists and
passes.

### Command line

- The short help (`zetesis solve --help`) lists only everyday options.
  Measurement switches are candidates for removal once 0.10.0 is feature
  complete ([api-changes.md](api-changes.md)).
- Every refusal names the input or option at fault and how to correct it,
  and none is reported as unsatisfiability.
- The help shows a worked example for each everyday task.

### Library

- Every public item has rustdoc; every fallible one has `# Errors`.
- Each crate root has a short example of its main use, checked as a doctest.
- Types expected to grow are `#[non_exhaustive]`, so growth is additive.

### Discoverable by language models

- One stable, machine-readable description of commands and options, checked
  against the parser (the recorded command tree is a start).
- A short index page that points to the manual's task pages, kept current by
  a check that every linked page exists.

## Status

| Criterion | State |
| --- | --- |
| Short help lists only everyday options | Open: 7 measurement switches remain under "Advanced controls" |
| Refusals name the fault and the correction | Open: not surveyed |
| Worked examples in help | Partial: `solve` has three |
| Rustdoc with `# Errors` | Partial: enforced by `missing_docs` and Clippy; examples not surveyed |
| Crate-root examples | Open: not surveyed |
| `#[non_exhaustive]` on growing types | Partial: `Options`, `RunError`, `ConstantBindingError` |
| Machine-readable command description | Partial: `crates/zetesis-cli/tests/fixtures/command-tree.txt`, a test fixture, not a published file |
| Index page for language models | Open |

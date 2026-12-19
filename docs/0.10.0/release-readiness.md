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

## No case slower

[Ruling 0012](../rulings/0012-cleanup-and-optimization.md) requires that
nothing gets slower beyond the 5% band of
[ruling 0009](../rulings/0009-performance-mandate.md). A change may enter the
integration line with a measured cost only when the cost is listed here. Each
listed cost is open until a measurement shows it recovered, or the owner
accepts it by name.

### Engagement by work

The parallel region walk engages its workers by the coordinator's charged
work, where 0.9.0 engaged them by wall time
([the design](../design/region-worker-engagement.md),
[the public changes](api-changes.md#the-parallel-region-walk-engages-by-work)).
The comparison is of the work rule against the clock rule on one source: six
programs, at 2, 8 and 14 workers, with a caller that works for no time,
10 µs, 100 µs or 1 ms per answer set; 72 cells, 30 paired runs each, on a
quiet host. The geometric mean of the 72 ratios of median wall time, work
rule to clock rule, is 1.013; the range is 0.811 to 1.340.

Cells beyond the 5% band whose paired first quartile is above zero:

| Program | Workers | Caller work | Clock, ms | Work, ms | Ratio |
| --- | ---: | --- | ---: | ---: | ---: |
| graceful graphs | 8 | none | 0.351 | 0.470 | 1.340 |
| parity | 14 | none | 0.520 | 0.658 | 1.265 |
| strategic companies, 269 | 14 | 100 µs | 23.735 | 26.323 | 1.109 |
| n-queens | 14 | 100 µs | 8.201 | 8.956 | 1.092 |
| strategic companies | 2 | 100 µs | 3.283 | 3.574 | 1.088 |
| strategic companies, 269 | 8 | 100 µs | 23.837 | 25.736 | 1.080 |
| n-queens | 8 | 100 µs | 8.224 | 8.844 | 1.075 |
| strategic companies | 8 | 100 µs | 3.368 | 3.609 | 1.071 |
| parity | 2 | 10 µs | 0.580 | 0.613 | 1.058 |
| strategic companies | 14 | 100 µs | 3.503 | 3.698 | 1.056 |

In the first two rows the walk ends in about half a millisecond. The work
rule engaged the workers in 30 of 30 runs and the clock rule in 1 of 30, so
the work rule pays the workers' start, about 0.1 ms, for a walk that ends
soon after. A rule that sees only the work already done cannot tell such a
walk from a long one. The rows at 100 µs are walks whose caller works between
answer sets: the clock rule counted the caller's time toward engagement and
the work rule does not, so the workers start later.

The criterion is met when a paired measurement of these ten cells on the
release candidate, against the clock rule's times above, shows none beyond
the band, or the owner accepts by name each one that remains. Two ways to
recover them are open and neither is measured: a threshold set from a
prediction of the walk's size, and a lower price of engagement.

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
| No case slower | Open: ten cells of engagement by work, listed above |

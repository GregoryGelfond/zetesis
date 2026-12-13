# Reconstructed Vaelii-shaped workloads

These thirteen programs are **reconstructions**: Datalog-shaped workloads
generated to match the row shapes of the Vaelii comparison (arithmetic joins,
transitive closure, seeded reachability, negation, aggregation, same
generation and stratified recursion). They are not
Vaelii artifacts, and their timings are not Vaelii's results.

`gen.py` generated the graphs from seed 20261117 (it also writes search and
optimization variants that are not part of the corpus). In the corpus each
program is now a domain model with an instance over a shared graph
(`corpus/shared/graphs/random-dag-1k.lp` and `random-dag-10k.lp`, random
DAGs with 1,000 and 10,000 edges). The first names remain as retired ids.

| First name | Problem in `corpus/` | Shape |
|---|---|---|
| `arith1k`, `arith10k` | `labelled-edge-join` | edge pairs joined through an arithmetic comparison |
| `closure1k`, `closure10k` | `transitive-closure` | the full transitive closure |
| `firstask1k`, `firstask10k` | `reachability` | ancestors of one seeded node |
| `naf1k`, `naf10k` | `unreachability` | the complement of that set by default negation |
| `agg1k`, `agg10k` | `ancestor-count` | a per-node `#count` of transitive ancestors |
| `sg1k` | `same-generation` | same generation (OpenRuleBench shape) |
| `stratrec1k`, `stratrec10k` | `stratified-reachability` | recursion through a negated lower stratum, then a second recursive stratum |

The maintained benchmark corpus includes all but `sg1k` after the 94 batch
programs; `sg1k`'s single answer exceeds the corpus capture
limit, so it runs in the [`vaelii-slow`](../vaelii-slow/manifest.json)
supplement. The adjacent manifest records each file's bytes and the
expected complete family; each campaign requires a fresh clingo comparison.

```sh
zetesis-bench run --case corpus/instances/stratified-reachability/variant-01/02-random-dag-10k.lp --clingo /absolute/path/to/clingo
```

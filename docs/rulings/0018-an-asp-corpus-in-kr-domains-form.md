# 0018 An ASP corpus in kr-domains form, complete before the 0.10.0 solver work

**Status:** Proposed. Drafted for the owner's confirmation. It binds nobody and is not implemented.

**Date:** 2026-12-11

## Decision

Card: none (typed)
Asked: none (typed)
Picked, 2026-12-11 afternoon, America/Chicago, in a run of typed messages:

- "we need to have our corpus complete (to the best of our knowledge) before we proceed with the real
  \"meat\" of version 0.10.0. That does not mean the corpus can't/won't grow, but we need to have a
  clear means of not needing to backtrack/backfill"
- "the corpus should not be comprised of \"code that's generated each tiem\", it shuold instead be
  comprised of ASP encodings of the various problems. this is (a) for transparency and clarity on the
  part of humans, (b) cross-platform transferability for others, and (c) provides our entire corpus a
  single \"thing to really run\" - the corpus runner, not a generator."
- "it also has the added benefit of making all of the ASP code fully testable and maintainable by
  itself"; "the corpus has the rough shape of an expansive kr-domains superset"
- "if the corpus is also ASP-centered (as in doesn't have generators to build things each time), then
  we do not have to maintain any generators or check generator behavior on each platform"
- "we shuld have this in the kr-domains style along with the rest of the corpus ... the graph itself
  would simply be an input/scenario ... we shouldn't need a generated queens encoding since the
  kr-domains already has 6 distinct forms of n-queens"
- On one graph form across the corpus: "i accept this proposal, and the additions should fit cleanly
  inside the taxonomy/directory layout of the corpus as well"
- "we also can generate/add the requried/reasonable sets of elenctic annotations so that elenctic can
  be used on the corpus"; on stripping them: "it makes the corpus \"auditable by the elenctic tool\""
- "we shouldn't have duplicate's of kr-doamins within the corpus, but it's fine if the corpus contains
  a duplicate of kr-domains"

Meaning: the owner decided each rule below in those messages; the wording of the rules, the layout
names and the order of the work are drafting for his confirmation.

## Context

[0002](0002-corpus-consolidation.md) consolidates the corpus under one manifest with stable ids, and
[0017](0017-corpus-index-and-linden-import.md) places the schema 3 index at
`validation/corpus/index.json`. The index covers 164 programs and the three in-tree 0.9.0 panels. The
corpus is not yet what these messages ask:

- Campaigns build programs at run time: the 17 generated cells of `series22` and the generated
  programs of `typed65` (`Workload::generated`), and amended queens boards (`Workload::amended`
  rewrites a `#const` line). Their contracts for generated families are closed-form counts in code.
- The 14 reconstructed Vaelii-shaped programs are generator dumps: one to five rules each among
  thousands of facts, no comments. The programs of one size share one graph; `queens12` repeats a
  problem kr-domains has in six forms.
- Graphs are written four ways: kr-domains' `vertex/1`, `edge(X,Y,W)`, `start/1`; the reconstructed
  `node/1`, `edge(C,P)`, a `reach/1` seed; the Tseitin programs' `edge(E,U,V)`, whose name and arity
  are kr-domains' weighted edge; and the vertex covers of `vaelii-exact`, ground transcriptions in
  which the graph is not visible.
- kr-domains is in the tree twice: byte-exact in `validation/corpus/kr-domains/` and as cleaned copies
  in `examples/correctness/`. 107 of the 108 copies differ from their originals only by the removed
  elenctic annotations; one, `standalone/n-queens/variant-01.lp`, also sets `#const n = 8`.
- Twelve 0.9.0 panels ran programs that are not in the tree; the tree keeps their manifests
  (`docs/book/reference/observations/cpu-0.8.0-manifests/`) or only their manifest hashes.

## Ruling

1. **The corpus is ASP.** Every corpus program is an ASP file in the repository. A generator may
   produce a program once; the program is committed with its provenance (the generator, its
   parameters and the commit it ran at) and no generator runs when the corpus is used. No generator
   is maintained or checked after its output is committed. A contract computed in code becomes a
   recorded contract.
2. **One corpus runner.** A campaign is a panel: a list of corpus ids. The corpus runner runs the
   programs those ids name. Varying a size is a scenario file with its own contract, not a run-time
   argument, so that every run is a file someone else can run.
3. **kr-domains form.** Corpus programs follow the kr-domains taxonomy and house style:
   `encodings/<problem>/variant-NN.lp`, documented encodings of one problem, competing where there
   are several; `scenarios/<problem>/variant-NN/NN-<name>.lp`, each including its encoding;
   `standalone/<problem>/variant-NN.lp`. Data shared by several scenarios, such as a graph, is an
   instance file under `instances/`, the one addition to the kr-domains taxonomy. Vendored programs
   kept byte-exact (the curated clingo programs, the `vaelii-exact` transcriptions) keep their form.
4. **One graph form.** A graph is `vertex/1` and `edge(X,Y,W)`, directed, with weight `W` (1 when
   the source is unweighted); a distinguished vertex is `start/1`. Encodings that ignore weights read
   `edge(X,Y,_)`, so every graph instance serves every graph problem. Node labels are `label(X,V)`.
   An edge named by an identifier is `incidence(E,U,V)`, never `edge/3`. Vendored programs keep their
   own predicates; the corpus README lists them.
5. **Contracts in the files.** Every corpus program carries an elenctic contract in its comments: at
   least `@expect`, and the claims that pin its result (`@count`, `@cost`, `@count optimal`, and
   witnesses or `@cautious` and `@query` claims where a full answer set is too large to write). Each
   contract is checked with clingo 5.8.3 before it is committed. Annotations are never stripped.
6. **One copy of kr-domains.** The corpus holds exactly one copy of kr-domains, byte-exact with its
   license and annotations: `validation/corpus/kr-domains/` (`sources/kr-domains/` at Stage B). The
   cleaned copies in `examples/correctness/` are retired; campaigns run the one copy, and the old
   paths and case names stay as aliases.
7. **Complete, and kept complete.** Every program a campaign, panel or release record names has an
   id: an ASP entry, or an `external` entry (0002 Ruling 4) with its recorded hashes when the bytes are
   not in the tree. `zetesis-corpus check` refuses: a tracked `.lp` file outside the declared
   exclusions (the crates' test fixtures and the byte-identity fixtures, which test code paths) that
   no entry contains; a program manifest that is not a source of the index; a panel or release-record
   case name that resolves to no id; and a graph instance outside rule 4.
8. **Amended.** This ruling amends 0002's Stage B layout (rule 3 inside its provenance trees;
   `instances/`), its Ruling 1 (rule 6 replaces the cleaned correctness tree), and 0017's import
   rules (an imported program follows rules 3 to 5).

## Consequences

- The corpus is readable, runnable and checkable with clingo and elenctic alone, on any platform.
- The run-time generation and amendment paths, their limits and their tests are removed with their
  callers; nothing is maintained in their place.
- The generated and reconstructed programs become a few short encodings over shared instances. The
  reconstructed graphs serve the kr-domains shortest-path encodings, and the kr-domains graphs serve
  the reachability encodings.
- Ids change where bytes change: the 94 correctness ids, the reconstructed programs and the generated
  cells retire to their replacements under the index's retirement rule, and the 0.9.0 report names
  resolve through aliases.
- The solver work of 0.10.0 starts after the corpus is complete.

## 0.9.0 compatibility

Not breaking for the solver or its library. `zetesis-validate`, `zetesis-bench` and `zetesis test
scalability` change what they read; their populations and contracts are kept or retired by id, never
silently changed.

## Implementation notes

1. Each step is its own reviewed branch: this ruling and the corpus README's conventions; one
   kr-domains copy; the graph problems and instances; the generated programs; the external entries
   and the completeness checks.
2. Every contract is checked with clingo 5.8.3 (`scripts/check.sh oracle` runs elenctic over the
   corpus); the portable gate runs `zetesis-corpus check`.

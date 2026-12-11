# 0018 An ASP corpus in kr-domains form, complete before the 0.10.0 solver work

**Status:** Proposed. Drafted for the owner's confirmation. It binds nobody and is not implemented.

**Date:** 2026-12-11

## Decision

Card: none (typed)
Asked: none (typed)
Picked, 2026-12-11, America/Chicago (each a typed message):

- Picked: "we need to have our corpus complete (to the best of our knowledge) before we proceed with
  the real \"meat\" of version 0.10.0. That does not mean the corpus can't/won't grow, but we need to
  have a clear means of not needing to backtrack/backfill"
- Picked: "the corpus should not be comprised of \"code that's generated each tiem\", it shuold
  instead be comprised of ASP encodings of the various problems. this is (a) for transparency and
  clarity on the part of humans, (b) cross-platform transferability for others, and (c) provides our
  entire corpus a single \"thing to really run\" - the corpus runner, not a generator."
- Picked: "it also has the added benefit of making all of the ASP code fully testable and
  maintainable by itself"
- Picked: "this is important since you should notice that the corpus has the rough shape of an
  expansive kr-domains superset"
- Picked: "if the corpus is also ASP-centered (as in doesn't have generators to build things each
  time), then we do not have to maintain any generators or check generator behavior on each platform"
- Picked: "we have an opportunity to get this right so we shuld have this in the kr-domains style
  along with the rest of the corpus. Notice that for example agg1k has 4 items that aren't facts
  whcih would be factored, and teh graph itself would simply be an input/scenario. ... Also we
  shouldn't need a generated queens encoding since the kr-domains already has 6 distinct forms of
  n-queens"
- Picked, on the drafter's proposal of one graph form, `incidence/3` for identified edges and shared
  graph instances: "i accept this proposal, and the additions should fit cleanly inside the
  taxonomy/directory layout of the corpus as well"
- Picked: "we also can generate/add the requried/reasonable sets of elenctic annotations so that
  elenctic can be used on the corpus"
- Picked, on stripping annotations: "I'm not sure if we \"need\" to strip them since it makes the
  corpus \"auditable by the elenctic tool\""
- Picked: "note that we shouldn't have duplicate's of kr-doamins within the corpus, but it's fine if
  the corpus contains a duplicate of kr-domains"
- Picked, on the copy's outdated `@model` tag: "we shuold fix the annotation to be updated with
  elenctic on our end - meaning that we don't touch kr-domains, I'll do that myself, but the versions
  we have in our corpus should use the correct and currently supported elenctic syntax"

Meaning: the owner decided the direction in those messages: an ASP corpus with no run-time
generators, in kr-domains form, one graph form, elenctic contracts, one copy of kr-domains whose
annotations follow the supported elenctic syntax, and completeness before the solver work. The
rules below, including what each program's contract must state and what `zetesis-corpus check`
refuses, are the drafter's proposal for his confirmation.

## Context

[0002](0002-corpus-consolidation.md) consolidates the corpus under one manifest with stable ids, and
[0017](0017-corpus-index-and-linden-import.md) places the schema 3 index at
`validation/corpus/index.json`. The index covers 164 programs and the three in-tree 0.9.0 panels. The
corpus is not yet what these messages ask:

- Campaigns build programs at run time: the 17 generated cells of `series22` and the generated
  programs of `typed65` (`Workload::generated`), and amended queens boards (`Workload::amended`
  rewrites a `#const` line). Their contracts for generated families are closed-form counts in code.
  None of these has an id in the index.
- The 14 reconstructed Vaelii-shaped programs are generator dumps: one to five rules each among
  thousands of facts, no comments. The programs of one size share one graph; `queens12` repeats a
  problem kr-domains has in six forms.
- Graphs are written four ways: kr-domains' `vertex/1`, `edge(X,Y,W)`, `start/1`; the reconstructed
  `node/1`, `edge(C,P)`, a `reach/1` seed; the Tseitin programs' `edge(E,U,V)`, whose name and arity
  are kr-domains' weighted edge; and the vertex covers of `vaelii-exact`, ground transcriptions in
  which the graph is not visible.
- kr-domains is in the tree twice: byte-exact in `validation/corpus/kr-domains/` and as cleaned copies
  in `examples/correctness/`. 107 of the 108 copies differ from their originals only by the removed
  elenctic annotations; one, `standalone/n-queens/variant-01.lp`, also replaces its literal
  `row(1..8)` and `column(1..8)` board with `#const n = 8`. elenctic 1.1.0 with clingo 5.8.3 passes 93
  of the 94 annotated originals; `standalone/send-money/send-money.lp` uses the retired `@model` tag.
- Twelve 0.9.0 panels ran programs that are not in the tree. For some the tree keeps their manifests
  with per-file hashes (`docs/book/reference/observations/cpu-0.8.0-manifests/`); for others, such as
  `guerin`, only the panel's manifest hash. Two Guerin cases have no established verdict: the
  reference timed out.
- clingo 5.8.3 refuses a second `#const n` for a name an included file defines, and accepts
  `#const n = 10. [override]` in the including file in either order.

## Ruling

1. **The corpus is ASP.** Every corpus program is an ASP file in the repository. A generator may
   produce a program once; the program is committed with its provenance (the generator, its
   parameters and the commit it ran at) and no generator runs when the corpus is used. No generator
   is maintained or checked after its output is committed. A contract computed in code becomes a
   recorded contract.
2. **One corpus runner.** A campaign is a panel: a list of corpus ids. The corpus runner runs the
   programs those ids name. A size other than an encoding's default is a scenario file that includes
   the encoding and sets the size with `#const NAME = VALUE. [override]`, with its own contract.
   An encoding that writes its size literally, such as n-queens variant 01, gets an authored
   parameterized form (`derived_from` the original) for other sizes; the original is not run at a
   size it does not have.
3. **kr-domains form.** Corpus programs follow the kr-domains taxonomy and house style:
   `encodings/<problem>/variant-NN.lp`, documented encodings of one problem, competing where there
   are several; `scenarios/<problem>/variant-NN/NN-<name>.lp`, each including its encoding;
   `standalone/<problem>/variant-NN.lp`. Data shared by several scenarios, such as a graph's
   vertices and edges, is an instance file under `instances/`, the one addition to the kr-domains
   taxonomy. Inputs particular to a problem (a start and an end for shortest path, a seed, a
   threshold) are stated in the scenario, which supplies every input its encoding requires.
4. **One graph form.** A graph is `vertex/1` and `edge(X,Y,W)`, directed, with weight `W` (1 when the
   source is unweighted); a distinguished vertex is `start/1`. Encodings that ignore weights read
   `edge(X,Y,_)`, so one graph instance can serve several graph problems, each scenario adding its
   problem's inputs. Node labels are `label(X,V)`. An edge named by an identifier is
   `incidence(E,U,V)`, never `edge/3`. Vendored programs keep their own predicates; the corpus README
   lists them.
5. **Contracts in the files.** Each authored program, and each program of the kr-domains copy, carries
   an elenctic contract in its comments: `@expect` and the claims that pin its result (`@count`,
   `@cost`, `@count optimal`, and witnesses, or `@cautious` and `@query` claims where a full answer
   set is too large to write). A byte-exact vendored program without annotations (the curated clingo
   programs, the `vaelii-exact` transcriptions) is not edited: an authored scenario includes it and
   carries its contract. Every contract is checked with clingo 5.8.3 before it is committed, and
   annotations are never stripped. A program without a completed verdict, such as a case whose
   reference timed out, is an `unqualified` entry: it keeps its id and evidence, has no contract,
   stays out of qualified panels, and gains a contract only after a completed check.
6. **One copy of kr-domains.** The corpus holds exactly one copy of kr-domains, with its license and
   annotations: `validation/corpus/kr-domains/` (`sources/kr-domains/` at Stage B). It is byte-exact
   except for edits that bring its annotations to the elenctic syntax current when they are made; each
   such edit is recorded with the file, the bytes changed, the reason, the elenctic version and the
   file's original digest, and a refresh from a new kr-domains revision supersedes it. kr-domains
   itself is changed only by its owner. The cleaned copies in `examples/correctness/` are retired;
   campaigns run the one copy.
7. **Complete, and kept complete.** Every workload a campaign, panel or release record names has an
   id. A workload is identified by its panel and position, not by its case name: one case name can
   name several workloads (the 0.9.0 `series22` rows 17 and 18 both name
   `standalone/n-queens/variant-01.lp`, at different sizes). The index records, for each recorded
   panel position, the id of the workload it ran; case names and paths are search aliases only. A
   workload whose bytes are not in the tree is an `external` entry (0002 Ruling 4) when a hash of its
   program is recorded, and an `unresolved` entry, not runnable, when only a panel's manifest hash is.
   A workload with no id yet is registered first; only an id that existed is retired.
   `zetesis-corpus check` refuses: a tracked `.lp` file that no entry contains and that lies outside
   the declared exclusions (the crates' test fixtures and the byte-identity fixtures, which test code
   paths, and the teaching examples 0002 keeps in `examples/`); a program manifest that is not a source
   of the index; a recorded panel position with no id; and a graph instance outside rule 4.
8. **Amended.** This ruling amends 0002's Stage B layout (rule 3 inside its provenance trees;
   `instances/`), its Ruling 1 (rule 6 replaces the cleaned correctness tree), and 0017's import rules
   (an imported program follows rules 3 to 5).

## Consequences

- The corpus is readable, runnable and checkable with clingo and elenctic alone, on any platform.
- The run-time generation and amendment paths, their limits and their tests are removed with their
  callers; nothing is maintained in their place.
- The generated and reconstructed programs become a few short encodings over shared instances, and
  the graph problems can share graph instances, each scenario stating its own inputs.
- Ids: workloads with ids whose bytes change (the 94 correctness programs, the reconstructed programs)
  retire to their replacements under the index's retirement rule; workloads without ids (the
  generated cells) are registered, with their historical panel positions; the 0.9.0 report names
  resolve through the recorded positions and aliases.
- The solver work of 0.10.0 starts after the corpus is complete.

## 0.9.0 compatibility

Breaking for the measurement interfaces, under [0008](0008-preserve-0.9.0.md):
`performance::matrix::Workload::amended` and `Workload::generated`, `ConstantAmendment`, and the
`amendments` and `generated` cases of version 2 benchmark manifests stop working when the generation
and amendment paths are removed, in 0.10.0. Their replacement is a panel of corpus ids, whose sized
scenarios are files; `docs/book/examples/workload.rs` and the benchmarking manual change with them,
and the changelog and `docs/0.10.0/api-changes.md` record the break and the migration. The solver,
its library and the CLI's solving behaviour are not affected. `zetesis-validate`, `zetesis-bench`
and `zetesis test scalability` read the corpus by id; their populations and contracts are kept or
retired by id, never silently changed.

## Implementation notes

1. Each step is its own reviewed branch: this ruling and the corpus README's conventions; one
   kr-domains copy; the graph problems and instances; the generated programs; the external,
   unresolved and unqualified entries with the recorded panel positions and the completeness checks.
2. Every contract is checked with clingo 5.8.3: `scripts/check.sh oracle` runs elenctic over the
   corpus, leaving out `unqualified` entries; the portable gate runs `zetesis-corpus check`.

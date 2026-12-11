# 0018 An ASP corpus, filed by problem, complete before the 0.10.0 solver work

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
- Picked, on native `#const` policies: "this is fine, our corpus should be neutral in terms of feature
  support. We should be targettign the common items of both clingo and zetesis. when it comes to
  elenctic, it shuold be worth a double check if we cannot run it on all files in the corpus
  (obviously with the appropriate caveats)"
- Picked: "I would file program by the problem - that's a clearer taxonomy and seems like a good way
  to navigate the tree/corpus"; then, of a flat and a grouped layout, "I can accept your lean on (A)"
- Picked, on batches: "if we do want to run distinct \"test batches\" (e.g., correcntess vs.
  scalabilty) that can be handled by the test runner which should know which problems of the corpus
  comprise each named batch (e.g., via a manifest)"
- Picked, on contracts: "in a standalone it belongs with the encoding since there's no where else to
  put it. For an individual problem instance (e.g., the graph applied to a 3-coloring) I would have
  the contract there. If we want to have the graphs be written once, then an individual 3-coloring
  scenario would have an \"include\" for the domain model, and an \"include\" for the
  graph/instance/scenario and the contracts would be written there"
- Picked, on names: "I would have `corpus` as top-level. `domain` (or `problem`) for the our general
  encodings (e.g., blocks world, 3-coloring, tsp, etc.), then `instances`. As a sibling to
  `instances` we can have a `shared` (or a subdirectory of instances. The `shared` directory contains
  those items that are shared by scenarios but are POD (plain old data) - e.g., the graphs."
- Picked, on the renaming's effect on paths taken from kr-domains: "I have no objection to this
  renaming and this is not \"kr-domains\" this is a corpus that takes items from kr-domains. Whether I
  modify kr-domains is not germane to the discussion of zetesis"
- Picked, on the drafter's questions whether rule 6 covers clingo's and Vaelii's programs, whether
  the recast ruling may have another review, and whether the version 2 manifest forms may be removed
  without a 0.9.x deprecation release: "I approve of extending the ruling to the Vaelii and clingo
  corpus (and any others we choose to introduce later. We should have a clear means of adding new
  items to the corpus. You can do another astra review. I approve of (3)"

Meaning: the owner decided, in those messages: an ASP corpus with no run-time generators; programs
filed by problem in one flat level under a top-level `corpus/`, with domain models, instances, shared
plain data and standalone programs; contracts in standalone programs and in instances; named batches
read by the runner; the language common to clingo and zetesis; elenctic contracts in current syntax
on every file it can check; items taken from kr-domains, clingo, Vaelii or any later source as the
corpus's own copies; a clear means of adding items; the removal of the version 2 manifest forms
without a deprecation release; and completeness before the solver work. The names `domains/` and `standalone/`, the sibling placement of `shared/`,
and the rules below that state what a contract must contain and what `zetesis-corpus check`
refuses are the drafter's proposal for his confirmation.

## Context

[0002](0002-corpus-consolidation.md) consolidates the corpus under one manifest with stable ids, and
[0017](0017-corpus-index-and-linden-import.md) places the schema 3 index at
`validation/corpus/index.json`. The index covers 164 programs and the three in-tree 0.9.0 panels. The
corpus is not yet what these messages ask:

- Its programs lie in nine places (`examples/correctness/`, `examples/scalability/`,
  `examples/vaelii-*`, `validation/upstream/`, and others); `validation/corpus/` holds only the index,
  the schema 1 manifest and a copy of kr-domains.
- Campaigns build programs at run time: the 17 generated cells of `series22` and the generated
  programs of `typed65` (`Workload::generated`), and amended queens boards (`Workload::amended`
  rewrites a `#const` line). Their contracts are closed-form counts in code. None has an id.
- The 14 reconstructed Vaelii-shaped programs are generator dumps: one to five rules each among
  thousands of facts, no comments. The programs of one size share one graph, each with its own copy;
  `queens12` repeats a problem kr-domains has in six forms.
- Graphs are written four ways: kr-domains' `vertex/1`, `edge(X,Y,W)`, `start/1`; the reconstructed
  `node/1`, `edge(C,P)`, a `reach/1` seed; the Tseitin programs' `edge(E,U,V)`; and ground
  transcriptions in the `vaelii-exact` vertex covers.
- kr-domains is in the tree twice: annotated in `validation/corpus/kr-domains/` and with annotations
  removed in `examples/correctness/`. elenctic 1.1.0 with clingo 5.8.3 passes 93 of the 94 annotated
  programs; `send-money.lp` uses the retired `@model` tag. Run over the 164 indexed programs, elenctic
  checks none: every one is a file without a contract.
- Twelve 0.9.0 panels ran programs not in the tree. The 12 retained `cpu-0.8.0-manifests/` files do
  not have the digests the 0.9.0 release records for their panels. The release records 419 scheduled
  positions, 414 workload identities and two `unscheduled` Guerin entries with no verdict.
- clingo 5.8.3 refuses a second `#const` for a name an included file defines; zetesis does not admit
  `#const` policies (`[default]`, `[override]`).

## Ruling

1. **The corpus is ASP.** Every corpus program is an ASP file in the repository. A generator may
   produce a program once; the program is committed with its provenance (the generator, its
   parameters and the commit it ran at), and no generator runs when the corpus is used or is
   maintained afterwards. A contract computed in code becomes a contract in the file.
2. **The common language.** Corpus programs use only what clingo 5.8.3 and zetesis both admit. A size
   is set by a single `#const` in the instance; a domain model that varies in size declares none.
3. **One tree, filed by problem.** The corpus is the top-level `corpus/` directory:

   ```text
   corpus/
     README.md       conventions, layout, how to run
     index.json      ids, origins, licenses
     batches/        named batches: lists of ids
     licenses/       the licences of taken items
     domains/<problem>/variant-NN.lp
     instances/<problem>/variant-NN/NN-<name>.lp
     shared/<kind>/<name>.lp
     standalone/<problem>/variant-NN.lp
   ```

   - A **domain model** (`domains/`) holds a problem's rules and no data or contract; competing
     encodings of one problem are its variants.
   - An **instance** (`instances/`) is one situation of a problem: it includes its domain model and any
     shared data, states its own facts, and carries the contract. Every file in `instances/` runs.
   - **Shared data** (`shared/`) is plain facts that several instances include, such as a graph. It
     includes nothing, carries no contract and never runs alone.
   - A **standalone** program (`standalone/`) is self-contained: the encoding is the problem, and the
     contract is in the file.
   - Problems are one flat level, named for the problem stated (`graph-colouring`, `shortest-path`,
     `n-queens`). Programs that test a language feature rather than a problem are filed under the
     feature (`aggregates`, `pooling`). The README groups the problems for reading.
4. **One graph form.** A graph is `vertex/1` and `edge(X,Y,W)`, directed, with weight `W` (1 when the
   source is unweighted); a distinguished vertex is `start/1`. Node labels are `label(X,V)`. An edge
   named by an identifier is `incidence(E,U,V)`, never `edge/3`. Encodings that ignore weights read
   `edge(X,Y,_)`, so one graph in `shared/graphs/` serves every graph problem; each instance adds its
   problem's inputs (both endpoints for shortest path, a seed, a threshold).
5. **Contracts in the files.** Every instance and standalone program carries an elenctic contract in
   the syntax elenctic currently supports: `@expect` and the claims that pin its result (`@count`,
   `@cost`, `@count optimal`, and witnesses, or `@cautious` and `@query` claims where a full answer
   set is too large to write). Each is checked with clingo 5.8.3 before it is committed, and with
   zetesis. Annotations are never stripped. elenctic counts distinct shown answer sets; where a
   recorded count is of models whose displays coincide (optimal ties with one display), that
   multiplicity stays a native check beside the annotation, and the README says which count each
   states. A program without a completed verdict (a reference that timed out) is `unqualified`: it
   keeps its id and evidence, has no contract and is in no qualified batch until a check completes.
6. **Items taken from other sources are the corpus's copies.** Programs taken from kr-domains, clingo's
   tests, Vaelii's examples or any source added later are placed in the tree like any other and may be edited as the corpus
   needs: paths and include lines, annotations, a size moved from the domain model to the instance.
   Each records its origin in the index: the source, its revision, its path there, its licence, the
   digest of the bytes taken, and the edits made. One copy of each item is kept; the corpus does not
   keep a pristine copy beside an edited one. This replaces 0002 Ruling 4's byte-exact requirement for
   corpus programs and amends the contributor guide's line on byte-exact corpus sources to match. The
   sources themselves are changed only by their owners.
7. **Adding an item.** An item is added in one reviewed change, by one procedure, written in the
   corpus README:
   1. place its files under rule 3, in the problem's folder (a new problem gets a new folder), in the
      graph form of rule 4 where it is a graph;
   2. for a taken item, copy its licence to `licenses/` if it is new, and record its origin under
      rule 6;
   3. write its contract under rule 5, and check it with elenctic and clingo 5.8.3 and with zetesis;
   4. run `zetesis-corpus index`, which gives each new program an id and refuses a changed or vanished
      one;
   5. add its ids to the batches that should run it;
   6. run `zetesis-corpus check`, which must pass.
8. **Batches.** A batch is a named list of ids in its own file under `corpus/batches/`. It lists
   instances and standalone programs, not problems, since a problem's sizes differ by batch. The
   runner runs a batch by name; today's panels (correctness, corpus, scalability) become batches.
9. **Complete, and kept complete.** Every workload a campaign, batch or release record names has an
   id. A recorded panel position is an occurrence, looked up by panel and position, not by case name:
   one case name can name several workloads (the 0.9.0 `series22` rows 17 and 18 both name
   `standalone/n-queens/variant-01.lp`, at different sizes), and several occurrences can be one
   workload (the release's five recorded aliases). The index maps each occurrence to the id of the
   workload it ran, many to one, and agrees with the release's aliases; case names and old paths are
   search aliases. The release's `unscheduled` entries resolve to ids with their evidence. A workload
   whose bytes are not in the tree is `external` (0002 Ruling 4) when a hash of its program is
   recorded and evidence ties that hash to the run; otherwise it is `unresolved`, not runnable. A
   workload with no id is registered first; only an existing id is retired, and a retirement names
   its replacement explicitly where the path and the bytes both change, which the index verifies.
   `zetesis-corpus check` refuses: a tracked `.lp` file outside `corpus/` that the index does not
   list, unless it lies in a declared exclusion (the crates' test fixtures, the byte-identity fixtures
   and the teaching examples 0002 keeps in `examples/`); a file in `corpus/` the index does not list;
   a batch naming an unknown id; an instance without a contract; a recorded occurrence or unscheduled
   entry with no id; and a graph in `shared/graphs/` outside rule 4.
10. **Amended.** This ruling replaces 0002's Stage B layout with rule 3 and its Ruling 4 with rule 6
   for corpus programs, replaces its Ruling 5's panels in the index with rule 8's batches, moves
   0017's index to `corpus/index.json`, and makes 0017's imports follow rules 2 to 7.

## Consequences

- The corpus is one tree that can be read, run and checked with clingo and elenctic alone, on any
  platform; every runnable file carries its contract.
- The run-time generation and amendment paths, their limits and their tests are removed with their
  callers; nothing is maintained in their place.
- `examples/correctness/`, `validation/corpus/` with its schema 1 manifest and seal, and the
  programs' other old places leave the tree; their paths stay in the index as aliases.
- The generated and reconstructed programs become a few short domain models with instances over
  shared graphs.
- Ids: workloads whose bytes change retire to their named replacements; workloads without ids are
  registered with their historical panel positions; the 0.9.0 report names resolve.
- The solver work of 0.10.0 starts after the corpus is complete.

## 0.9.0 compatibility

Breaking for the measurement interfaces, under [0008](0008-preserve-0.9.0.md):
`performance::matrix::Workload::amended` and `Workload::generated`, `ConstantAmendment` and with it
the signature of `Workload::authored`, the `generated` cases of version 2 benchmark manifests and the
`amendments` field of their `authored` and `corpus` cases stop working when the generation and
amendment paths are removed, in 0.10.0. 0008 asks for a 0.9.x release that accepts both forms and
warns first; the owner decided to remove the manifest forms in 0.10.0 without one (his answer above),
as [0016](0016-rust-api-clean-break.md)'s route covers Rust interfaces only. The replacement is a batch of corpus ids; `docs/book/examples/workload.rs`, the benchmarking
manual, the changelog and `docs/0.10.0/api-changes.md` change with it. The solver, its library and
the CLI's solving behaviour are not affected.

## Implementation notes

1. Each step is its own reviewed branch: the tree, its README and the move of every program into it
   (ids kept where bytes are kept); the kr-domains items with current annotations; the graph problems
   and shared graphs; the generated programs; the third-party items with contracts; the external,
   unresolved and unqualified entries with the recorded occurrences and the completeness checks;
   batches in place of panels and campaign manifests.
2. `scripts/check.sh oracle` runs elenctic over the instances and standalone programs whose files are
   in the checkout and reports every other id (unqualified, unresolved, external not fetched)
   separately, never as passed; a timeout is undecided. Fetched external inputs are checked on a
   prepared host, as 0002 requires. The portable gate runs `zetesis-corpus check`.

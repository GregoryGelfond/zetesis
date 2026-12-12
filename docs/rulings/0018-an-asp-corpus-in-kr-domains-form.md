# 0018 An ASP corpus, filed by problem, complete before the 0.10.0 solver work

**Status:** Proposed. Drafted for the owner's confirmation. It binds nobody and is not implemented.

**Date:** 2026-12-11

## Decision

Card: none (typed)
Asked: none (typed)
Picked, 3:19 PM America/Chicago: "that's fine - the issue is that we need to have our corpus complete (to the best of our knowledge) before we proceed with the real \"meat\" of version 0.10.0. That does not mean the corpus can't/won't grow, but we need to have a clear means of not needing to backtrack/backfill"
Picked, 3:22 PM America/Chicago: "the corpus should not be comprised of \"code that's generated each tiem\", it shuold instead be comprised of ASP encodings of the various problems. this is (a) for transparency and clarity on the part of humans, (b) cross-platform transferability for others, and (c) provides our entire corpus a single \"thing to really run\" - the corpus runner, not a generator."
Picked, 3:22 PM America/Chicago: "it also has the added benefit of making all of the ASP code fully testable and maintainable by itself"
Picked, 3:24 PM America/Chicago: "this is important since you should notice that the corpus has the rough shape of an expansive kr-domains superset"
Picked, 3:28 PM America/Chicago: "if the corpus is also ASP-centered (as in doesn't have generators to build things each time), then we do not have to maintain any generators or check generator behavior on each platform"
Picked, 3:31 PM America/Chicago: "we have an opportunity to get this right so we shuld have this in the kr-domains style along with the rest of the corpus. Notice that for example agg1k has 4 items that aren't facts whcih would be factored, and teh graph itself would simply be an input/scenario. I suspect the others are shaped that way too. Also we shouldn't need a generated queens encoding since the kr-domains already has 6 distinct forms of n-queens"
Picked, 3:35 PM America/Chicago: "i accept this proposal, and the additions should fit cleanly inside the taxonomy/directory layout of the corpus as well"
Picked, 3:35 PM America/Chicago: "we also can generate/add the requried/reasonable sets of elenctic annotations so that elenctic can be used on the corpus"
Picked, 3:36 PM America/Chicago: "I'm not sure if we \"need\" to strip them since it makes the corpus \"auditable by the elenctic tool\""
Picked, 3:38 PM America/Chicago: "note that we shouldn't have duplicate's of kr-doamins within the corpus, but it's fine if the corpus contains a duplicate of kr-domains (does that make sense to you?)"
Picked, 3:44 PM America/Chicago: "we shuold fix the annotation to be updated with elenctic on our end - meaning that we don't touch kr-domains, I'll do that myself, but the versions we have in our corpus should use the correct and currently supported elenctic syntax"
Picked, 4:55 PM America/Chicago: "for the `#const ... [override].` item - this is fine, our corpus should be neutral in terms of feature support. We should be targettign the common items of both clingo and zetesis. when it comes to elenctic, it shuold be worth a double check if we cannot run it on all files in the corpus (obviously with the appropriate caveats)"
Picked, 5:02 PM America/Chicago: "I would file program by the problem - that's a clearer taxonomy and seems like a good way to navigate the tree/corpus"
Picked, 5:02 PM America/Chicago: "another note if we do want to run distinct \"test batches\" (e.g., correcntess vs. scalabilty) that can be handled by the test runner which should know which problems of the corpus comprise each named batch (e.g., via a manifest). what do you think?"
Picked, 5:05 PM America/Chicago: "I can accept your lean on (A)"
Picked, 5:10 PM America/Chicago: "when it comes to the contract of the expected result (for elenctic) in a standalone it belongs with the encoding since there's no where else to put it. For an individual problem instance (e.g., the graph applied to a 3-coloring) I would have the contract there. If we want to have the graphs be written once, then an individual 3-coloring scenario would have an \"include\" for the domain model, and an \"include\" for the graph/instance/scenario and the contracts would be written there I woudl think. again what am I missing?"
Picked, 5:13 PM America/Chicago: "i would change it a bit still. I would have `corpus` as top-level. `domain` (or `problem`) for the our general encodings (e.g., blocks world, 3-coloring, tsp, etc.), then `instances`. As a sibling to `instances` we can have a `shared` (or a subdirectory of instances. The `shared` directory contains those items that are shared by scenarios but are POD (plain old data) - e.g., the graphs. What do you think?"
Picked, 5:14 PM America/Chicago: "I have no objection to this renaming and this is not \"kr-domains\" this is a corpus that takes items from kr-domains. Whether I modify kr-domains is not germane to the discussion of zetesis"
Picked, 5:17 PM America/Chicago: "I approve of extending the ruling to the Vaelii and clingo corpus (and any others we choose to introduce later. We should have a clear means of adding new items to the corpus."
Picked, 5:17 PM America/Chicago: "I approve of (3)"
Picked, 5:42 PM America/Chicago: "in keeping with our aim of having single sources of truth, we need to ensure we adhere to this as well when it comes to zetesis-corpus add (and the various other commands/subcommands we have)"
Picked, 2026-12-12, before 9:52 AM America/Chicago: "I misread - the simplified names of `check`, `index`, `add`, `retire`, and `test BATCH` are fine and a clear win over what the present surface is"
Picked, 2026-12-12, before 9:54 AM America/Chicago: "I would amend the rule especially if we are adhering to our single source of truth and eliminating unneeded special cases"
Picked, 2026-12-12, before 10:00 AM America/Chicago: "I don't think we should spend time decoding clingo's tests. We imported them once into our corpus right? Once that's done faithfully we don't need to decode anymore and all additions we make should be in plain ASP. What am I missing?"
Picked, 2026-12-12, before 10:00 AM America/Chicago: "Provenance that we keep can simply be a comment that serves as a citation of the clingo test, we don't need to embed C++ decoding etc. in our toolset. Right?"
Picked, 2026-12-12, 10:00 AM America/Chicago: "so if we already have the citation we don' tneed to add the comment"
Picked, 2026-12-12, 10:03 AM America/Chicago: "i approve the cleanup"
Picked, 2026-12-12, before 10:14 AM America/Chicago: "for prime-sieve if the two variants are different we should have both since the differences could make for competing performance"
Picked, 2026-12-12, before 10:14 AM America/Chicago: "for n-queens we already decided not to use the Vaelli encoding since we added a means of overriding a constant value to zetesis"
Picked, 2026-12-12, before 10:19 AM America/Chicago: "I agree we shuold add the rest of the annotations so that we eliminate special cases. When it comes to the implementation we should check the zetesis API since I believe it provides a lot of what we'd use."
Meaning: operationalization by the 0.10.0 implementer, of messages typed on 2026-12-11 in answer to the implementer's survey of the corpus and its questions: an ASP corpus with no run-time generators; programs filed by problem in one flat level under a top-level `corpus/`, with domain models, instances, shared plain data and standalone programs; contracts in standalone programs and in instances; named batches read by the runner; the language common to clingo and zetesis; elenctic contracts in current syntax; items taken from kr-domains, clingo, Vaelii or any later source kept as the corpus's own edited copies; a stated procedure for adding items; one source for each fact, which the commands respect; the version 2 manifest forms removed in 0.10.0 without a deprecation release (the third question, "(3)"); and completeness before the solver work. The answer of 3:38 PM superseded one of 3:37 PM that allowed a second copy of kr-domains. The names `domains/` and `standalone/`, the sibling placement of `shared/`, and the rules below on what a contract contains and what `zetesis-corpus check` refuses are the implementer's drafting. The two answers of 2026-12-12 accept the implementer's proposed command surface for `zetesis-corpus` (`check`, `index`, `add`, `retire` and `test BATCH`, in place of `verify`, `verify-batch`, `compare`, `zetesis test corpus` and `zetesis-validate`), and amend rule 6: a source's own expectation, such as a clingo test assertion, is used once, when the item is taken, to write the copy's contract, and the index's origin record is the citation; nothing else of the source is kept. The answer of 9:54 AM first had `check` tie each copy to a retained excerpt; the later answers replaced that. The answer of 10:03 AM approves the implementer's cleanup: the index is the registry only (ids, program paths, origins, aliases and retirements), with no digests or include closures; the `index` command goes, leaving `check`, `add`, `retire` and `test BATCH`; an edited program keeps its id; runs seal the bytes they read; `check` requires the registry and the tree to agree, includes to reach only `domains/` and `shared/` and each such file to be used, licences to exist, batches to name live ids and every header contract to parse; and rule 10's panel, occurrence, `external`, `unresolved` and qualified-status items are to be revisited separately. The answers before 10:14 AM keep two competing prime sieves and retire the Vaelii n-queens program, whose board size is a `#const` override of a kr-domains encoding. The answer before 10:19 AM has zetesis's header reader read every claim elenctic defines, including `@query`, built on what zetesis and themelios already provide.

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
   keeps its id and evidence, has no contract and is in no qualified batch until a check completes. A per-file check runs elenctic
   with `--root corpus`, since an instance includes files from `domains/` and `shared/`.
6. **Items taken from other sources are the corpus's copies.** Programs taken from kr-domains, clingo's
   tests, Vaelii's examples or any source added later are placed in the tree like any other and may be edited as the corpus
   needs: paths and include lines, annotations, a size moved from the domain model to the instance.
   Each records its origin in the index: the source, its revision, its path there, its licence, the
   digest of the bytes taken, and the edits made. One copy of each item is kept; the corpus does not
   keep a pristine copy beside an edited one. Where the source states its own expectation, as clingo's
   test assertions do, that expectation is used once, when the item is taken, to write the copy's
   contract. The origin record is the item's citation; nothing else of the source is kept. This replaces 0002 Ruling 4's byte-exact requirement for
   corpus programs and amends the contributor guide's line on byte-exact corpus sources to match. The
   sources themselves are changed only by their owners.
7. **Adding an item.** An item is added in one reviewed change, by one procedure, written in the
   corpus README:
   1. confirm that the source's licence permits redistribution and editing and is compatible with
      zetesis's MIT licence ([0003](0003-license-mit.md)); if not, the item is an `external` entry and
      is not copied;
   2. place its files under rule 3, in the problem's folder (a new problem gets a new folder), in the
      graph form of rule 4 where it is a graph;
   3. for a taken item, keep its source's licence and copyright notice in `licenses/`, one file per
      source even where two sources share a licence;
   4. write its contract under rule 5, and check it with elenctic (`--root corpus`), clingo 5.8.3 and
      zetesis;
   5. register it with `zetesis-corpus add`, which takes the origin fields of rule 6 as arguments and
      writes the new ids and origins to the index's registry;
   6. add its ids to the batches that should run it;
   7. run `zetesis-corpus check`, which must pass.
8. **Batches.** A batch is a named list of ids in its own file under `corpus/batches/`. It lists
   instances and standalone programs, not problems, since a problem's sizes differ by batch. A batch
   also records its execution profile, or names a versioned one: the process and cooperative time
   limits, threads and other settings under which a timeout counts, so that one batch gives one
   verdict on one input. The runner runs a batch by name; today's panels (correctness, corpus,
   scalability) become batches with the profiles their manifests recorded.
9. **One source for each fact.** Each fact about the corpus is stated in one place; anything else
   that shows it is derived from that place and checked against it, never edited by hand:

   | Fact | Its one source |
   | --- | --- |
   | a program | its ASP file |
   | its expected result | the elenctic contract in that file (and the native multiplicity check of rule 5) |
   | ids, aliases, retirements, origins | the index's registry |
   | a licence and notice | its file in `licenses/`, which an origin names by path |
   | batch membership | the batch's file in `batches/` |
   | execution settings | a versioned profile, which a batch names |
   | the graph form | the README's statement of rule 4, which `check` enforces |
   | recorded 0.9.0 occurrences | the release records, read in place |

   The index is the registry and holds nothing derived from the files: no file digest, include
   closure, batch, panel or contract digest. An edited program keeps its id; a run seals the bytes it
   reads. ASP files carry no origin comments. A contract stated in code moves into its file and leaves
   the code. Each command writes only the facts it owns: `add` and `retire` write the registry;
   `check` writes nothing. `add`, `check` and the batch loader find a program's files through one
   definition of its include closure, so no fact is computed two ways.
10. **Complete, and kept complete.** *Open: the owner's answer of 2026-12-12, 10:03 AM, leaves this
   rule's panels, occurrences, `external`, `unresolved` and qualified status to be revisited
   separately; what `check` refuses today is stated at the end of this rule.* Every workload a
   campaign, batch or release record names has an
   id. A recorded panel position is an occurrence, keyed by its release record, panel and position, not by
   case name, so that two records of one panel (0.8.0 and 0.9.0 `reported-default-120s`) stay apart:
   one case name can name several workloads (the 0.9.0 `series22` rows 17 and 18 both name
   `standalone/n-queens/variant-01.lp`, at different sizes), and several occurrences can be one
   workload (the release's five recorded aliases). The index maps each occurrence to the id of the
   workload it ran, many to one, merging occurrences only where the evidence shows the same bytes, and
   agrees with the release's aliases; case names and old paths are
   search aliases. The release's `unscheduled` entries resolve to ids with their evidence. A workload
   whose bytes are not in the tree is `external` (0002 Ruling 4) when a hash of its program is
   recorded and evidence ties that hash to the run; otherwise it is `unresolved`, not runnable. A
   workload with no id is registered first; only an existing id is retired, and a retirement names
   its replacement explicitly where the path and the bytes both change, which the index verifies.
   Catalog completeness (every workload has an id) and runnable completeness (its program is in the
   checkout, or fetched and verified) are reported separately. A workload of a 0.9.0 panel that
   [0009](0009-performance-mandate.md) needs for the fresh baseline and that is `unresolved` blocks that
   baseline unless the owner records an exception for it.
   `zetesis-corpus check` writes nothing, runs no solver and refuses: a runnable program in `corpus/`
   that no id names, and an id that names no program; an include of anything but a file under
   `domains/` or `shared/`, a domain or shared file no program includes, and one with no origin
   record; a header contract that does not parse, and an annotation in an included file; a taken item
   whose licence is not a file under `licenses/` or whose recorded taken digest is not a SHA-256; a
   batch that names an id that is not live; and a registry that does not parse. The README, index,
   batches and licences are validated as metadata, not as programs.
11. **Amended.** This ruling replaces 0002's Stage B layout with rule 3 and its Ruling 4 with rule 6
   for corpus programs, replaces its Ruling 5's panels in the index with rule 8's batches, gives each corpus fact one source under rule 9, moves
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
- The solver work of 0.10.0 starts after the corpus is complete: every workload has an id, and every
  workload the fresh baseline needs is runnable or has the owner's recorded exception.

## 0.9.0 compatibility

Breaking for the measurement interfaces, under [0008](0008-preserve-0.9.0.md):
`performance::matrix::Workload::amended` and `Workload::generated`, `ConstantAmendment` and with it
the signature of `Workload::authored`, the `generated` cases of version 2 benchmark manifests and the
`amendments` field of their `authored` and `corpus` cases stop working when the generation and
amendment paths are removed, in 0.10.0. 0008 asks for a 0.9.x release that accepts both forms and
warns first; the owner decided to remove the manifest forms in 0.10.0 without one (his answer above), as
[0016](0016-rust-api-clean-break.md)'s route covers Rust interfaces only. The replacement is a batch of corpus ids; `docs/book/examples/workload.rs`, the benchmarking
manual, the changelog and `docs/0.10.0/api-changes.md` change with it. The solver, its library and
the CLI's solving behaviour are not affected.

## Implementation notes

1. Each step is its own reviewed branch, and a branch that moves or edits a program also migrates, in
   that branch, every reader and seal of it (the schema 1 manifest and its seal, the byte-identity
   harness, the curated loader, the campaign manifests), so that no gate reads a stale path or is
   weakened in between: the tree, its README and the move of every program into it
   (ids kept where bytes are kept); the kr-domains items with current annotations; the graph problems
   and shared graphs; the generated programs; the third-party items with contracts; the external,
   unresolved and unqualified entries with the recorded occurrences and the completeness checks;
   batches in place of panels and campaign manifests.
2. `scripts/check.sh oracle` runs elenctic over the instances and standalone programs whose files are
   in the checkout and reports every other id (unqualified, unresolved, external not fetched)
   separately, never as passed; a timeout is undecided. Fetched external inputs are checked on a
   prepared host, as 0002 requires. The portable gate runs `zetesis-corpus check`.
3. Until zetesis's header reader reads every elenctic claim: a taken item's `@query` claim is written
   as the equal `@answer-set` claim and recorded as an edit (einstein-riddle, which stays out of the
   `correctness` batch until it takes its kr-domains form), and an item whose claim has no such equal
   (the kr-domains prime sieve) waits for the reader. elenctic cannot write an empty
   answer set; a program that has one states it through `@count` and a comment. The campaign manifests
   under `examples/` still repeat the contracts now in the headers, and seal the bytes, until batches
   replace them (rule 8).

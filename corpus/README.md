# The ASP corpus

Every program zetesis is checked and measured against, as plain ASP files.
Each program carries its expected result in its own header, so the corpus
can be read, run and checked with clingo and elenctic alone. The rules are
those of [ruling 0018](../docs/rulings/0018-an-asp-corpus-in-kr-domains-form.md).

## Layout

```text
corpus/
  README.md       this file
  index.json      the registry: ids, origins, aliases and retirements
  batches/        named lists of ids, each with its execution profile
  licenses/       the licences of taken items, one file for each source
  domains/<problem>/variant-NN.lp
  instances/<problem>/variant-NN/NN-<name>.lp
  shared/<kind>/<name>.lp
  standalone/<problem>/variant-NN.lp
```

- A **domain model** (`domains/`) holds a problem's rules and no data or
  contract. Competing encodings of one problem are its variants.
- An **instance** (`instances/`) is one situation of a problem. It includes
  its domain model and any shared data, states its own facts and carries the
  contract. Every file in `instances/` runs.
- **Shared data** (`shared/`) is data that several instances include, such
  as a graph: plain facts, or the rules of a family whose size is a constant
  that each including instance sets with `#const`. It includes nothing, carries no
  contract and never runs alone.
- A **standalone** program (`standalone/`) is self-contained: the encoding is
  the problem, and the contract is in the file.

Problems are one flat level, named for the problem stated. Programs that
test a language feature rather than a problem are filed under the feature:

| Group | Problems |
| --- | --- |
| Routing and scheduling | `equality-generalized-tsp`, `shortest-path`, `task-allocation`, `traveling-salesman` |
| Graphs | `ancestor-count`, `clique`, `dominating-set`, `graceful-graphs`, `graph-colouring`, `hamiltonian-cycle`, `hamiltonian-path`, `independent-set`, `labelled-edge-join`, `maximum-flow`, `ramsey-graphs`, `reachability`, `same-generation`, `stratified-reachability`, `transitive-closure`, `unreachability`, `vertex-cover` |
| Puzzles | `draw-poker`, `einstein-riddle`, `mastermind`, `n-queens`, `send-money`, `sudoku` |
| Planning | `blocks-world`, `bridge-crossing`, `missionaries-and-cannibals`, `wolf-goat-cabbage` |
| Small models | `boarding`, `company-control`, `dark-rooms`, `deposits`, `exact-payment`, `offers-and-bids`, `one-lamp-off`, `own-grandpa`, `packing`, `weight-limit` |
| Combinatorics and arithmetic | `bin-packing`, `equal-sum-partition`, `knapsack`, `numerical-three-dimensional-matching`, `parity`, `perfect-numbers`, `permutation-pattern-matching`, `pigeonhole`, `prime-sieve`, `subset-sum` |
| Quantified and hard classes | `satisfiability`, `strategic-companies`, `tseitin`, `two-qbf`, `xor-chain` |
| Language features | `aggregates`, `assignment-aggregates`, `choice-rules`, `conditional-literals`, `constant-literals`, `disjunction`, `facts`, `free-atom`, `head-aggregates`, `integrity-constraints`, `interval-solving`, `optimization`, `pooling`, `projection`, `self-defeating-rule`, `unsupported-atom`, `vacuous-rule`, `weight-constraints` |

A graph is `vertex/1` and `edge(X,Y,W)`, directed, with weight `W` (1 when
the source is unweighted); a distinguished vertex is `start/1`. Node labels
are `label(X,V)`, and an edge named by an identifier is `incidence(E,U,V)`.
Encodings that ignore weights read `edge(X,Y,_)`.

Programs use only what clingo 5.8.3 and zetesis both admit. A size is set by
one `#const` in the instance or standalone program.

## Contracts

The leading comment block of an instance or standalone program states its
expected result in elenctic's syntax: `@expect sat` or `@expect unsat`, then
the claims that pin it, such as `@count`, `@cost`, `@count optimal`,
`@answer-set` witnesses, or `@cautious` claims where a full answer set is too
large to write. A domain model or shared file carries no annotations.
Annotations are comments to a solver and are never stripped.

elenctic counts distinct shown answer sets, and zetesis's checker reads
`@count` the same way. Where a program's optimal ties share one display, the
multiplicity is a native check beside the annotation.

Check one program with elenctic from the repository root:

```sh
elenctic test --root corpus corpus/standalone/n-queens/variant-01.lp
```

The 24 programs taken from clingo's tests are the `curated` batch. Their
contracts were written once, when they were taken, from clingo's own test
assertions, and confirmed with clingo 5.8.3, elenctic and zetesis; the origin
record of each cites the test it came from. Three of them have an empty
answer set, which no `@answer-set` claim can write; their `@count` includes
it and a comment says so.
Two of them, `standalone/graceful-graphs` and `standalone/graph-colouring`,
state a graph in clingo's own predicates. They are kept as clingo wrote
them, as tests of the language, and are the one exception to the graph form.
The same two problems are in the graph form under `domains/`: graceful
graphs, and graph colouring as variant 05.

## Ids and the index

Each program has an id: its path without `corpus/` and `.lp`, such as
`standalone/n-queens/variant-01`. A path once used is not used again for a
new program; a collision takes `~2`, `~3` and so on. `index.json` is the
registry: ids, origins, aliases (the old paths and names of a program) and
retirements, and the origin of each domain model and shared file, which has
no id. Only `zetesis-corpus add` and `zetesis-corpus retire` write it. It
records nothing derived from the files: an edited program keeps its id, and
a run seals the bytes it reads.

A taken item's origin names its source, the revision, its path there, its
licence file in `licenses/`, the digest of the bytes taken and the edits
made. ASP files carry no origin comments.

## Batches

A batch is a named list of ids in `batches/<name>.json`, with the profile its
runs are judged under (the process time limit and the output ceiling). It
lists instances and standalone programs. `correctness` holds every program
taken from kr-domains except `einstein-riddle`: its `@query` claim is
written as an equal `@answer-set` claim until zetesis reads `@query`, and it
joins the batch in its kr-domains form then (ruling 0018, implementation
note 3).

`planning` holds the planning suite: the blocks world, missionaries and
cannibals, the bridge crossing and the wolf, the goat and the cabbage. Its
instances find a plan, show that none exists within a horizon, and verify a
given plan, stated as facts. Four of its cases are in `large`.

`linden` holds the programs taken from linden's corpus, 266 cases over 41
problems, but for the seven of them that are in `large`. linden's other 95
cases are its copies of the kr-domains programs
already here and were not taken twice. Its unweighted graphs were given the
graph form above; each case's family of answer sets was compared with the
original's under clingo 5.8.3.

`large` holds the 21 cases of the corpus that zetesis does not decide
within the profile the batches share, with one solver worker thread, which
is the runner's default: a run of each stopped at the deadline or at a
budget before a verdict, and reported it as inconclusive. With more worker
threads some of them are decided.
That run establishes nothing about their answers. They are kept apart so
that every case of `linden` and `planning` has a verdict, and they are held
for measurement.

`panel` holds unsatisfiable cases for timing, of families whose size is a
constant: two sizes of each, fixed by measurement with zetesis 0.9.0. How
they were chosen, and the measurements, are in
[the panel's note](../docs/0.10.0/panel-sizes.md). Seven of its cases are in
`large`.

`comprehensive` holds every program of the registry, those of `large`
included. `zetesis-corpus check` holds it to the registry, so a program that
is added without it fails the check.

A run of a batch reads only the batch's programs and their includes, and
seals the bytes it reads.

## Adding a program

One reviewed change, in this order:

1. Confirm that the source's licence permits redistribution and editing and
   is compatible with zetesis's MIT licence. If not, the program is not
   copied.
2. Place its files under the layout above, in the problem's folder; a new
   problem gets a new folder. Write a graph in the graph form.
3. For a taken program, keep the source's licence and copyright notice in
   `licenses/`, one file for each source.
4. Write its contract, and check it with elenctic (`--root corpus`), clingo
   5.8.3 and zetesis.
5. Register it:

   ```sh
   zetesis-corpus add --kind authored corpus/standalone/<problem>/variant-NN.lp
   ```

   A taken program uses `--kind taken` with `--upstream`, `--revision`,
   `--source-path`, `--license`, `--taken-sha256` and one `--edit` for each
   edit; a generated one uses `--kind generated` with `--generator`
   (`zetesis-corpus add --help` lists them). A program that replaces another,
   or one moved to a new place, takes `--replaces <old id>` and `--reason`,
   which retires the old id with a link to the new one. A new domain or shared file is given to `add` the
   same way, with its own origin; it gets no id.
6. Add its id to `comprehensive`, and to the other batches that should run
   it.
7. Run `zetesis-corpus check .`, which must pass.

An edited program needs no change to the registry. To remove a program,
delete its files and run `zetesis-corpus retire --reason <text> <id>`. A
retired id keeps its aliases, so old reports still resolve.

## Checking the corpus

```sh
zetesis-corpus check .    # the registry and the tree agree; writes nothing
```

`check` runs no solver. It refuses:

- a runnable program that no id names, and an id that names no program;
- an include of anything but a file under `domains/` or `shared/`, a domain
  or shared file that no program includes, and one without an origin record;
- a header contract that does not parse, and an annotation in an included
  file;
- a taken item whose licence file is missing under `licenses/`, or whose
  recorded taken digest is not a SHA-256;
- a batch that lists an id that is not live, an absent batch
  `comprehensive`, and a live id that `comprehensive` does not list (it
  names ten and counts the rest);
- a registry that does not parse.

A program that is gone is retired with `retire`, or registered at its new
place with `add --replaces`.

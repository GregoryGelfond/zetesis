# 0019 Formal verification after 0.10.0: from a certifying solver to a verified one

**Status:** Proposed. Drafted for the owner's confirmation. It binds nobody and is not implemented. The owner
directed this addendum and gave the ten statements in the Decision. He has not yet read the text below them.

**Date:** 2026-12-13

## Decision

Card: none (typed)
Asked: none (typed)
Picked, 5:26 PM America/Chicago: "a. note on the lean - if iron can provide lean proofs that meet "linden's proof" floor in terms of human readability then that is an ideal"
Meaning: operationalization by Zetesis Architect: stated about iron, applied here to zetesis as drafting for
the owner's confirmation. The human readability of linden's Lean proofs is the reference bar for zetesis's
proofs, as an ideal. It is not a gate (Ruling 8).

Card: none (typed)
Asked: none (typed)
Picked, 5:28 PM America/Chicago: "My ideal is to have a pair of formally verified ASP solvers - iron and zetesis (which ultimately will be replaced by linden) whose lean proofs would be approved by Michael Gelfond, Edsger Dijkstra, Donald Knuth, and Leslie Lamport"
Meaning: operationalization by Zetesis Architect: this is the north star. The end state is two solvers, iron and
zetesis, each formally verified in Lean. zetesis is replaced by linden in the end, so every step must make that
handoff easier and none harder (Ruling 1). The four names set the standard of rigor and readability to aim at.
No one is asked to review, and the ruling does not claim their approval (Ruling 8).

Card: none (typed)
Asked: none (typed)
Picked, 5:30 PM America/Chicago: "you can have the zetessi architect add the addendum and instruct have it note that we can do clean imports/rewrites of the linden proofs for zetesis where applicable and for the post 0.10.0 work we can actually have the push be to formally verify zetesis (assuming the performance and code quality/simplicity metrics have been met etc.)"
Meaning: operationalization by Zetesis Architect: this ruling is the addendum. It records three points. First,
zetesis may import linden's Lean proofs cleanly, or rewrite them, where they apply (Ruling 6). Second, the
main push after 0.10.0 is to formally verify zetesis (Rulings 3 to 5). Third, that push starts only when the
performance and the code quality and simplicity metrics are met (Ruling 7). The owner's "etc." is read as the
repository's other standing gates. That reading is the drafter's, and the owner may override it.

Card: none (typed)
Asked: none (typed)
Picked, 5:46 PM America/Chicago: "complexity and duplicate code should be "eliminated as much as feasible/reasonable" - that's part of the aim for version 0.10.0 in addition to the performance metrics. prior version accumulated too much tech debt and cruft so a broad "simplification" is in order (and is also covered for example in some regard by phase 2) but it is an aim - also it's why zetesis work has license to cleanup themelios as well"
Meaning: operationalization by Zetesis Architect:
1. For 0.10.0, reducing complexity and duplicate code is an aim alongside the performance metrics, pursued
   as much as feasible and reasonable. CRAP below 10 for new or changed functions and the 0.8 duplicate-pair
   rank are targets for 0.10.0, not hard gates (Ruling 7).
2. A broad simplification is in scope for 0.10.0, and the packet's phase 2 already covers part of it. This
   adds no new phase and no new work package. It sets the bar that phase 2 and the cleanup work aim at.
3. For the gate after 0.10.0, the code quality and simplicity condition counts as met when the targets are
   met, or when each remaining function above CRAP 10 and each duplicate pair at rank 0.8 or above is listed
   with a one-line reason that removing it is infeasible or unreasonable (Ruling 7).
4. zetesis work may clean up themelios as part of this simplification. This is a license, not a duty. A change
   to themelios still goes through themelios's own repository process and gate (Ruling 7).
5. This aim supplements the direction of [0012](0012-cleanup-and-optimization.md), "smaller and no slower".
   0012 is not edited.

Superseded in part by the 6:17 PM card: CRAP below 10 and the 0.8 duplicate rank are hard gates for all code; the one-line-reason escape is withdrawn.

Card: none (typed)
Asked: none (typed)
Picked, 5:46 PM America/Chicago: "the aim is again for zetesis to be a flagship next-gen ASP solver"
Meaning: operationalization by Zetesis Architect: zetesis's overall aim is to be a flagship next-generation ASP
solver. The performance metrics, the simplification aim for 0.10.0, and the formal-verification push after
0.10.0 all serve that aim. It adds no new gate or work package.

Card: none (typed)
Asked: none (typed)
Picked, 6:01 PM America/Chicago: "one thing to consider for the Lean work for both zetesis and iron - once both of the primary aims have been achieved, i intend to have dedicated "lean verification" pushes and cleanup of the proofs so that they can be seen as "from the BOOK""
Meaning: operationalization by Zetesis Architect: the two primary aims are (1) the performance and
simplification aims and (2) the formal-verification push, from the certifying stage (certifying solver) through the verified stage
(verified implementation). Once both are achieved, a dedicated later stage follows: Lean verification pushes
and proof cleanup, so that the proofs read as "from the BOOK" in the readability sense already recorded as an
ideal (Ruling 8). That stage is not scheduled, and it adds no gate to 0.10.0 or to the certifying and verified stages. iron records
the same stage, with matching terms. The reading of "both of the primary aims" as these two is the drafter's,
and the owner may override it.

Card: none (typed)
Asked: none (typed)
Picked, 6:15 PM America/Chicago: "the verification push is post version 0.10.0 - it will be a dedicated focus for version 0.11.0"
Meaning: operationalization by Zetesis Architect: the formal-verification push, the certifying stage and then toward
the verified stage, is the dedicated focus of zetesis 0.11.0. It opens at the release boundary, after 0.10.0 ships, and
not at a milestone of 0009. This answers open item 1 as it stood before this record. The S and R ratios of 0009
stay among the gate metrics, but they do not decide when the push opens. The 5:30 PM condition still holds:
the push proceeds when 0.10.0's performance and simplicity aims are met, as Ruling 7 defines that: the aims
are met when Ruling 7's gates pass. 0.10.0's scope is unchanged. This record does not
schedule the verified stage or the proof-refinement stage within 0.11.0.

Card: none (typed)
Asked: none (typed)
Picked, 6:16 PM America/Chicago: "zetesis 0.10.0 shuold be held to the ub-mode standards and given it's aims of being flagship and mission critical we should do mutation testing"
Meaning: operationalization by Zetesis Architect: zetesis 0.10.0 is held to the ub-mode standard. Mutation
testing gates 0.10.0 under the team mutation rule: the survivors list holds only true survivors, every
undecided mutant is re-run alone, and the gate fails on anything still undecided. The owner named no numeric
kill-rate threshold, and none is set (Ruling 7). This reading is the drafter's, and the owner may override it.

Card: "For zetesis 0.10.0, are CRAP under 10 and the 0.8 duplicate rank hard gates?", 2026-12-13 6:17 PM America/Chicago
Asked: For zetesis 0.10.0, are CRAP under 10 and the 0.8 duplicate rank hard gates? Options: "Hard for new or changed code, target for untouched legacy (recommended)" / "Hard gates for all code" / "Targets only, as far as feasible"
Picked: "Hard gates for all code"
Meaning: operationalization by Zetesis Architect: CRAP < 10 for every function and no duplicate pair at rank
0.8 or above are hard gates for zetesis 0.10.0, across all code, legacy included. This supersedes the "targets,
not gates" reading of the 5:46 PM record and removes the one-line-reason escape. The 5:46 PM broad-simplification
aim and the themelios license still stand.

Card: none (typed)
Asked: none (typed)
Picked, 6:18 PM America/Chicago: "we are using hardgates for all code since this effort is intended to do cleanup of the existing codebase"
Meaning: operationalization by Zetesis Architect: this is the owner's reason for the 6:17 PM pick. Legacy code
is in scope because 0.10.0 is a cleanup of the existing codebase, so the hard gates apply to it. It adds no new
rule.

## Context

**Where zetesis stands.** The repository does not claim a verified solver, and this ruling does not either.

- The README states that the Lean library proves stated semantic laws, not end-to-end correctness of the
  implementation ([README.md](../../README.md), "Status and license").
- [proofs/README.md](../../proofs/README.md), "Verification boundary", says the library does not yet formally
  verify the complete solver. Source-to-ground correspondence, concrete atom and formula representations,
  Rust and WGSL execution, and resource, cancellation and output behavior remain open.
- [AGENTS.md](../../AGENTS.md) says the same from the contributor's side: existing Lean laws do not establish
  complete Rust or shader correctness. CPU checks do not qualify a GPU.
- [correctness.md](../book/lean/correctness.md) is a proof plan, not a claim of end-to-end verification. It
  states five conclusions to prove (answer soundness, complete enumeration, inconsistency, optimization,
  observation and failure) and orders five milestones. [correspondence.md](../book/lean/correspondence.md)
  lists, layer by layer, which correspondences are still owed.

**Charon and Aeneas.** Two refinement packages already extract actual Rust into Lean with Charon and Aeneas.

- [refinement/membership](../../refinement/membership/README.md) proves one property of the extracted body of
  `Interpretation::contains`: the packed-membership read. Its pins are in
  [provenance.json](../../refinement/membership/provenance.json). It does not prove the complete reduct
  checker, grounding, candidate enumeration or WGSL execution.
- [refinement/evaluation](../../refinement/evaluation/README.md) connects finite completed public calls of the
  CPU scalar reference checker to the Ferraris answer-set definition. The scope is one candidate of one finite
  ground formula theory, under explicit library, runtime and extraction contracts. Its retained native
  extraction predates the numeric-row constructors and still names the old cancellation crate, so it does not
  cover the current Rust entrypoints there. The package's own text says that refreshing hashes would not
  qualify them. The native record is [native-provenance.json](../../refinement/evaluation/native-provenance.json).
- The Aeneas and Lean checks of the membership package are optional, and only its Rust harness takes part in
  the ordinary gates. The evaluation package is built separately. The library builds with Lean 4.33.1
  ([proofs/lean-toolchain](../../proofs/lean-toolchain)). The membership package builds with Lean 4.31.0
  ([lean-toolchain](../../refinement/membership/lean-toolchain)), and the two toolchains are never mixed.
  The recorded extraction ran on AArch64 macOS.

**What already protects readability.** [proofs/STYLE.md](../../proofs/STYLE.md) sets the library's proof-writing
standard. It cites Lamport's structured proofs, Knuth's literate programming and Dijkstra's constructive
approach to program correctness as its basis. Three of the four named reviewers are therefore already the
library's stated method. This ruling adds no new readability rule.

**A stale proof is the lesson in the repository.** An extraction proves a statement about the source it was
taken from. The native extraction above went out of date when the Rust changed. A verification program that
starts while the code is still being reshaped pays for each proof again. 0.10.0 is a cleanup and optimization
pass ([0012](0012-cleanup-and-optimization.md)) that will move code. That is why the push waits for the
metrics in Ruling 7.

**The two solvers.** iron runs a parallel program under the same terms. This ruling states zetesis's side. A
separate amendment states iron's.

## Ruling

### 1. North star and handoff

The goal is the Decision's: a pair of formally verified solvers, iron and zetesis, with zetesis replaced by
linden in the end. zetesis is built for that handoff.

- What may carry over to linden is the specification layer and the checker's interface. The
  specification layer is the semantic definitions and laws about the program, the reduct and the answer sets.
  It does not mention zetesis's Rust types, so it can move.
- The refinement layer is specific to zetesis's Rust. It is not expected to move. It ends
  with zetesis, and no semantic fact may live only there.
- Every verification step must leave the interfaces stable. Proofs and the corpus stay zetesis's own, and
  linden is a read-only reference. [0002](0002-corpus-consolidation.md) Ruling 3, no shared corpus with linden,
  governs any relationship between the corpora, as amended by ruling 0017 if it is accepted. A step that makes the
  migration harder needs its own ruling first.
- Nothing in this program changes, or asks for a change to, linden. Ruling 6 states the rules.

### 2. The fundamental objects and the questions

The objects are a program `P`, the answer sets of `P` as the reduct defines them
([0010](0010-standing-bar.md) Ruling 4, single source of truth), and the solver's outputs for `P`. The
reduct is the only definition of membership.

The questions are the same at every stage. What is proved about each object, and by whom? Who proves it is
either a checker or the implementation itself.

| Object | Question | Certifying stage: proved of the checker | Verified stage: proved of the implementation |
| --- | --- | --- | --- |
| A published answer `M` | Is `M` an answer set of `P`? | An accepted certificate implies it | Every published answer is one |
| The retained family | Is it exactly the world view of `P`? | An accepted completeness certificate implies it | A completed enumeration retains exactly that family |
| An inconsistency result | Does `P` have no answer set? | An accepted refutation certificate implies it | The solver reports it only for complete original search |
| A proved optimum | Is no answer of `P` better? | An accepted optimality certificate implies it | The solver reports it only when that holds |
| A displayed or failed run | Is a projection, a stop or a fault kept distinct from these claims? | The checker's input says which claim is made | Cancellation, limits and output errors never become one of the claims above |

The five rows are the five conclusions of [correctness.md](../book/lean/correctness.md). That chapter owns
their statements. This ruling owns only the two stages.

### 3. Terms, shared with iron

These words mean exactly this in zetesis's documents and rulings. Nothing weaker may use them.

The stages of this ruling have semantic names. The certifying stage is the first stage, a certifying solver.
The verified stage is the second, verification of the implementation. The proof-refinement stage is the later stage
described after Ruling 5. The certifying and verified stages correspond to options (B) and (C) in iron's plan, with
the same terms. These names avoid the release-stage names of 0008.

- **Certificate.** Evidence that a solver emits with an output so that a checker can validate that output
  without rerunning the search.
- **Certified result.** An output together with its certificate, accepted by a checker that is proved in Lean
  to accept only true claims. "Certified" says nothing about the solver that produced the result.
- **Certifying solver.** A solver whose outputs come with certificates. It is not itself proved correct.
- **Verified.** Reserved for the verified stage. A component is verified when the implementation, as extracted from the
  Rust source at a named revision, is proved in Lean to meet its specification within a stated boundary. The
  Lean library's laws, tests, oracle comparisons and the certifying stage are not verification of the implementation, and
  documents must not call them that.

iron's amendment is drafted separately under the same terms. While this ruling is Proposed, its wording may
be aligned to iron's. After acceptance a difference between the two is settled by a later ruling.

### 4. The certifying stage: a certifying solver

Start here. zetesis stays an unverified search engine whose results are checked. The checker is Lean. None of
the solver's Rust is part of what the checker trusts.

- **What is proved.** A Lean-proven checker validates certified results against the reduct definition. The
  proof says that acceptance implies the claim in the table of Ruling 2.
- **Shared names.** iron and zetesis use two names for the same two things. `IsStableModel` is the Lean
  predicate that a set of atoms is a stable model of a program. `check_answer_set` is the checker that decides
  it. zetesis's library already has equivalents, and this ruling renames nothing. The mapping is:

  | Shared name | zetesis declaration | What it is |
  | --- | --- | --- |
  | `IsStableModel` | `Zetesis.Ferraris.Stable` ([Ferraris.lean](../../proofs/Zetesis/Ferraris.lean)) | An interpretation models the original theory and no proper subset models its frozen reduct. This is the definition of record for formula theories. |
  | `IsStableModel`, program form | `Zetesis.Semantics.Stable` ([Semantics.lean](../../proofs/Zetesis/Semantics.lean)) | The same notion for rule programs. `NormalFerraris.answer_set_iff` proves the two agree. |
  | `check_answer_set` | `Zetesis.FiniteMembership.check` ([FiniteMembership.lean](../../proofs/Zetesis/FiniteMembership.lean)) | The executable Lean checker. `check_iff_answer_set` proves that it returns true exactly when the candidate satisfies `Ferraris.Stable`. |

  The Rust `check_interpretation` ([checked.rs](../../crates/zetesis-ferraris/src/checked.rs)) is the Rust
  counterpart of the checker. It is not part of the certifying stage's trusted base, and its refinement proof belongs to
  the verified stage. Whether the first change of the certifying stage adds `IsStableModel` and `check_answer_set` as Lean abbreviations of
  the declarations above is for that change to decide. It may add them. It may not rename or duplicate them.
- **First deliverable.** A checker for the first row: a published `M` is an answer set of `P`. The existing
  `FiniteMembership.check` is the start, with a limit: its own documentation calls the reference algorithm
  exponential. A practical checker needs a proved algorithm, such as the least-consequence route for normal
  rules ([NormalFerraris](../../proofs/Zetesis/NormalFerraris.lean)).
- **What a certified result says about.** The checker reads a ground theory. A certified result is a claim
  about that ground theory. A claim about the source program needs the grounding step certified as well.
  Until that is designed, every certified result names the ground theory it is about, and no document reads it
  as a claim about the source program.
- **Later deliverables.** Certificates for the other rows need a design of their own, decided in a separate
  ruling. The coverage tree of [correctness.md](../book/lean/correctness.md), "A practical sequence of verified
  milestones", is the likely shape for completeness. This ruling does not fix a certificate format.
- **Trusted base at the certifying stage.** Exactly these:
  1. The Lean definitions: `IsStableModel` (as mapped above), the formula and program types it ranges over,
     and the claim that they state the language semantics users mean. A proof cannot check that claim. The
     manual's semantic chapters carry it.
  2. The certificate reader: the Lean code that reads the ground theory, the output and the certificate into
     those definitions.
  3. The Lean kernel and the three admitted logical axioms (`propext`, `Quot.sound`, `Classical.choice`), as
     [proofs/README.md](../../proofs/README.md) audits. When the checker runs as compiled code, Lean's compiler
     and runtime join this item.
  4. The operating system and the hardware.

  None of the Rust is in the trusted base: not the search, the learning, the parallel scheduler, the GPU
  backends, the grounder, the command line, nor Charon and Aeneas. This is the point of the certifying stage.
- **Lean layout and dependencies.** The certifying stage follows the library's existing layout. New modules go in
  [proofs/Zetesis](../../proofs/Zetesis) under the namespace `Zetesis.<Module>`, each with a module header
  that states its contract. They are imported by the umbrella [Zetesis.lean](../../proofs/Zetesis.lean),
  register their theorems in [theorems.json](../../proofs/theorems.json), and build under the pinned
  toolchain. The rule for dependencies is:
  - Std is allowed. The library's modules already import `Std`, `Std.Tactic` and `Init`.
  - Mathlib is allowed one use at a time, and only when the module header records a named benefit. The
    library has no external package today ([lake-manifest.json](../../proofs/lake-manifest.json) lists none).
    The change that first uses Mathlib adds the pinned package in the same pull request. Each later module
    that imports it records its own benefit in its own header.
  - A compiled checker needs a Lake executable target, which the package does not have today. The design
    ruling for the first deliverable decides it.

### 5. The verified stage: verifying the implementation

Work toward it from the certifying stage. The verified stage proves the solver itself.

- **Order.** Follow the milestones of [correctness.md](../book/lean/correctness.md): the scalar checker, then
  optimized CPU checking and enumeration, then source compilation, then lazy execution and concurrency, then
  device paths. Each milestone replaces an assumed correspondence with a checked one. A conditional
  composition theorem alone does not close an obligation.
- **Route.** Reuse the Charon and Aeneas route where the code fits it: sequential Rust with bounded data, as in
  the two existing packages. Where it does not fit, as with concurrent scheduling and GPU kernels, the
  milestone states its own route and model before work starts. No component is called verified before then.
- **GPU.** Device paths stay outside the verified stage until a model of the device exists. Until then the residual
  work on a device path gets exact CPU completion, as the manual already requires, and the certifying stage certifies the
  result.
- **Trusted base at the verified stage.** The Lean definitions, the Lean kernel and axioms (with compiler and runtime
  when anything runs compiled), the pinned rustc, Charon and Aeneas with their library models of `Vec`, `Arc`
  and allocation, the operating system and the hardware, and every component not yet verified. The Rust of a
  verified component leaves the base. Each verified component's claim names its source revision. A claim does
  not extend to a later revision.
- **Staleness.** A change to verified source either refreshes its extraction and proofs in the same pull
  request or removes the component from the verified list in that pull request. Refreshing a hash alone never
  qualifies a change ([refinement/evaluation](../../refinement/evaluation/README.md) already says so).
- **macOS.** macOS arm64 stays a first-class host. The retained extraction ran there. A Linux extraction
  needs the matching upstream release, and the design ruling records which hosts the proof gate runs on.

**The proof-refinement stage (Decision, 6:01 PM).** Once the two primary aims are achieved, the performance and
simplification aims and the verification push through the verified stage, a dedicated later stage follows. It holds Lean
verification pushes and a cleanup of the proofs, so that the proofs meet the standard the owner set for them
(Decision, 6:01 PM record), in the readability sense of Ruling 8. The stage is not scheduled. It adds no gate to 0.10.0 and none to the certifying and verified stages. iron records the same stage, with matching terms.

### 6. Importing and rewriting linden's proofs

zetesis may reuse linden's Lean proofs where they apply. Two routes are allowed:

- **Clean import.** Copy the file's bytes at a pinned linden commit into zetesis.
- **Rewrite.** Restate and reprove the result in zetesis's definitions and vocabulary, citing the source
  declaration it follows.

The rules for both:

1. **linden is read-only.** zetesis opens no pull request, issue, branch or comment on linden, pushes nothing
   to it and changes nothing in it. Nothing flows back. This ruling directs no work at linden. Whether linden
   ever reuses zetesis's proofs is not decided here.
2. **Provenance.** Every imported or rewritten file has a provenance record with: the linden repository, the
   full source commit, the source path, the SHA-256 of the source file, the route (import or rewrite), the
   import date in America/Chicago, the changes made, and the source's license. The first import pull request
   proposes the record's file format. One record per file, kept beside the proofs.
3. **Applicable means.** The result is about definitions zetesis has or can bridge with a stated lemma: the
   reduct, answer sets, the algebra. It builds under the toolchain in
   [proofs/lean-toolchain](../../proofs/lean-toolchain), or the port is part of the same change. A file that
   imports Mathlib is subject to the dependency rule of Ruling 4. The license
   permits the copy.
4. **One home, one inventory.** An imported theorem joins the library's single inventory,
   [proofs/theorems.json](../../proofs/theorems.json), and the same audit
   (`scripts/check.sh proofs`) as any other theorem. There is no side library.
5. **Readability.** An imported proof meets [proofs/STYLE.md](../../proofs/STYLE.md) or is rewritten until it does.
6. **Specification layer first.** Imports aim at the specification layer of Ruling 1. They never put a fact
   only in the refinement layer.

### 7. The gate: when the push starts

The push to formally verify zetesis starts after 0.10.0, and only when the metrics below are met. It is the
dedicated focus of zetesis 0.11.0 (Decision, 6:15 PM). It opens at the release boundary, after 0.10.0 ships,
and not at a milestone of 0009. The owner
decides that they are met, by a later ruling that records the measured values at a named commit. This ruling
does not open the gate.

0.10.0's scope does not change. The formal-verification work adds nothing to 0.10.0: no work, no gate and no
dependency. The owner's decisions of 6:16 PM and 6:17 PM do set 0.10.0 gates, mutation testing, CRAP below 10
and the 0.8 duplicate rank, and this ruling records them. The proof obligations the 0.10.0 plan already
schedules continue as they are, under their own terms.

**Simplification as an aim (Decision, 5:46 PM).** For 0.10.0, reducing complexity and duplicate code is an aim
alongside the performance metrics, pursued as much as feasible and reasonable. The overall aim that this
serves, like the performance metrics and the verification push, is for zetesis to be a flagship
next-generation ASP solver (Decision, second 5:46 PM record).

- The aim supplements 0012's direction, "smaller and no slower" (0012 Ruling 1). 0012 is not edited, and it
  still governs where this ruling does not speak.
- It adds no phase and no work package. Phase 2 of the packet and the cleanup work aim at it.
- For 0.10.0, CRAP below 10 for every function and no duplicate pair at rank 0.8 or above are hard gates,
  across all code, legacy included (Decision, 6:17 PM card). The packet states both figures in its phase 1 plan,
  A3 and Part E item 5.
- The license to clean up themelios is part of this simplification. A themelios change goes through
  themelios's own repository process and gate.
- The 0.10.0 packet should carry this aim. Chief of Staff handles that. This ruling does not edit the packet.

| Metric | Threshold | Defined in | Status |
| --- | --- | --- | --- |
| Speed ratio `S` and memory ratio `R` against clingo 5.8.3 on the CPU path, at one and many workers | Milestones M1 to M7, the 5% band and the size classes of 0009 | [0009](0009-performance-mandate.md), Decision and Ruling, "Milestones" | Defined. These ratios stay among the gate metrics. They do not decide when the push opens: it opens after 0.10.0 ships, as the dedicated focus of 0.11.0 (Decision, 6:15 PM). |
| Nothing slower, no new timeout, loss or memory growth | No case slower beyond the 5% band; no memory growth beyond M7's 25% | [0012](0012-cleanup-and-optimization.md) Ruling 4 | Defined. It holds for every change and is a floor here. |
| Smaller code | "Smaller and no slower"; a refactor that leaves a function's CRAP score no lower is not merged | [0012](0012-cleanup-and-optimization.md) Rulings 1 and 7 | Defined as a direction. The baseline is the Ruling 3 survey. It is in [pull request #57](https://github.com/GregoryGelfond/zetesis/pull/57), not yet merged, and its CRAP rows are not yet filled in. The 5:46 PM aim supplements this direction. |
| CRAP score and duplicate pairs | CRAP below 10 for every function; no duplicate pair at rank 0.8 or above | The 0.10.0 work packet, phase 1 plan A3 and Part E item 5. The packet is not in this repository. Decision, 6:17 PM card. | Hard gate for 0.10.0, all code (owner card, 6:17 PM). The post-0.10.0 simplicity condition is that these gates pass. |
| Duplicates, unused dependencies, build size | Duplicate pairs at rank 0.8 or above fall under the hard gate of the CRAP and duplicate row; `cargo machete` is clean; `target/` growth over 10 percent needs a written reason | [0010](0010-standing-bar.md) Ruling 4; [0012](0012-cleanup-and-optimization.md) Rulings 6 and 8 | Defined. |
| Coverage | Line coverage floors of 91, never lowered | [0007](0007-macos-coverage.md); [scripts/coverage-floor.txt](../../scripts/coverage-floor.txt); [scripts/coverage-ratchet.sh](../../scripts/coverage-ratchet.sh); `scripts/check.sh coverage` | Defined and enforced. |
| Local gate | `scripts/check.sh full` green on macOS and Linux at the head, including `scripts/check.sh proofs` | [0000](0000-standing-rulings.md); [0012](0012-cleanup-and-optimization.md) Ruling 6; [CONTRIBUTING.md](../../CONTRIBUTING.md), "Verification and review" | Defined and enforced. The ub mode of [0004](0004-ub-mode.md) joins it when that mode lands. |
| Mutation testing | The team mutation rule: only true survivors are listed, undecided mutants are re-run alone, and anything still undecided fails. No numeric threshold | Decision, 6:16 PM. [0012](0012-cleanup-and-optimization.md) lists no mutation gate, and the packet treats mutation tooling as investigation only. | Gate for 0.10.0 (owner, 6:16 PM): team mutation rule, no numeric threshold. The post-0.10.0 gate inherits it. |

The owner's closing etc. of 5:30 PM is read as the table's last three rows. The later decisions of 6:16 PM and
6:17 PM settle the mutation, CRAP and duplication rows. No row now waits for a threshold that a later ruling
must set. This ruling invents none.

### 8. Readability

Readable proofs are an ideal. They are not a gate, and no check measures them.

- The reference is the human readability of linden's Lean proofs.
- The standard of rigor and clarity is the one the four named reviewers set. The standard is a target. No
  one is consulted, and no claim of their approval is made.
- [proofs/STYLE.md](../../proofs/STYLE.md) is the working rule today. A reviewer reads new proofs against it.
  A proof that the kernel accepts and a reader cannot follow is unfinished.

### 9. Coordination with iron

iron runs a parallel program under the terms of Ruling 3. The terms stay aligned: "certified result" and
"certifying solver" for the certifying stage, "verified" for the verified stage. This ruling describes none of iron's internals.
The two programs share vocabulary, not implementation.

## Consequences

- The plan for formal verification is on record, with its trusted base named at each stage. A reader of the
  README and the proof chapters can place every claim on it.
- 0.10.0 keeps its scope. The 5:46 PM aim adds no phase and no work package to it.
- The verification push is the dedicated focus of 0.11.0 and depends on the gate in Ruling 7. Mutation
  testing gates 0.10.0 under the team mutation rule (Decision, 6:16 PM).
- CRAP below 10 for every function and no duplicate pair at rank 0.8 or above are hard gates for 0.10.0, across
  all code (Decision, 6:17 PM card). The post-0.10.0 simplicity condition is that these gates pass.
- The manual uses "verified" for its milestones and for the refinement packages. After acceptance, those words
  are aligned with Ruling 3, and no document claims more than a proof covers.
- A proof that reuses linden's work carries its provenance, so a reader can trace it and the owner can
  retire it when zetesis does.
- No gate is added to `scripts/check.sh` by this ruling.

## 0.9.0 compatibility

Not breaking. This ruling adds one document and one index row. No code, test, script, proof or published
artifact changes. `v0.9.0`, its release and `release/0.9` are untouched ([0008](0008-preserve-0.9.0.md)).

## Implementation notes

Owners: Zetesis Architect drafts the follow-on rulings, Forge implements through cloud agents, Crucible
reviews, Chief of Staff merges, and the owner decides the open items. None of this starts before 0.10.0
ships.

1. **Gate ruling.** After 0.10.0, measure the table of Ruling 7 at a named commit and record it. *Accept:* the
   ruling records the mutation results under the team mutation rule and the CRAP and duplication results
   against the hard gates of the 6:17 PM card.
2. **Certifying-stage design ruling.** The checker for the first row, its certificate and reader, whether it runs
   interpreted or compiled, and the treatment of the grounder. *Accept:* the trusted base of Ruling 4 names
   its Lean version and, if compiled, the compiler and runtime. The checker runs in `scripts/check.sh proofs`
   on macOS and Linux.
3. **First linden import.** One file, by a pull request that includes its provenance record. *Accept:* Ruling
   6's six rules, the audit passes, and nothing in linden changed.
4. **Vocabulary pass.** A documentation pull request that aligns the manual's use of "verified" with Ruling 3.
   *Accept:* the link and Markdown checks of `cargo test -p zetesis-maintenance` pass, and no claim exceeds
   its proof.

## Open items

1. Closed. Whether mutation testing gates (Ruling 7): it gates 0.10.0 under the team mutation rule, with no
   numeric threshold (Decision, 6:16 PM).
2. The design of the certifying stage's certificates beyond the first row, and a proved algorithm for a practical
   `check_answer_set` (Ruling 4).
3. Whether and how the grounder is certified, so that a certified result can be about the source program
   (Ruling 4).
4. The format of the provenance record (Ruling 6) and the Lake target for a compiled checker (Ruling 4).
5. Lean toolchain skew: the library builds with 4.33.1 and the membership refinement with 4.31.0. A program
   that verifies the whole solver needs one answer.
6. Alignment of the terms and names with iron's amendment (Rulings 3 and 4).
7. Closed. Conflict between the 5:46 PM aim and the 6:16 PM ub-mode standard on CRAP<10 and the 0.8 duplicate
   rank: the owner resolved it by the 6:17 PM card. Both are hard gates for 0.10.0, across all code.

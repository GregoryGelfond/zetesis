# 0013 KRML as a consumer

**Status:** Accepted. Rulings 1 to 3 record the owner's card picks and typed answers, including the 11:48
disclosure rule, and Ruling 4's placement of KRML's search requests under
[0009](0009-performance-mandate.md) is the design owner's, open to the owner's override. Ruling 4 adds no goal
or milestone.

**Date:** 2026-12-04

## Decision

Card: "Publish zetesis crates to crates.io?", 2026-12-04 11:15 AM America/Chicago
Asked: Publish zetesis crates to crates.io? Options: "Not now; KRML pins by git tag (recommended)" / "Publish the
facade and zetesis-solve from 0.10.0, with themelios" / "Publish everything at 0.9.1"
Picked: "Not now; KRML pins by git tag (recommended)"
Meaning: operationalization by Zetesis Architect: zetesis publishes no crate to crates.io. KRML depends on zetesis
through a git tag.

Card: none (typed)
Asked: none (typed)
Picked, 11:15 AM America/Chicago: "we can discuss zetesis and crates.io once version 0.10.0 is ready and hits all of our goals"
Meaning: operationalization by Zetesis Architect: publishing is reopened only when 0.10.0 is ready and meets its
goals. It is not reopened before then.

Card: "How should KRML get at themelios's program types?", 2026-12-04 11:15 AM America/Chicago
Asked: How should KRML get at themelios's program types? Options: "Tag the 0.9.0 pin now; versioning later
(recommended)" / "Only through zetesis::program; no themelios tag" / "Give themelios its own versioned releases"
Picked: "Tag the 0.9.0 pin now; versioning later (recommended)"
Meaning: operationalization by Zetesis Architect: the themelios commit that zetesis 0.9.0 pins gets a tag now.
themelios SemVer waits. KRML reaches themelios program types only through the zetesis facade.

Card: "Can KRML-generated programs enter the MIT zetesis corpus?", 2026-12-04 11:16 AM America/Chicago
Asked: Can KRML-generated programs enter the MIT zetesis corpus? Options: "Sweep outputs yes; krml-poc only as
hashed references (recommended)" / "Both, relicensing krml-poc outputs to MIT" / "Neither"
Picked: "Sweep outputs yes; krml-poc only as hashed references (recommended)"
Meaning: operationalization by Zetesis Architect: the generated sweep programs that are plain ASP enter the
corpus under MIT. A private KRML prototype, referenced by digest only, never contributes bytes, names, paths,
revisions, commands, license metadata or encoding shapes to this repository.

Card: "Admit KRML's .poc-shaped sweep programs to the MIT corpus?", 2026-12-04 11:23 AM America/Chicago
Asked: Admit KRML's .poc-shaped sweep programs to the MIT corpus? Options: "No; hashed references only
(recommended)" / "Yes; they're KRML's own generated output"
Picked: "No; hashed references only (recommended)"
Meaning: operationalization by Zetesis Architect: those programs never enter the corpus as bytes. They appear
only as opaque ids and SHA-256 digests, under the same disclosure rule as the private prototype (11:48).

Card: none (typed)
Asked: none (typed)
Picked, 11:48 AM America/Chicago: "yes, because the KRML poc is not intended to be made public adn the only thing I want made public is a clean implementation of the production compiler"
Meaning: operationalization by Zetesis Architect: this is the strict reading of the 11:16 and 11:23 picks. In
the public repository an external reference holds only an opaque id (`krml-private-NN`), its SHA-256, the
`external` flag and `origin.kind = "external"`. It holds nothing else: no name, path, revision, command,
license or shape. The mapping from id to source lives in a private manifest on hosts that hold the prototype
and is never committed here. The same rule applies to the programs the 11:23 pick excluded.

## Context

KRML Architect sent seven requests on 2026-12-04 at 10:40 AM, with the owner's approval. KRML V1 uses zetesis
as its first backend, behind a backend seam ([krml ruling 0002]).
([0002](0002-corpus-consolidation.md) consolidates the corpus that its evidence would join.) KRML builds a
typed themelios `Program` and admits it through `prepare_program_formula`. Request 7 asked about SemVer and
published crates.

What 0.9.0 ships:

- No crate is on crates.io. All 22 packages are `publish = false` ([0008](0008-preserve-0.9.0.md):26).
- themelios is a git dependency at `4c163d0d07cf67180354d9b605e19df2d355529e` ([0006](0006-themelios-pin.md)).
  The tag builds only while that commit stays reachable ([0008](0008-preserve-0.9.0.md):102–104).
- The facade re-exports themelios program types: `pub use themelios_program as program` and
  `pub use themelios_program::{Program, Symbol}` (`crates/zetesis/src/lib.rs:44`, `:52`).
- `prepare_program_formula` lives in `zetesis-themelios` (`crates/zetesis-themelios/src/formula.rs:1362`). That
  crate is outside the API diff that 0008 Ruling 7 requires.
- The corpus manifest is schema 1 (`validation/corpus/manifest.json:2`). Its reader requires a present file
  and a matching hash for every case, which is the `verify` check
  (`crates/zetesis-validation/src/corpus_comparison/corpus.rs:217–227`). Schema 1 has no origin field and
  cannot represent an absent file.
- KRML's evidence has three parts: a deterministic sweep generator (`gen.py`) that writes 60 programs (five
  shapes at four sizes, each in three variants), one authored repro, and programs from a private KRML
  prototype, referenced by digest only.

## Ruling

1. **Distribution.** zetesis publishes nothing to crates.io. KRML pins zetesis by git tag: `v0.9.0` now, then
   `v0.9.1` once it exists. The trigger to reopen publishing is a 0.10.0 release that the owner judges ready and
   meeting its goals. Publishing has a prerequisite. crates.io rejects packages with git dependencies (The Cargo
   Book, "Specifying dependencies from git repositories"), so the themelios crates must be published first.
2. **themelios pin.** The themelios repository gets the annotated tag `zetesis-0.9.0-pin` on
   `4c163d0d07cf67180354d9b605e19df2d355529e`. The tag keeps that commit reachable, which closes the risk recorded
   in [0008](0008-preserve-0.9.0.md):102–104. themelios SemVer is deferred. KRML uses themelios program types only
   through `zetesis::program`, at the revision zetesis pins. zetesis documents no direct themelios dependency.
3. **Corpus admission.** The generator is vendored into `validation/corpus/krml/generator/gen.py` with the
   entries, under 0002 Stage A. Every shape has three variants, and the plain-ASP one is the only one admitted
   with its bytes.

   | Input | Files | Admission | Recorded in this repository |
   | --- | --- | --- | --- |
   | Plain-ASP variant: `.agg` (`alldiff`), `.occ` (`disjoint`), `.log` (`knap`) | 20 | `generated`, MIT, in `validation/corpus/krml/sweep/` | the generator and its parameters (shape, `K`, `N` or `H`). No seed field, because the generator is deterministic. |
   | Equality-chain repro | 1 | `authored`, MIT, in `validation/corpus/krml/authored/` | the program and its contract |
   | `.poc` variant | 20 | `external` only, no bytes (owner, 11:23) | opaque id `krml-private-NN`, SHA-256, `external`, `origin.kind = "external"` |
   | `.clingcon` variant | 20 | not admitted | nothing |
   | Programs from a private KRML prototype, referenced by digest only | 10 | `external`, no bytes | the same four fields; nothing else |

   The mapping from those opaque ids to a source (path, revision, command, license) lives only in a private
   manifest on hosts that hold the prototype. It is never committed to zetesis.

   The repro is `aw(w1,n1). rw(w1,r1). p(N,R) :- aw(V1,N), rw(V2,R), V1 = W, V2 = W.` Its contract is the one
   answer set clingo 5.8.3 reports: `{aw(w1,n1), rw(w1,r1), p(n1,r1)}`. zetesis 0.9.0 rejects it as unsafe. The
   0.9.1 fix's regression tests may already carry this program. If they do, the entry points at that file and
   adds no second copy.

   zetesis cannot run a `.clingcon` program. Its timings stay reference data in the design note and are not
   corpus.

   Schema 3, sketched in [0002](0002-corpus-consolidation.md):72–107, represents an external reference:
   `origin.kind = "external"` (`:104–105`) and the `external` flag (`:106–107`). For the entries this ruling
   admits as `external`, the public record is only the opaque id, the SHA-256, that flag and that `origin.kind`.
   Schema 1 cannot represent an absent file, so the change is 0002 Stage A work (0002 Implementation notes 1
   and 2, `:160–167`). An offline gate skips an `external` entry. A performance host that holds the bytes checks
   the hash against the private manifest.
4. **Search work.** Zetesis Architect's KRML triage proposed one action for 0009's C3 cluster: compare decisions
   and conflicts against `clingo --stats` on `bin-packing`, `cover60`, and the admitted KRML sweep programs
   `disjoint_K10.N10.occ` and `knap_K10.N100.log`, then derive sound consequences composed from the algebra,
   under O1. This ruling adds that action under the 0009 programme by reference. 0009's text is not amended
   while [PR #39](https://github.com/GregoryGelfond/zetesis/pull/39) is in review. KRML request 2a (optimization
   search) and request 4 (small unsatisfiable ordering problems) attach to the action.
   [0000](0000-standing-rulings.md) S6 and S7, as amended, bound the action.

## Consequences

- KRML pins a tag and moves its pin itself. zetesis carries no crates.io release process before 0.10.0.
- A themelios pin bump that changes `zetesis::program` types is a break under 0008 Ruling 3,
  scheduled for 0.10.0 by its Ruling 4. KRML sees that break in the zetesis changelog, not through a
  separate themelios version.
- The corpus gains 20 generated entries, at most 1 authored entry and 30 external references (the 20 programs
  the 11:23 pick excluded, and 10 from the private prototype). The external references run only on a host that
  holds the prototype. The offline gates do not cover them.
- The C3 action adds two KRML cases to a cluster that already has no first action in 0009. It is scheduled
  after 0009 actions 1 and 2. Both cases are admitted plain-ASP programs, so the action does not depend on a
  private host.

## 0.9.0 compatibility

Not breaking. The themelios tag adds a reference in another repository and moves nothing. The corpus entries
and schema 3 are 0002 Stage A work, which is additive. No public item, flag or output changes. The `v0.9.0` tag,
its release and its artifacts are untouched ([0008](0008-preserve-0.9.0.md)).

## Implementation notes

For Forge, in order:

1. **themelios tag (Ruling 2).** Already with Forge. Accept: `git ls-remote --tags` on `GregoryGelfond/themelios`
   lists `zetesis-0.9.0-pin`, which peels to `4c163d0d07cf67180354d9b605e19df2d355529e`.
2. **Schema 3 external reference (Ruling 3).** Next action. Add `origin` and the `external` flag to the schema 3
   definition in `validation/corpus/README.md` and to the reader, under 0002 Stage A. An external reference in
   this repository carries only an opaque id, a SHA-256, the `external` flag and `origin.kind = "external"`.
   Accept: `corpus check` passes with one `external` entry whose file is absent. It fails when a present file's
   hash differs. A repository-wide search finds the private prototype's name only in this ruling's Decision
   quotations of the 11:16 card.
3. **KRML entries (Ruling 3).** Vendor `gen.py` with a repository-relative output directory. Add its 20
   plain-ASP programs as `generated` entries, the repro as an `authored` entry unless the 0.9.1 tests carry it,
   and the external programs as opaque-id references with digests only. Accept: rerunning the vendored `gen.py`
   reproduces the 20 programs byte for byte. Every public SHA-256 matches the private manifest on a host that
   holds it. The same search as note 2 is clean. No excluded variant's bytes enter the tree.
4. **C3 attribution (Ruling 4).** After 0009 actions 1 and 2. Accept: a table of decisions and conflicts for the
   four named cases at t1, beside `clingo --stats`, recorded with host and tool identities as 0009 Ruling 2
   requires.

## Open items

- Which goals 0.10.0 must meet before publishing reopens. The owner names them when 0.10.0 is ready.
- Whether `prepare_program_formula`, or a session-side door for a typed `Program`, joins the 0008 Ruling 7 API diff.
  That is the drafter's call and it is not decided here.
- When 0009 is next amended, it absorbs the C3 action in Ruling 4.

[krml ruling 0002]: https://github.com/flyover-ai/krml/blob/main/docs/rulings/0002-v1-zetesis-backend-clean-start.md

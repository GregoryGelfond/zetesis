# 0006 The Cargo pin is the themelios source of truth

**Status:** Accepted

**Date:** 2026-12-04

## Decision

Card: "How should zetesis pin themelios?", 2026-12-04 8:50 AM America/Chicago
Asked: How should zetesis pin themelios? Options: "Cargo git pin, docs generated (recommended)" / "Published
themelios release" / "Vendor the frontend"
Picked: "Cargo git pin, docs generated (recommended)"
Meaning: recommendation he selected, prepared by Chief of Staff and Zetesis Architect: keep the Cargo
git pin as the single source and generate the docs reference from it.

## Context

Native correctness is relative to one revision of themelios, the source representation and analysis frontend.
The pin is `4c163d0d07cf67180354d9b605e19df2d355529e` (committed 2026-10-07), declared once per themelios
package in the workspace dependency table (`Cargo.toml:55–62`, seven entries, with the comment "Reviewed estate
frontend; never builds against estate worktrees") and fixed in `Cargo.lock` (seven `rev=4c163d0d` sources).
CONTRIBUTING requires that "a dependency update must establish its source, API and semantic compatibility
explicitly."

The documentation states the revision in four more places, and they disagree:

| Where | Revision cited |
| --- | --- |
| `crates/zetesis/src/lib.rs:32` (rustdoc link to the macro documentation) | `3339a8ab…` (2026-10-04, an ancestor of the pin) |
| `crates/zetesis/README.md:44` (same link) | `3339a8ab…` |
| `docs/book/rust/agent.md:81` (link to the query design) | `4c163d0d…`, written by hand |
| `docs/book/rust/libraries.md:321` ("The shared themelios revision is …") | `4c163d0d…`, written by hand |

Both revisions contain `docs/design/macros.md` and `query.md`, so no link is dead, but the first two point a
reader at documentation for a frontend that is not the one the code builds against. The survey called this
"macro docs already drifted off the pin". The `refinement/evaluation/*.json` records also cite `3339a8ab…`
(`provenance.json:582`, `verification.json:843`). Those are retained evidence of what an evaluation ran
against, not documentation, and are not touched.

## Ruling

1. **The Cargo pin is the only place a themelios revision is chosen.** The seven `rev = …` entries in
   `Cargo.toml` and `Cargo.lock` are the source. Nothing else states a revision by hand.
2. **A documentation reference to the pin is generated from it.** Every live-document or rustdoc link of the
   form `https://github.com/GregoryGelfond/themelios/(blob|tree)/<sha>/…`, and every prose statement of the
   revision, is written by a maintenance command from the pin, never edited by hand. Prose statements carry
   the marker `<!-- themelios-pin -->` on the line above, so the command finds them.
3. **A check fails on drift.** The portable gate verifies that the seven `Cargo.toml` entries and the
   `Cargo.lock` sources agree, and that every generated reference carries that revision.
4. **Dated records are exempt.** A page carrying the dated-record marker, and the retained evidence under
   `refinement/`, keep the revision they recorded, as CONTRIBUTING already says of dated records.
5. **Bumping the pin is one reviewed change** that updates `Cargo.toml`, `Cargo.lock`, the regenerated
   references and the compatibility review CONTRIBUTING asks for. The pin is not bumped as a side effect.

## Consequences

- The existing mismatch is fixed by regeneration: the two `3339a8ab…` links become `4c163d0d…` links.
- A pin bump cannot leave stale documentation, and stale documentation cannot pass `portable`.
- Whether the linked file still exists at a new revision is not checked offline. The author of a bump verifies it.
- The pin keeps pointing at a themelios commit that must stay reachable ([0008](0008-preserve-0.9.0.md)).

## 0.9.0 compatibility

Not breaking. The pin does not change, so the dependency graph, `Cargo.lock` and every built artifact are
identical. Only documentation links change, on `main`. The `v0.9.0` tag keeps its own links. The one real
compatibility concern is independent of this ruling: `v0.9.0` builds only while themelios commit `4c163d0d`
stays reachable in `GregoryGelfond/themelios` (a force-push or branch deletion there would break the tag's
build). Retaining that commit, for example by a tag in themelios, is the owner's decision ([0008](0008-preserve-0.9.0.md)).

## Implementation notes

For Forge, one scoped PR:

1. Add a `themelios-pin` subcommand to `zetesis-maintenance` (`scripts/maintenance.sh themelios-pin check|write`)
   that reads the revision from `Cargo.toml`, verifies the seven entries and `Cargo.lock` agree, and rewrites or
   verifies the marked prose and the links in live documents and in `crates/*/src/**/*.rs` rustdoc.
   Run `check` from the portable gate (`scripts/check.sh`, beside the existing maintenance checks).
2. Run `write` once to fix `crates/zetesis/src/lib.rs:32` and `crates/zetesis/README.md:44`; add the marker above
   `docs/book/rust/libraries.md:321`; let `agent.md:81` be generated.
   Acceptance: `grep -rn 3339a8ab docs crates` finds nothing; `scripts/check.sh portable` passes; changing one
   `rev` in `Cargo.toml` without the others, or editing a generated link by hand, fails the check; the
   `refinement/` and dated-record exemptions are tested.
3. State the rule in CONTRIBUTING beside "Keep the reviewed Git dependency pin": the pin is the source and
   documentation references are generated.

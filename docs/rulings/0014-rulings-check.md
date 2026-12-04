# 0014 Shared ruling-card check: standalone repo

**Status:** Accepted. The owner decided that the shared ruling-card check lives in a small standalone
repository that every project pins by tag. Rulings 2 to 4 are the design owner's operationalization of
that pick, and are open to the owner's override.

**Date:** 2026-12-04

## Decision

Card: "Where should the shared ruling-card check live?", 2026-12-04 11:51 AM America/Chicago
Asked: Where should the shared ruling-card check live? Options: "A small standalone repo every project pins by
tag (recommended)" / "Keep it in zetesis; other repos pin zetesis by git" / "Copy it into each repo"
Picked: "A small standalone repo every project pins by tag (recommended)"
Meaning: operationalization by Zetesis Architect: the check leaves zetesis. It lives in
GregoryGelfond/rulings-check, and every consumer pins an exact release tag. The repository owns one
Decision-entry grammar and one implementation. Per-repository layout is a small pinned
`rulings-check.toml`; there are no per-repository code adapters. Forge moves the module now being built
on zetesis#43 into that repository as v0.1.0. zetesis#43 and themelios#30 consume that tag. typelog's
layout, option form, unrecorded options, Meaning credit and quote scan are expressed in the schema and
in typelog's config, not in a typelog fork of the tool.

## Context

Crucible found the same transcription defect, Asked lines that omit the card's options, in 0009, 0011,
0012, 0013 and themelios 0003, and treated it as a recurring class.
[zetesis#43](https://github.com/GregoryGelfond/zetesis/issues/43) began a checker in zetesis-maintenance.
[themelios#30](https://github.com/GregoryGelfond/themelios/issues/30), and the private repositories krml
and typelog, need the same check. zetesis will be superseded by linden, so shared tooling must not live
in zetesis.

The principle behind the resolutions below is one grammar and one implementation, with per-repository
layout set in a small pinned config file and no per-repository code adapters. A private consumer adopts
the check by writing its own config; this ruling does not record that config.

## Ruling

1. **Repository.** The check lives in GregoryGelfond/rulings-check. The licence is MIT OR Apache-2.0,
   copyright Gregory Gelfond. The toolchain is pinned in `rust-toolchain.toml` to the latest stable Rust
   at release. The crate is a library plus a thin CLI, `rulings-check <dir>`. It depends on none of
   zetesis, themelios, krml, typelog or linden. CI and the local `check.sh` gate treat macOS as
   first-class.
2. **Single source.** The repository owns the Decision-entry schema. There is one grammar and one
   implementation. A consumer sets layout in a pinned `rulings-check.toml` at the repository root; it
   does not ship an adapter. Today's rules come from zetesis#43 and from the layout, option, credit and
   quote-scan needs of the other consumers, as the rest of this ruling states:

   - A field line may carry an optional unordered-list marker, so a bare Card label and a list-item Card
     label are the same field. The labels are Card, Asked, Picked and Meaning. Typed entries use the
     0011 form: Card and Asked may be `none (typed)`, and Picked may carry a time or a typed marker
     before the quoted text.
   - Card entries have at least two options, written in the form in 2.2, unless 2.3 applies.
   - `Picked` on a card entry matches an option byte for byte, or is marked typed. `Picked` is otherwise
     one double-quoted string that contains a non-blank character, or the exact unquoted text
     `not recorded`. When `Picked` is `not recorded`, a non-blank `Record:` line is required. A quoted
     `Picked` does not require `Record:`.
   - Meaning starts with `operationalization by <agent>:` in the file, as 2.4 states.
   - No Card, Asked or Picked lines appear outside the decision region. This rule applies only to
     heading layouts (2.1).

   Diagnostics are rustc quality: file, line and column, the rule broken, and the expected form. Columns
   count Unicode code points, not bytes. Each consumer's rulings README points at the schema instead of
   restating it.

   1. **Layout.** The config declares where the decision region is, and where the ruling files live.

      - `decision = { heading = "## Decision" }` is the default. Any heading is allowed.
      - `decision = "whole-file"` treats the ruling file as the decision region.
      - `rulings_dir` is configurable.

      The rule that no Card, Asked or Picked lines appear outside the region applies only to heading
      layouts. In a whole-file layout the file is the region. A private consumer that needs a heading
      other than the default sets a custom heading in its own config.

   2. **Option separator.** There is one canonical form, `Options: "a" / "b" / "c"`. A second accepted
      syntax would be two sources of truth. rulings-check ships a mechanical `--fix` that rewrites a
      non-canonical form to the canonical one. The semicolon form `"A"; "B".` is an example of input to
      `--fix`; it is not an accepted syntax. The diagnostic points at the separator and suggests the
      fix, at rustc quality.

   3. **Unrecorded options.** `Options: not recorded` is allowed only when it is paired with a `Record:`
      line that gives the reason, and only for rulings listed in the config's frozen
      `grandfathered = [...]` list. zetesis and themelios list none unless, after the open sweep commits
      merge, a remaining gap is found; any such entry is dated before that repository's adoption date.
      A private consumer lists in its own config whatever of its rulings, if any, still need this
      exception. The list may only shrink. The check fails if a listed ruling is missing, if a name is
      added to the list, or if a listed ruling's `Date:` (or `- Date:`) line is after the config's
      `adoption_date`. The first calendar date on that line is the date used. A grandfathered entry
      with no parseable calendar date fails. `adoption_date` is a date in America/Chicago, set when the
      consumer first pins rulings-check.

   4. **Meaning credit.** The credit `operationalization by <agent>:` must appear in the Meaning text in
      the ruling file. The file is the record, and a reader of the file never sees an adapter, so an
      adapter that supplied the credit would put the fact somewhere other than the record. A consumer
      whose files lack the prefix applies the same `--fix` and updates its own template.

   5. **Quote rule.** rulings-check owns the single implementation. The rules below are its spec. Its
      tests are fresh synthetic fixtures. No content from a private repository is copied into the public
      repository.

      The scan has two failures, applied inside one paragraph window (adjacent non-blank lines; a blank
      line ends the window). The config may mark a suffix as a single window, so a blank line does not
      end it.

      - The owner's given name, matched case-insensitively at a word boundary, and a quotation mark
        fail when the gap between those spans is at most 80 characters. The gap is the number of
        characters strictly between the spans, and is zero when they touch or overlap. Each mark within
        the limit is a finding; findings that share a start offset keep the shortest span. `Name:`
        followed by non-whitespace in the same paragraph is the same failure; `Name:` with nothing after
        it is not.
      - A case-insensitive word-boundary match of a verb of saying (`said`, `wrote`, `picked`,
        `answered`, `ruled`, `chose`) fails when an opening quotation mark occurs at most 40 characters
        after the verb. The count is the characters strictly between the verb and the mark. The first
        opening mark in the window is the one reported. A closing mark does not open a quotation. A mark
        on a later line of the same paragraph is visible.

      A quotation mark is an ASCII `"`, a curly double `“` `”`, a single `'` `‘` `’`, a guillemet `«`
      `»`, the entity `&quot;`, or a Markdown blockquote `>` whose only preceding characters on that
      line are spaces or tabs. An ASCII apostrophe between letters is a possessive or contraction, not a
      mark. The right double quotation mark and the right guillemet do not open a quotation. A single
      quote opens, for the verb rule, only when the preceding character is not a letter, so an
      apostrophe at the end of a word does not open a quotation.

      The config declares the quote-scan roots and suffixes. Files outside those roots, or whose suffix
      is not listed, are ignored. A heading-layout consumer also scans ruling files, but not their
      decision region. A whole-file consumer does not quote-scan the rulings directory, because the file
      is the region.
3. **Consumption.** Each consumer pins an exact git tag. Rust maintenance crates take it as a git
   dependency by tag; zetesis-maintenance consumes the library. Other repositories run the pinned CLI
   from `check.sh`. For offline use, `cargo fetch` once and then `--offline`, or cargo vendor. Installs
   and caches stay inside the repository's ignored tool directory or the cargo cache, per disk hygiene,
   with no global side effects beyond cargo's own. Bumping a pin is a deliberate pull request. A rule
   change is a semver bump of rulings-check.
4. **Migration.**

   - The module Forge is building on zetesis branch `ruling-card-check`
     ([#43](https://github.com/GregoryGelfond/zetesis/issues/43)) moves into the new repository as its
     first release, v0.1.0.
   - zetesis#43 changes to consuming that tag.
   - themelios#30 consumes the same tag.
   - typelog and krml, both private, adopt at the discretion of their owners, by writing their own
     config. This ruling does not record those settings.
   - Every consumer passes on its current rulings once the open sweep commits merge. Whatever is still
     flagged is fixed in the rulings, never by loosening a rule.
   - Nothing touches `release/0.9` or `v0.9.0`.

## Consequences

- Shared tooling no longer lives in zetesis, so the linden handoff does not have to relocate it later.
  Linden can pin the same tag.
- zetesis-maintenance stops owning the schema and the checker implementation once it consumes v0.1.0.
- A consumer that already has a local check replaces it by pinning rulings-check, without a fork of the
  tool.
- A rule change is a rulings-check release and a pin bump in each consumer, not a silent copy.

## Open items

- A vendored copy plus a drift check is a fallback only if pinning by git tag fails offline in
  practice. That is not a ruling. Forge reports it if it happens; Zetesis Architect then decides whether
  to rule.

## 0.9.0 compatibility

Not breaking. The check is tooling. The `v0.9.0` tag, its release, `release/0.9` and their artifacts are
untouched ([0008](0008-preserve-0.9.0.md)).

## Implementation notes

For Forge, in order:

1. **Create GregoryGelfond/rulings-check (Ruling 1).** Public, MIT OR Apache-2.0, latest stable Rust,
   library plus `rulings-check <dir>`. No dependency on zetesis, themelios, krml, typelog or linden.
   `scripts/check.sh` and CI treat macOS as first-class. Accept: a tagged `v0.1.0` whose CLI and library
   encode Ruling 2, and whose local gate passes on macOS and Linux.
2. **Schema and quote scan (Ruling 2).** Encode 2.1–2.5 and the #43 rules in one grammar, driven by
   `rulings-check.toml`. Implement the quote-scan as specified in 2.5, with fresh synthetic fixtures.
   Copy no content from a private repository into this public repository. Ship `--fix` for the
   non-canonical semicolon option form and for a missing Meaning credit. Accept: synthetic fixtures
   cover the quote-scan limits, marks, paragraph windows, colon introduction, blockquotes, entities, and
   the configured scan roots; a whole-file fixture and a heading-layout fixture both pass; a second
   option syntax without `--fix` fails with a caret on the separator.
3. **Move the #43 module (Ruling 4).** The work on branch `ruling-card-check` becomes that first
   release, not a checker that remains in zetesis-maintenance. Accept: the module is gone from the
   zetesis branch; v0.1.0 contains it.
4. **Consume the tag (Rulings 3 and 4).** zetesis#43 and themelios#30 pin `v0.1.0`. zetesis-maintenance
   depends on the library by git tag; themelios runs the pinned CLI from `check.sh`. Installs and caches
   stay inside the ignored tool directory or the cargo cache. Offline use is `cargo fetch` then
   `--offline`, or cargo vendor. Accept: both repositories' `check.sh` run the pin; both pass on their
   current rulings once the open sweep commits merge; any remaining flag is fixed in the ruling text.
5. **Point the README at the schema (Ruling 2).** After v0.1.0 exists, the Decision provenance section
   in `docs/rulings/README.md` links to the schema instead of restating it. Accept: the section names
   the pinned tag and does not duplicate the rules.

Owners: Forge creates the repository and implements it, Crucible reviews, Chief merges. typelog's pin
is TypeLog Architect's to open; krml's is KRML Architect's. Linden can pin the same tag, which keeps
the handoff clean.

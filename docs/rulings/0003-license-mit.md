# 0003 MIT license only

**Status:** Accepted

**Date:** 2026-12-04

## Decision

Card: "Zetesis license?", 2026-12-04 8:49 AM America/Chicago
Asked: Zetesis license? Options: "MIT OR Apache-2.0 with headers (recommended)" / "Dual license, no per-file
headers" / "Stay MIT only"
Picked: "Stay MIT only"
Meaning: recommendation he selected, prepared by Chief of Staff and Zetesis Architect: stay MIT only.

## Context

zetesis is licensed MIT, copyright 2026 Gregory Gelfond: `LICENSE` (21 lines), `license = "MIT"` in
`Cargo.toml:8` inherited by every crate, the README badge and CONTRIBUTING ("The MIT license names Gregory
Gelfond"). All 1,321 commits at `7da81a06` are authored by him. The vendored kr-domains snapshot keeps its own
MIT license and copyright (`examples/correctness/LICENSE`, `validation/corpus/kr-domains/LICENSE`).

The owner's estate default for new projects is `MIT OR Apache-2.0` with an SPDX header and copyright line in
each source file. The survey found zetesis departs from it on both counts: no Apache-2.0 option, and none of the
2,303 Rust files has a header.

## Ruling

1. zetesis is licensed **MIT only**. This is a project-level exception to the estate default of
   `MIT OR Apache-2.0`. It is deliberate and standing, not a gap to close.
2. **No SPDX or copyright header is required in source files.** The license is declared once, in `LICENSE` and
   in the workspace `Cargo.toml`, and applies to every file without a header. A file with its own license
   (third-party or vendored) keeps it, with its notice beside it.
3. The estate default does not apply to zetesis by analogy. A new crate inside this workspace is MIT, through
   `license.workspace = true`.
4. linden is a separate project and chooses its own license. This ruling says nothing about linden. Code the
   owner brings from zetesis into another project is his to relicense as sole copyright holder; no
   contributor has to agree, because there are none.

## Consequences

- No code, manifest or header changes. Quality-floor checks for the estate default (license header, dual
  license) do not apply to this repository; a check for them reports this ruling as the reason.
- Third-party material added to the corpus ([0002](0002-corpus-consolidation.md)) must be MIT-compatible or
  stay `external`.

## 0.9.0 compatibility

Not breaking. The published release is MIT; this ruling keeps it so and changes nothing.

## Implementation notes

For Forge:

- Make no change to `LICENSE`, `Cargo.toml` or source headers.
- Add one sentence to CONTRIBUTING's opening paragraph, which says "The MIT license names Gregory Gelfond":
  the project is MIT only by ruling 0003 (`docs/rulings/0003-license-mit.md`), and source files carry no license
  header. Acceptance: `scripts/check.sh portable` passes, including the documentation link check.
- Any future audit of license headers must read this ruling first. Acceptance: no check in `scripts/check.sh`
  requires a header.

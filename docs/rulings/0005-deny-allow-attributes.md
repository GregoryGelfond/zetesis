# 0005 Deny `allow_attributes`

**Status:** Accepted

**Date:** 2026-12-04

## Decision

Card: "Deny allow_attributes in zetesis?", 2026-12-04 8:50 AM America/Chicago
Asked: Deny allow_attributes in zetesis? Options: "Compiler deny, drop audit duplicate (recommended)" / "Deny in
both places" / "Keep the audit only"
Picked: "Compiler deny, drop audit duplicate (recommended)"
Meaning: recommendation he selected, prepared by Chief of Staff and Zetesis Architect: deny
`allow_attributes` in the workspace lints, remove the audit's duplicate `#[allow]` check, and keep its
`#[expect]` registry.

## Context

The workspace lint table denies `unsafe_code`, `missing_docs`, `unused`, `unused_must_use`, `dead_code`,
`unreachable_pub` and clippy `pedantic` (`Cargo.toml:22–33`). It does not deny Clippy's two attribute lints. The
rule "no `#[allow]`" is enforced instead, a second time, by a token scan in zetesis-maintenance's
`authored_lints` test. That is the one known quality-floor gap: the compiler is not asked to refuse what the
audit refuses.

At `7da81a06` the tree has no `#[allow]` in compiled code, and every `#[expect]` carries a `reason` (a scan of
`crates/`, `validation/` and `refinement/`; the other matches are string literals inside the audit's own test
fixtures). Denying the lints therefore needs no source change.

The audit has two jobs, and only one is a duplicate:

- Refuse every `#[allow]`. `violations` does this at
  `crates/zetesis-maintenance/tests/integration/authored_lints.rs:77–105` (`suppression.level == "allow"` at
  line 81), described in the module comment at `3–5` and in CONTRIBUTING ("It refuses every `#[allow]`, and
  every `#[expect]` its list of named exceptions does not name").
- Admit only named `#[expect]`s: the `EXCEPTIONS` registry (`authored_lints.rs:30–`) lists, with its constraint,
  each foreign-interface and forced-inline exception, and fails when a listed `#[expect]` no longer exists.
  Clippy cannot do this.

## Ruling

1. **Deny both lints in the workspace lint table:**

   ```toml
   [workspace.lints.clippy]
   pedantic = { level = "deny", priority = -1 }
   allow_attributes = "deny"
   allow_attributes_without_reason = "deny"
   ```

   The two standalone workspaces keep their own tables, so the same two lines go into
   `validation/reference/Cargo.toml` and `refinement/membership/rust/Cargo.toml` (`[lints.clippy]`).
2. **Remove the audit's duplicate `#[allow]` check.** Delete the `suppression.level == "allow"` arm of
   `violations`, the `#[allow]` sentence in the module comment and in CONTRIBUTING, and the tests that assert
   it (`an_allow_is_refused_where_an_exception_names_its_lint`, `authored_lints.rs:209–217`, and the `allow`
   fixtures that exist only to exercise that arm). Keep the `allow` half of
   `suppression_levels_cannot_hide_required_lints` (`284–300`) only if the scanner still parses `allow`; if the
   scanner stops reading `allow`, reduce the test to `expect`.
3. **Keep the `#[expect]` registry unchanged.** Every `#[expect]` still needs a registry entry naming its file,
   item, lint and constraint, and an entry naming no present `#[expect]` still fails. The registry is the
   audit's one remaining job, and Clippy does not duplicate it.
4. **A third admitted class: a compatibility shim.** [0001](0001-single-session-api.md) deprecates
   `zetesis_engine::Grounder` in 0.9.x, and its in-crate uses need `#[expect(deprecated, reason = …)]`.
   CONTRIBUTING admits only foreign interfaces and measured forced inlining. Add the class "compatibility shim
   for a deprecation, removed at the version it names". Its registry entry's constraint names the ruling and the
   removal version, and the entry is deleted with the code in that release. It is subject to the same review as
   the others.

## Consequences

- The compiler, not only a test, refuses `#[allow]`, in every feature configuration `check.sh` builds.
- **Residual gap, stated plainly.** Clippy sees only attributes that are compiled and expanded. The audit's
  scan also read inactive `cfg_attr` branches and literal `macro_rules!` templates that are never expanded
  (`authored_lints.rs:302–327`). After this change an `#[allow]` hidden in one of those places is not refused
  by any check. It is refused by review, and by Clippy as soon as the branch or macro is instantiated. If the
  owner wants those two syntactic cases kept, retaining a scan of `allow` inside `cfg_attr` and macro templates
  alone is a smaller check than the duplicate this ruling removes. This ruling does not keep it.
- A new third-party macro that emits `#[allow]` is judged by Clippy at its use site, as before.
- Clippy's lints are in the restriction group. `check.sh` pins Clippy through the toolchain, so a Clippy upgrade
  that changes their behavior arrives as a reviewed toolchain bump, not a surprise.

## 0.9.0 compatibility

Not breaking. Lints affect how the workspace is built, not what it exports or does, and no source needs to
change. The 0.9.0 tag builds under its own `Cargo.toml` ([0008](0008-preserve-0.9.0.md)). The compatibility-shim
class exists to let the additive deprecation of 0001 satisfy this ruling.

## Implementation notes

For Forge, one scoped PR:

1. Add the two lines to the three lint tables. Acceptance:
   `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings`, and the
   `--no-default-features` and `front` variants in `scripts/check.sh` (lines 47–49), pass with no source change;
   confirm against the pinned 1.97.1 Clippy whether `allow_attributes_without_reason` also covers `#[expect]`.
2. Remove the duplicate check, its comment lines and tests as in Ruling 2, and the CONTRIBUTING sentence at its
   "authored_lints" paragraph. Acceptance: `cargo test -p zetesis-maintenance` passes; a seeded `#[allow(dead_code)]`
   on a scratch item fails `scripts/check.sh portable` at Clippy, not at the audit.
3. Add the compatibility-shim class to CONTRIBUTING beside the foreign-interface and forced-inline exceptions.
   Acceptance: the documentation link check passes.

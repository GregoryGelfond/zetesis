# 0008 Preserve the 0.9.0 release

**Status:** Accepted. It applies to every other ruling.

**Date:** 2026-12-04

## Decision

Card: none (typed)
Asked: none (typed)
Picked, 8:50 AM America/Chicago: "I want to make sure that we don't break the version 0.9.0 release in any way though"
Meaning: operationalization by Zetesis Architect: do not break the published 0.9.0 tag, release or public
API; breaking work waits for 0.10.0 after an additive deprecation in 0.9.x; `release/0.9` is the hotfix
escape. The precise rule is this ruling.

## Context

### What 0.9.0 published

Determined at `7da81a06` on 2026-12-04:

| Channel | What exists |
| --- | --- |
| Git tag | `v0.9.0`, an annotated tag (object `55672e5d`) on commit `7da81a06c8666c699803442fd0a896a3248b55d4`, "Release Zetesis 0.9.0 (#37)". `main` is at the same commit. |
| GitHub release | "Zetesis 0.9.0", release id 463570203, published 2026-11-30 9:33 AM America/Chicago (15:33 UTC), not a draft or prerelease. **No assets**: the only downloads are GitHub's source archives of the tag. Its body carries the compatibility notes and the 0.9.0 comparison summary, and links the changelog and release record at commit `4a53ef72`. Earlier releases (v0.1.7 to v0.8.0) are likewise source-only. |
| crates.io | **Nothing.** All 22 workspace packages are `publish = false` (`crates/*/Cargo.toml:8`), including the facade `zetesis`. The crates.io API reports no crate named `zetesis`, `zetesis-solve`, `zetesis-engine` or `zetesis-cli`. |
| PyPI | **Nothing of ours.** A PyPI project named `zetesis` exists (0.2.3), but it is an unrelated project (homepage `api.zetesis.science`). The repository has no Python packaging. |
| Installer | `scripts/install.sh` and `cargo install --locked --path …` build from a checkout (`INSTALL.md`). No prebuilt binary is published. The first build needs GitHub read access for the pinned themelios dependency. |

The published artifact is therefore **the source tree at the tag, the release page and notes, and the documents
that tree contains**. "The public API" is what a consumer of that tree can depend on:

1. **The command line.** `zetesis` and `zetesis-bench`: flags and their spellings, output formats, JSON fields,
   exit statuses (`crates/zetesis-cli/src/options.rs`, `docs/book/reference/commands.md`).
2. **Rust items** exported from crate roots, which a consumer reaches by a git or path dependency on the tag. The
   facade `zetesis` is the intended entry (`crates/zetesis/src/lib.rs`); `zetesis-solve`, `zetesis-engine` and
   `zetesis-cli` re-export the native vocabulary and are used directly. The consumer fixture
   `crates/zetesis/tests/fixtures/consumer` pins the facade's shape.
3. **Record and manifest formats**: benchmark and validation reports, corpus manifests and the retained
   observation JSON under `docs/book/reference/observations/`.

0.9.0 itself was not strictly additive. CHANGELOG.md:13–20 records added enum variants, a new statistics field and
changed metered-narrowing signatures. The Rust API is experimental, not SemVer-stable. This ruling holds
regardless: the owner asked that 0.9.0 not break "in any way".

## Ruling

1. **The tag and release are never touched.** No ruling's implementation moves, deletes or re-creates `v0.9.0`,
   force-pushes it, edits the release or its notes, or attaches assets to it. Changes land on `main` or on
   branches.
2. **The tag stays reproducible.** Checking out `v0.9.0` and running its own `scripts/check.sh`, `scripts/install.sh`
   and documented commands works as it did. Path moves, deletions and renames happen on `main` only, and a moved
   file is still present where the tag recorded it.
3. **Breaking means** any change that can make something valid against 0.9.0 fail to compile, run or parse, or
   change its documented output: removing or renaming a public item, changing a signature, a field's type or a
   public item's type identity, removing or reinterpreting a CLI flag, JSON field, exit status or manifest field,
   or moving a path a documented command or default names. Adding an item, flag, subcommand or optional field is
   not breaking. A deprecation adds a compiler warning and is not breaking, though it can fail a downstream build
   that denies warnings; the changelog says so.
4. **A breaking change is scheduled for 0.10.0, after a deprecation ships first, additively, in 0.9.x.** The
   deprecation names the replacement and the removal version. Each ruling that has such a part is
   `Accepted-deferred-to-0.10.0` and splits into Stage A (additive, 0.9.x) and Stage B (breaking, 0.10.0).
5. **Stage B waits for the 0.9.x release carrying Stage A.** `main` stays releasable as 0.9.x until then:
   a pull request with a breaking change merges only after that release exists. Work that is not API-affecting
   (documentation, lint tables, CI, scripts, tests) merges at any time. If a 0.9.x fix is needed while Stage B is in
   flight, it is cut from a `release/0.9` branch made at the last 0.9.x tag.
6. **Outputs stay byte-identical.** An implementation of any ruling must leave the CPU corpus's `--all` output
   and the grounding receipts unchanged at one and many workers, and must not add a new timeout, loss or storage
   refusal at the 0.9.0 resource limits (performance work in [0009](0009-performance-mandate.md) may only improve
   them).
7. **Machine check.** A 0.9.x release is cut only when a public-API diff of `zetesis`, `zetesis-solve`,
   `zetesis-engine` and `zetesis-cli` against the `v0.9.0` baseline (rustdoc-JSON based) lists additions only.
   A 0.10.0 release's diff lists exactly the breaks its changelog names.

## Consequences

- Breaking work waits behind a release and costs one extra release. The deprecation warnings are the notice
  consumers get.
- The consumer fixture, the byte-identical differential and the API diff make "not broken" a check, not a
  promise.
- Dated records (the 0.9.0 release record and its case JSON) are not rewritten to follow a move. Aliases bridge them
  ([0002](0002-corpus-consolidation.md)).

## 0.9.0 compatibility

This ruling is the compatibility rule. Per ruling:

| Ruling | Breaking for 0.9.0? | How it lands |
| --- | --- | --- |
| [0000](0000-standing-rulings.md) | No | Deletes a document on `main`; the tag keeps it. |
| [0001](0001-single-session-api.md) | **Stage B, yes** | A: additive in 0.9.x. B: removal of the engine `Grounder` identity and the prelude's `WorldView` in 0.10.0. |
| [0002](0002-corpus-consolidation.md) | **Stage B, yes** | A: index and missing inputs in 0.9.x. B: path moves in 0.10.0. |
| [0003](0003-license-mit.md) | No | No change. |
| [0004](0004-ub-mode.md) | No | New `check.sh` mode and optional scheduled workflow. |
| [0005](0005-deny-allow-attributes.md) | No | Lint tables; no source change. |
| [0006](0006-themelios-pin.md) | No | Documentation links only; the pin is unchanged. |
| [0007](0007-macos-coverage.md) | No | CI and scripts. |
| [0009](0009-performance-mandate.md) | No | Lands on `main` for post-0.9 releases; it never touches the tag or its artifacts. |

Two risks sit outside any ruling's text and are the owner's to decide:

- **The tag builds only while themelios `4c163d0d` stays reachable.** It is a git dependency in the tag's
  `Cargo.toml` and `Cargo.lock`. A force-push or branch deletion in `GregoryGelfond/themelios` would break the
  tag's build. A tag in that repository, for example `zetesis-0.9.0-pin`, would keep it reachable.
- **Deprecation can fail a downstream build that denies warnings** (ruling 0001, Stage A item 4).

## Implementation notes

For Forge:

1. Before any 0.9.x release, add the API-diff check (Ruling 7) as a release step in CONTRIBUTING and run it. Acceptance: it
   passes on the Stage A changes and fails on a deliberately removed public item.
2. Keep a regression test that builds a 0.9.0-shaped consumer (the existing fixture, plus a `Config` struct literal and
   a `Solver` use) against every 0.9.x change. Acceptance: it passes unmodified.
3. Run the CPU corpus `--all` differential at one worker before and after each ruling's implementation. Acceptance:
   byte-identical output.
4. Verify, for every pull request that implements a ruling, that `git rev-parse v0.9.0^{commit}` still prints
   `7da81a06c8666c699803442fd0a896a3248b55d4` and that the release is unchanged.

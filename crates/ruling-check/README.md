# ruling-check

Check the Decision block of a ruling note against the card it records.

The crate depends only on the standard library. It names no zetesis type, path
or configuration. Moving this directory into a repository of its own relocates
the rule set: the package, its modules and its tests travel together.
`proptest` is a dev-dependency of the round-trip tests, not of the library.

`check` reads every `*.md` file directly in a directory and returns the
diagnostics, or a fault when a note was not read. A caller maps that result to
its own exit convention. The rules are not restated outside this crate.

A field continues until the next field or a heading of level 1 or 2.
Continuation lines are joined with one space. The check reads lines as lines,
including lines inside a fenced block: a fence reader would hide a line the
section rule names.

`.cargo/mutants.toml` lists index mutations that do not terminate. While this
crate is a workspace member, cargo-mutants reads the workspace copy of that
file. The copy in this directory is the one a standalone repository reads.

## Rules

1. A typed entry has `Asked: none (typed)` and every pick is `Picked, H:MM AM|PM America/Chicago: "..."`.
2. A card entry names a title and an America/Chicago time, and `Asked` lists at least two options.
3. A pick on a card entry matches one option byte for byte, or is `Picked, typed (no option chosen): "..."`.
4. `Meaning` starts with `operationalization by <agent name>:`.
5. `Card`, `Asked` and `Picked` lines sit under `## Decision`. A `Meaning` line outside that heading is not a violation.

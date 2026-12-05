//! Check the Decision block of a ruling note against the card it records.
//!
//! The crate depends only on the standard library. It names no zetesis type,
//! path or configuration, so moving `crates/ruling-check` into a repository of
//! its own relocates the rule set. A caller maps [`check`]'s result to whatever
//! exit convention it uses.
//!
//! Five rules, each a [`Diagnostic`] variant:
//!
//! 1. A typed entry (`Card: none (typed)`) has `Asked: none (typed)` and every
//!    `Picked` line is `Picked, H:MM AM|PM America/Chicago: "..."`.
//! 2. A card entry names a title and an America/Chicago time, and its `Asked`
//!    line lists at least two options.
//! 3. A pick on a card entry is one of those options, byte for byte, or
//!    `Picked, typed (no option chosen): "..."`.
//! 4. `Meaning` starts with `operationalization by <agent name>:`.
//! 5. `Card`, `Asked` and `Picked` lines sit under a `## Decision` heading.
//!    A `Meaning` line outside that heading is not a violation.
//!
//! A field continues until the next field or a heading of level 1 or 2. The
//! continuation lines are joined with one space. The check reads lines as
//! lines, including lines inside a fenced block: a fence reader would hide a
//! line that rule 5 names.

#![forbid(unsafe_code)]

mod diagnostic;
mod model;
mod parse;
mod read;
mod rules;

pub use diagnostic::{Diagnostic, Finding, report};
pub use model::{
    Asked, Card, Decision, Entry, Located, Meaning, Meridiem, Picked, Span, TimeOfDay, Timestamp,
    render,
};
pub use read::{Fault, Limits};

use std::path::Path;

/// Check every `*.md` note directly in `dir`.
///
/// The walk is one directory deep and stops at [`Limits::default`]. An empty
/// directory is clean. A fault means a note was not read, so the result is not
/// a list of diagnostics.
///
/// # Errors
///
/// Returns a [`Fault`] when `dir` or a note cannot be read, a note is not
/// UTF-8, a markdown path is a symbolic link, or a limit is exceeded.
#[must_use = "a fault is not an empty diagnostic list"]
pub fn check(dir: &Path) -> Result<Vec<Diagnostic>, Fault> {
    check_within(dir, Limits::default())
}

/// [`check`] with explicit [`Limits`].
///
/// # Errors
///
/// See [`check`].
#[must_use = "a fault is not an empty diagnostic list"]
pub fn check_within(dir: &Path, limits: Limits) -> Result<Vec<Diagnostic>, Fault> {
    let mut diagnostics = Vec::new();
    for (path, text) in read::read_markdown(dir, limits)? {
        diagnostics.extend(rules::diagnose(&parse::scan(&path, &text, false)));
    }
    Ok(diagnostics)
}

/// The complete entries under `## Decision` in `text`.
///
/// An entry is complete when it has one `Asked` line and one `Meaning` line.
/// `path` is recorded on each span.
#[must_use]
pub fn parse(path: &Path, text: &str) -> Vec<Entry> {
    parse::entries(path, text)
}

/// Parse one Decision body, with no `## Decision` heading.
///
/// # Errors
///
/// Returns the diagnostics of a body that is not exactly one complete entry.
/// The vector is empty when the text has no field the rules can place.
#[must_use = "an incomplete entry is not a parsed entry"]
pub fn parse_entry(text: &str) -> Result<Entry, Vec<Diagnostic>> {
    parse::one_entry(text).map_err(|scan| rules::diagnose(&scan))
}

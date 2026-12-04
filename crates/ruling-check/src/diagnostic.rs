//! A rule failure, rendered the way rustc renders an error.

use std::fmt;
use std::path::PathBuf;

/// One broken rule. The variant is the rule.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Diagnostic {
    /// Rule 1. A typed entry's `Asked` and `Picked` lines are not the typed forms.
    TypedEntry(Finding),
    /// Rule 2. A card entry's `Card` or `Asked` line is not the card form.
    CardEntry(Finding),
    /// Rule 3. A `Picked` line on a card entry is not an option or a typed non-choice.
    Picked(Finding),
    /// Rule 4. `Meaning` does not start with `operationalization by <agent name>:`.
    Meaning(Finding),
    /// Rule 5. A `Card`, `Asked` or `Picked` line is outside `## Decision`.
    OutsideDecision(Finding),
}

/// What a diagnostic points at, and the words it says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    /// Note path.
    pub path: PathBuf,
    /// 1-based line.
    pub line: u32,
    /// 1-based column, in Unicode scalar values.
    pub column: u32,
    /// The physical line, without its newline.
    pub source: String,
    /// What the line holds.
    pub found: String,
    /// The form the rule requires.
    pub expected: String,
}

impl Diagnostic {
    /// The rule's name, as the rendered error states it.
    #[must_use]
    pub const fn rule(&self) -> &'static str {
        match self {
            Self::TypedEntry(_) => "typed entry",
            Self::CardEntry(_) => "card entry",
            Self::Picked(_) => "picked",
            Self::Meaning(_) => "meaning",
            Self::OutsideDecision(_) => "decision section",
        }
    }

    /// The place and the words of this diagnostic.
    #[must_use]
    pub const fn finding(&self) -> &Finding {
        match self {
            Self::TypedEntry(finding)
            | Self::CardEntry(finding)
            | Self::Picked(finding)
            | Self::Meaning(finding)
            | Self::OutsideDecision(finding) => finding,
        }
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let finding = self.finding();
        let width = finding.line.to_string().len();
        let gutter = " ".repeat(width);
        writeln!(
            formatter,
            "error: {}: {}; {}",
            self.rule(),
            finding.found,
            finding.expected
        )?;
        writeln!(
            formatter,
            "{gutter}--> {}:{}:{}",
            finding.path.display(),
            finding.line,
            finding.column
        )?;
        writeln!(formatter, "{gutter} |")?;
        writeln!(
            formatter,
            "{:>width$} | {}",
            finding.line,
            finding.source,
            width = width
        )?;
        let (pad, marks) = carets(&finding.source, finding.column);
        writeln!(formatter, "{gutter} | {pad}{marks}")
    }
}

/// The diagnostics in `diagnostics`, in order, with a blank line between them.
#[must_use]
pub fn report(diagnostics: &[Diagnostic]) -> String {
    let mut out = String::new();
    for (index, diagnostic) in diagnostics.iter().enumerate() {
        if index > 0 {
            out.push('\n');
        }
        out.push_str(&diagnostic.to_string());
    }
    out
}

fn carets(source: &str, column: u32) -> (String, String) {
    let chars = source.chars().count();
    let start = usize::try_from(column.saturating_sub(1)).unwrap_or(chars);
    let (pad, len) = if start >= chars {
        (chars, 1)
    } else {
        (start, chars - start)
    };
    (" ".repeat(pad), "^".repeat(len))
}

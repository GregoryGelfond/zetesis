//! elenctic's release, as `elenctic version` reports it, and the floor that
//! admits it.

use std::{fmt, str::FromStr};

/// A release number `MAJOR.MINOR.PATCH`, ordered by its numbers in turn.
// The derived order compares the fields in their declared order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Release {
    major: u64,
    minor: u64,
    patch: u64,
}

impl Release {
    /// Whether this release, as a floor, admits `found`: a release of the
    /// same major version, at or after the floor.
    #[must_use]
    pub(crate) fn admits(self, found: Self) -> bool {
        found.major == self.major && found >= self
    }

    /// The major version, the first of the three numbers.
    #[must_use]
    pub(crate) fn major(self) -> u64 {
        self.major
    }
}

impl fmt::Display for Release {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// The most decimal digits a number of a release may have. The oracle gate's
/// shell compares the numbers as signed 64-bit integers, which hold every
/// number of 18 digits but not every one of 19.
const DIGITS: usize = 18;

/// Text that is not three numbers of at most [`DIGITS`] decimal digits,
/// joined by dots.
#[derive(Debug)]
pub(crate) struct ParseReleaseError;

impl fmt::Display for ParseReleaseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "not a release MAJOR.MINOR.PATCH of numbers of at most {DIGITS} decimal digits"
        )
    }
}

impl std::error::Error for ParseReleaseError {}

impl FromStr for Release {
    type Err = ParseReleaseError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let numbers: Option<Vec<u64>> = text.split('.').map(number).collect();
        match numbers.as_deref() {
            Some(&[major, minor, patch]) => Ok(Self {
                major,
                minor,
                patch,
            }),
            _ => Err(ParseReleaseError),
        }
    }
}

/// The value of a numeral of at most [`DIGITS`] decimal digits, or `None` for
/// other text, including a sign, which `u64`'s own parser accepts.
fn number(numeral: &str) -> Option<u64> {
    if numeral.len() <= DIGITS && numeral.bytes().all(|byte| byte.is_ascii_digit()) {
        numeral.parse().ok()
    } else {
        None
    }
}

/// The floor that `text`, the content of `validation/elenctic-version`, holds:
/// one release, followed by at most one newline. Other white space is refused;
/// the oracle gate reads the file by the same rule.
pub(crate) fn parse_floor_file(text: &str) -> Result<Release, ParseReleaseError> {
    text.strip_suffix('\n').unwrap_or(text).parse()
}

/// The release `report`, the output of `elenctic version`, names after
/// elenctic's name, when the report names `clingo` as the clingo elenctic
/// embeds.
pub(crate) fn reported_release(report: &str, clingo: &str) -> Option<Release> {
    let (release, _) = report.strip_prefix("elenctic ")?.split_once(' ')?;
    if report.contains(&format!("clingo {clingo} ")) {
        release.parse().ok()
    } else {
        None
    }
}

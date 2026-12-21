//! Releases `MAJOR.MINOR.PATCH` of external tools and the floor rule that
//! admits them: a floor admits each release of its own major version at or
//! after it, comparing the major, minor and patch numbers in turn as integers.

use std::{fmt, str::FromStr};

/// A release number `MAJOR.MINOR.PATCH`, ordered by its numbers in turn.
// The derived order compares the fields in their declared order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Release {
    major: u64,
    minor: u64,
    patch: u64,
}

impl Release {
    /// Whether this release, as a floor, admits `found`: a release of the
    /// same major version, at or after the floor.
    #[must_use]
    pub fn admits(self, found: Self) -> bool {
        found.major == self.major && found >= self
    }

    /// The major version, the first of the three numbers.
    #[must_use]
    pub fn major(self) -> u64 {
        self.major
    }
}

impl fmt::Display for Release {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// The most decimal digits a number of a release may have, leading zeros
/// included. The oracle gate's shell compares the numbers as signed 64-bit
/// integers, which hold every number of 18 digits but not every one of 19.
pub const DIGITS: usize = 18;

/// The most bytes a floor file holds: three numbers of at most [`DIGITS`]
/// digits, the two dots between them and a newline. A reader that takes one
/// byte more can refuse a longer file without reading the rest of it.
pub const MAX_FLOOR_FILE_BYTES: usize = 3 * DIGITS + 2 + 1;

/// Text that is not three numbers of at most [`DIGITS`] decimal digits,
/// joined by dots.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParseReleaseError;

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
        // Splitting stops at a fourth piece, which refuses the text: nothing
        // after it is split or kept.
        let mut numerals = text.split('.');
        let mut next = || numerals.next().map(number);
        match (next(), next(), next(), next()) {
            (Some(major), Some(minor), Some(patch), None) => Ok(Self {
                major: major?,
                minor: minor?,
                patch: patch?,
            }),
            _ => Err(ParseReleaseError),
        }
    }
}

/// The value of a numeral of at most [`DIGITS`] decimal digits; other text,
/// including a sign, which `u64`'s own parser accepts, is refused.
fn number(numeral: &str) -> Result<u64, ParseReleaseError> {
    if numeral.len() <= DIGITS && numeral.bytes().all(|byte| byte.is_ascii_digit()) {
        numeral.parse().map_err(|_| ParseReleaseError)
    } else {
        Err(ParseReleaseError)
    }
}

/// The floor that `text`, the content of a floor file such as
/// `validation/cargo-llvm-cov-version`, holds: one release, followed by at
/// most one newline. The coverage gate and the elenctic contract test read
/// no more of their floor files than one byte past
/// [`MAX_FLOOR_FILE_BYTES`], and parse what they read with this function;
/// the oracle gate's shell reads `validation/elenctic-version` by the same
/// rule.
///
/// # Errors
///
/// Refuses other white space and text that is not a release.
pub fn parse_floor_file(text: &str) -> Result<Release, ParseReleaseError> {
    text.strip_suffix('\n').unwrap_or(text).parse()
}

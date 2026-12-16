//! Bounded reads of regular files: a file's bytes are read only up to a
//! stated ceiling, and a file past it is refused before more is held.

use std::fmt;
use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

/// Why a file's bytes were not read.
#[derive(Debug)]
pub enum Error {
    /// The file could not be opened or read.
    Io(io::Error),
    /// The file was refused before all of it was read.
    Refused(Refusal),
}

/// A file refused before all of it was read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The path names something other than a regular file.
    Irregular,
    /// The file holds more than `maximum` bytes.
    Oversized {
        /// Bytes seen: the file's length, or, for a file that grew while it
        /// was read, the `maximum + 1` read before the read stopped.
        observed: u128,
        /// The inclusive ceiling.
        maximum: usize,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => error.fmt(formatter),
            Self::Refused(refusal) => refusal.fmt(formatter),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::Refused(_) => None,
        }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Irregular => formatter.write_str("not a regular file"),
            Self::Oversized { maximum, .. } => write!(formatter, "more than {maximum} bytes"),
        }
    }
}

/// The bytes of the regular file at `path`, at most `maximum` of them.
///
/// The file's length is checked before it is read, and no more than
/// `maximum + 1` bytes are read, so that a file that grows while it is read
/// is refused too. Costs one open, one metadata query and the bytes read.
///
/// # Errors
/// [`Error::Io`] when the file cannot be opened or read, and
/// [`Error::Refused`] for a file that is not regular or holds more than
/// `maximum` bytes.
pub fn read(path: &Path, maximum: usize) -> Result<Vec<u8>, Error> {
    let file = File::open(path).map_err(Error::Io)?;
    let metadata = file.metadata().map_err(Error::Io)?;
    if !metadata.is_file() {
        return Err(Error::Refused(Refusal::Irregular));
    }
    within(u128::from(metadata.len()), maximum)?;
    let cap = u64::try_from(maximum).unwrap_or(u64::MAX).saturating_add(1);
    let mut bytes = Vec::new();
    file.take(cap).read_to_end(&mut bytes).map_err(Error::Io)?;
    within(bytes.len() as u128, maximum)?;
    Ok(bytes)
}

/// Refuse `observed` bytes past the inclusive `maximum`.
fn within(observed: u128, maximum: usize) -> Result<(), Error> {
    if observed > maximum as u128 {
        Err(Error::Refused(Refusal::Oversized { observed, maximum }))
    } else {
        Ok(())
    }
}

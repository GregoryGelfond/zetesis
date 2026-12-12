//! Batches of the corpus (ruling 0018) and contracts on solver-reported
//! displays.
//!
//! A batch is a named list of corpus ids in `corpus/batches/<name>.json`.
//! Loading one checks that the committed corpus index is current, reads each
//! program and the files it includes, checks every file against the digest
//! the index records, and reads each program's contract from the elenctic
//! annotations of its leading comments. Contracts describe selected reported
//! displays; they do not implement consequence computation.

pub(crate) mod annotations;
mod contract;
mod document;
mod edits;

use std::fmt;
use std::path::{Path, PathBuf};

pub use crate::corpus_index::{BATCHES, Profile};
pub use contract::{Contract, ContractMismatch, Family, Satisfiability};
pub use document::{Case, Corpus, Source};
pub use edits::{Edit, derive_source};

/// The batch of every program taken from kr-domains, each checked against
/// the contract in its file.
pub const CORRECTNESS: &str = "correctness";

/// Inclusive input ceilings; zero means zero. These are acceptance limits,
/// not allocator overhead or process RSS estimates.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    /// Bytes of a batch or manifest file.
    pub manifest_bytes: usize,
    /// Bytes in one source file.
    pub source_bytes: usize,
    /// Combined bytes of every file a batch reads.
    pub total_source_bytes: usize,
    /// Distinct files a batch reads, programs and includes together.
    pub files: usize,
    /// Programs in a batch.
    pub cases: usize,
    /// Printed-symbol occurrences across all witness and required-symbol contracts.
    pub contract_symbols: usize,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            manifest_bytes: 1_048_576,
            source_bytes: 1_048_576,
            total_source_bytes: 4_194_304,
            files: 4096,
            cases: 4096,
            contract_symbols: 65_536,
        }
    }
}

/// Quantity refused while establishing corpus integrity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Resource {
    /// Bytes of a batch or manifest file.
    ManifestBytes,
    /// Bytes in one source file.
    SourceBytes,
    /// Combined bytes of a batch's files.
    TotalSourceBytes,
    /// Distinct files of a batch.
    Files,
    /// Runnable cases.
    Cases,
    /// Printed-symbol occurrences in contracts.
    ContractSymbols,
}

/// A refusal to establish corpus integrity, never a solver verdict.
#[derive(Debug)]
pub enum Error {
    /// Storage for a bounded source derivation could not be reserved.
    Allocation(std::collections::TryReserveError),
    /// Filesystem operation failed.
    Io {
        /// Input path.
        path: PathBuf,
        /// Underlying filesystem error.
        source: std::io::Error,
    },
    /// A batch or manifest does not obey its JSON schema.
    Json(serde_json::Error),
    /// The corpus index is not current, or cannot be read.
    Index(crate::corpus_index::Error),
    /// A source is not UTF-8.
    Utf8(std::string::FromUtf8Error),
    /// An inclusive ceiling was exceeded.
    Limit {
        /// Refused quantity.
        resource: Resource,
        /// Observed quantity.
        observed: u128,
        /// Inclusive ceiling.
        limit: usize,
    },
    /// Bytes do not match the pinned identity.
    Digest {
        /// Relative input name.
        path: String,
        /// Required SHA-256.
        expected: String,
        /// Observed SHA-256.
        actual: String,
    },
    /// An input path is not confined to its selected root.
    Path(String),
    /// A file inside its selected root, named by its resolved path, is not a
    /// regular file.
    Irregular(PathBuf),
    /// A batch, its ids or a program's contract is inconsistent.
    Contract(String),
}
/// This corpus's confined, bounded file reads, failing in its own error type.
pub(crate) type Files = crate::corpus_files::Files<Error>;

impl crate::corpus_files::Failure for Error {
    type Resource = Resource;
    fn io(path: &Path, source: std::io::Error) -> Self {
        Self::Io {
            path: path.to_owned(),
            source,
        }
    }
    fn unconfined(text: String) -> Self {
        Self::Path(text)
    }
    fn irregular(path: &Path) -> Self {
        Self::Irregular(path.to_owned())
    }
    fn limit(resource: Resource, observed: u128, limit: usize) -> Self {
        Self::Limit {
            resource,
            observed,
            limit,
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Allocation(error) => write!(f, "examples source allocation: {error}"),
            Self::Io { path, source } => write!(f, "{}: {source}", path.display()),
            Self::Json(error) => write!(f, "examples manifest: {error}"),
            Self::Index(error) => write!(f, "corpus index: {error}"),
            Self::Utf8(error) => write!(f, "examples source: {error}"),
            Self::Limit {
                resource,
                observed,
                limit,
            } => {
                write!(f, "examples {resource:?} {observed} exceeds {limit}")
            }
            Self::Digest {
                path,
                expected,
                actual,
            } => {
                write!(f, "{path}: SHA-256 {actual} differs from {expected}")
            }
            Self::Path(path) => write!(f, "examples path is not confined: {path}"),
            Self::Irregular(path) => {
                write!(f, "examples file is not a regular file: {}", path.display())
            }
            Self::Contract(detail) => write!(f, "examples contract: {detail}"),
        }
    }
}

impl crate::corpus_files::Sealed for Error {
    fn digest(path: String, expected: String, actual: String) -> Self {
        Self::Digest {
            path,
            expected,
            actual,
        }
    }
}
impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Allocation(error) => Some(error),
            Self::Io { source, .. } => Some(source),
            Self::Json(error) => Some(error),
            Self::Index(error) => Some(error),
            Self::Utf8(error) => Some(error),
            _ => None,
        }
    }
}

/// Load the batch `batch` of the corpus under the repository `root`, and
/// record the SHA-256 of every file's bytes as read. No digest is checked
/// against an earlier seal: an edited program keeps its id and is loaded
/// with its new digest. No external tool or solver is consulted.
///
/// # Errors
/// Refuses an invalid corpus index ([`Error::Index`]), an unknown or repeated
/// id, unconfined paths ([`Error::Path`]), irregular files
/// ([`Error::Irregular`]), a missing or inconsistent contract, an annotation
/// in an included file, or exceeded limits.
pub fn load(root: &Path, batch: &str, limits: Limits) -> Result<Corpus, Error> {
    document::load::<Contract>(root, batch, limits)
}

/// Load the batch `batch` as [`load`] does, without reading any contract: for
/// a caller that reads each program's header itself. Included files must
/// still carry no annotations.
///
/// # Errors
/// As [`load`], except for the contract.
pub fn load_sources(root: &Path, batch: &str, limits: Limits) -> Result<Corpus<()>, Error> {
    document::load::<()>(root, batch, limits)
}

/// The contract the header of `text` states, for tests that build a case
/// without a corpus.
///
/// # Errors
/// As a corpus program's header would be refused.
#[cfg(test)]
pub(crate) fn header_contract(text: &str) -> Result<Contract, Error> {
    annotations::contract("synthetic.lp", text)
}

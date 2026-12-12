//! Exact selected clingo sources, provenance, and complete model contracts.
//!
//! Normal verification reads only the curated manifest, license, and `.lp`
//! files. The manifest and license stay under `validation/upstream`; each
//! case's program is a file of the repository corpus (ruling 0018), named by
//! its repository-relative path. Preserved assertion excerpts independently decode to those source
//! bytes and helper expectations. Verification never reads C++ files or runs a solver.
//! Upstream hashes, notices and spans are recorded provenance: checking the
//! original span correspondence requires retrieving the linked upstream files.

mod document;
mod contracts;
mod assertion;

use std::fmt;
use std::path::{Path, PathBuf};

pub use document::{Case, Contract, Corpus, Origin, Provenance};

/// The curated manifest, relative to the repository root.
pub const MANIFEST_PATH: &str = "validation/upstream/clingo-5.8.2/curated/manifest.json";
/// Immutable curated target identity, independent of native admission labels.
pub const MANIFEST_SHA256: &str =
    "1e4c912325c21c14315d2a84447a4f9a0685f355f4718626b3ed16d367de004e";
/// The MIT notice of the selected assertions, relative to the repository root.
pub const LICENSE_PATH: &str = "validation/upstream/clingo-5.8.2/curated/LICENSE.md";
/// The folders whose files a curated campaign reads, under the repository
/// `root`: the corpus and the folder of the manifest and notice. A report
/// must be written outside both.
#[must_use]
pub fn input_directories(root: &Path) -> Vec<PathBuf> {
    let curated = Path::new(MANIFEST_PATH)
        .parent()
        .unwrap_or_else(|| Path::new(MANIFEST_PATH));
    vec![root.join(crate::corpus_index::CORPUS), root.join(curated)]
}
/// Original clingo revision of these selected assertions.
pub const UPSTREAM_REVISION: &str = "a99ffb2a58293c68b28fcc283a1d1c9ccad900fe";
pub(super) const CASE_COUNT: usize = 24;
pub(super) const LICENSE_SHA256: &str =
    "8de01c48f0adf249cd631e7320fbf4f15b6f5c25ddb18cdf1410c95c9f0c445d";

/// Inclusive serialized-input and retained-source ceilings. Zero means zero.
/// JSON allocations are bounded by the manifest byte ceiling; these measures
/// do not claim allocator overhead or RSS. Assertion decoding uses temporary
/// storage linear in each excerpt, bounded by the manifest byte ceiling.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    /// Maximum serialized manifest bytes, including assertion excerpts.
    pub manifest_bytes: usize,
    /// Maximum bytes in one decoded source file.
    pub source_bytes: usize,
    /// Maximum combined bytes of retained decoded source files.
    pub total_source_bytes: usize,
    /// Maximum bytes in the retained MIT license.
    pub license_bytes: usize,
    /// Maximum cases before processing their source files.
    pub cases: usize,
    /// Maximum recorded full-model occurrences across the corpus.
    pub models: usize,
    /// Maximum atom occurrences across all recorded full models.
    pub atoms: usize,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            manifest_bytes: 1_048_576,
            source_bytes: 65_536,
            total_source_bytes: 1_048_576,
            license_bytes: 1_048_576,
            cases: 24,
            models: 4_096,
            atoms: 65_536,
        }
    }
}

/// A precisely scoped corpus integrity resource.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Resource {
    /// Serialized manifest bytes.
    ManifestBytes,
    /// Bytes of one decoded source.
    SourceBytes,
    /// Combined retained source bytes.
    TotalSourceBytes,
    /// Bytes of the retained license.
    LicenseBytes,
    /// Case records.
    Cases,
    /// Full-model occurrences, retaining multiplicities.
    Models,
    /// Atom occurrences in full-model records.
    Atoms,
}

/// A refusal to establish integrity, never a semantic solver verdict.
#[derive(Debug)]
pub enum Error {
    /// Filesystem operation failed at the named path.
    Io {
        /// Relevant path.
        path: PathBuf,
        /// Underlying filesystem failure.
        source: std::io::Error,
    },
    /// Serialized data is outside the declared schema.
    Json(serde_json::Error),
    /// An inclusive resource ceiling was exceeded.
    Limit {
        /// Measured resource.
        resource: Resource,
        /// Requested amount.
        observed: u128,
        /// Inclusive allowance.
        limit: usize,
    },
    /// Source, license, or manifest bytes differ from their seal.
    Digest {
        /// Named input.
        path: String,
        /// Required SHA-256.
        expected: String,
        /// Observed SHA-256.
        actual: String,
    },
    /// A relative path is not confined to the chosen root.
    Path(String),
    /// A file inside the chosen root, named by its resolved path, is not a
    /// regular file.
    Irregular(PathBuf),
    /// A case, provenance, or model contract is inconsistent.
    Contract(String),
    /// A preserved assertion uses spelling outside the declared literal subset.
    Literal(String),
}
/// This corpus's confined, bounded file reads, failing in its own error type.
type Files = crate::corpus_files::Files<Error>;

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
    fn digest(path: String, expected: String, actual: String) -> Self {
        Self::Digest {
            path,
            expected,
            actual,
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, source } => write!(formatter, "{}: {source}", path.display()),
            Self::Json(error) => write!(formatter, "corpus document: {error}"),
            Self::Limit {
                resource,
                observed,
                limit,
            } => write!(formatter, "corpus {resource:?} {observed} exceeds {limit}"),
            Self::Digest {
                path,
                expected,
                actual,
            } => write!(
                formatter,
                "{path}: SHA-256 {actual} differs from {expected}"
            ),
            Self::Path(path) => write!(formatter, "corpus path is not confined: {path}"),
            Self::Irregular(path) => write!(
                formatter,
                "corpus file is not a regular file: {}",
                path.display()
            ),
            Self::Contract(reason) => write!(formatter, "corpus contract: {reason}"),
            Self::Literal(reason) => {
                write!(formatter, "unsupported C++ literal contract: {reason}")
            }
        }
    }
}
impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            Self::Json(error) => Some(error),
            _ => None,
        }
    }
}
impl From<serde_json::Error> for Error {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error)
    }
}

/// Verify the pinned curated target and retain its exact UTF-8 source bytes.
/// `root` is the repository root, which holds [`MANIFEST_PATH`],
/// [`LICENSE_PATH`] and each case's corpus program. Returned paths describe verified inputs; later filesystem changes do not
/// change the retained sources. No original C++ files or subprocesses are read.
/// Original-file spans are recorded metadata, not freshly authenticated by this
/// operation. Retained assertion excerpts are decoded and checked against sources.
///
/// # Errors
/// Refuses changed seals, malformed/duplicate contracts, unconfined paths
/// ([`Error::Path`]), files inside `root` that are not regular files
/// ([`Error::Irregular`]), invalid UTF-8, missing files, or exceeded inclusive
/// ceilings.
pub fn open(root: &Path, limits: Limits) -> Result<Corpus, Error> {
    let root = Files::canonical(root)?;
    let bytes = Files::read(
        &Files::confined(&root, MANIFEST_PATH)?,
        limits.manifest_bytes,
        Resource::ManifestBytes,
    )?;
    Files::digest(MANIFEST_PATH, &bytes, MANIFEST_SHA256)?;
    let document: document::Document = serde_json::from_slice(&bytes)?;
    document::load(root, document, limits)
}

#[cfg(test)]
mod tests;

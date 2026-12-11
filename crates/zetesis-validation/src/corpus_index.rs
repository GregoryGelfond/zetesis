//! The schema 3 corpus index of rulings 0002 and 0017: a stable id for every
//! program zetesis is validated or measured against, over the files' current
//! locations.
//!
//! [`build`] derives the index from the source manifests and the files on
//! disk. It reads every file of every program, recomputes its SHA-256 and
//! parses its `#include` directives, and refuses any difference from what a
//! manifest records. [`check`] also requires the committed
//! [`INDEX_PATH`] to equal what [`build`] renders, so an index that has not
//! been regenerated after a change is refused. Neither runs a solver.

mod collect;
mod model;
#[cfg(test)]
mod tests;

use std::collections::{BTreeSet, VecDeque};
use std::fmt;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};
use themelios_syntax::{dialect::Dialect, parse::parse_str};

pub use model::{
    ContractRef, DerivedFrom, Entry, File, Flag, Include, Index, Origin, OriginKind, Panel,
    PanelEntry, Retired, SourceManifest,
};

/// The committed index, relative to the repository root.
pub const INDEX_PATH: &str = "validation/corpus/index.json";

/// Largest file the index reads, in bytes.
pub const MAX_FILE_BYTES: u64 = 16 * 1024 * 1024;

/// Why the index could not be built or does not match.
#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
    /// A file could not be read.
    Io {
        /// Repository-relative path.
        path: String,
        /// The underlying failure.
        error: std::io::Error,
    },
    /// A file exceeds [`MAX_FILE_BYTES`].
    TooLarge {
        /// Repository-relative path.
        path: String,
        /// Its size in bytes.
        bytes: u64,
    },
    /// A manifest is not the JSON its reader expects.
    Json {
        /// Repository-relative path.
        path: String,
        /// The underlying failure.
        error: serde_json::Error,
    },
    /// A manifest's shape or content is outside what the index supports.
    Manifest {
        /// Repository-relative path.
        path: String,
        /// What is wrong.
        detail: String,
    },
    /// A file's bytes differ from the digest a manifest records for them.
    Digest {
        /// Repository-relative path.
        path: String,
        /// The recorded digest.
        recorded: String,
        /// The digest of the bytes on disk.
        actual: String,
    },
    /// A program file cannot be parsed for its includes.
    Syntax {
        /// Repository-relative path.
        path: String,
    },
    /// An include cannot be resolved inside the repository, or differs from
    /// the manifest's record of it.
    Include {
        /// Repository-relative path of the including file.
        path: String,
        /// What is wrong.
        detail: String,
    },
    /// Two entries share an id or an alias.
    Duplicate {
        /// The shared value.
        value: String,
    },
    /// A panel names an id that no entry has.
    UnknownPanelEntry {
        /// The panel.
        panel: String,
        /// The missing id.
        id: String,
    },
    /// The committed index differs from the one the manifests give.
    Stale {
        /// The first differing line, counted from 1.
        line: usize,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, error } => write!(formatter, "{path}: {error}"),
            Self::TooLarge { path, bytes } => write!(
                formatter,
                "{path}: {bytes} bytes exceed the {MAX_FILE_BYTES}-byte limit"
            ),
            Self::Json { path, error } => write!(formatter, "{path}: {error}"),
            Self::Manifest { path, detail } | Self::Include { path, detail } => {
                write!(formatter, "{path}: {detail}")
            }
            Self::Digest {
                path,
                recorded,
                actual,
            } => write!(
                formatter,
                "{path}: SHA-256 is {actual}, but the manifest records {recorded}"
            ),
            Self::Syntax { path } => {
                write!(formatter, "{path}: the parser reports syntax errors")
            }
            Self::Duplicate { value } => {
                write!(formatter, "`{value}` names more than one entry")
            }
            Self::UnknownPanelEntry { panel, id } => {
                write!(formatter, "panel `{panel}` names `{id}`, which is no entry")
            }
            Self::Stale { line } => write!(
                formatter,
                "{INDEX_PATH} differs from the manifests at line {line}; regenerate it with \
                 `zetesis-corpus index`"
            ),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { error, .. } => Some(error),
            Self::Json { error, .. } => Some(error),
            _ => None,
        }
    }
}

/// What [`check`] verified.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Summary {
    /// Entries in the index.
    pub entries: usize,
    /// Distinct files read.
    pub files: usize,
    /// Panels in the index.
    pub panels: usize,
}

/// Derive the index from the manifests and files under the repository
/// `root`.
///
/// Cost: one read, digest and parse of each program file per entry that
/// reaches it, each file at most [`MAX_FILE_BYTES`].
///
/// # Errors
/// Refuses unreadable or oversized files, manifests outside the supported
/// shapes, digests or includes that differ from a manifest, duplicate ids or
/// aliases, and panels that name a missing entry.
pub fn build(root: &Path) -> Result<Index, Error> {
    collect::index(root)
}

/// The index as committed: pretty JSON with a final newline.
///
/// # Panics
/// Never: every field is a string, number, list or string-keyed map of
/// these, which JSON serialization cannot refuse.
#[must_use]
pub fn render(index: &Index) -> String {
    let mut text = serde_json::to_string_pretty(index)
        .expect("an index holds only strings, numbers, lists and string-keyed maps");
    text.push('\n');
    text
}

/// Build the index and require the committed [`INDEX_PATH`] to equal it.
///
/// # Errors
/// Any [`build`] refusal, an unreadable index file, or [`Error::Stale`].
pub fn check(root: &Path) -> Result<Summary, Error> {
    let index = build(root)?;
    let expected = render(&index);
    let committed = read(root, INDEX_PATH)?;
    if committed != expected.as_bytes() {
        let committed = String::from_utf8_lossy(&committed);
        let line = expected
            .lines()
            .zip(committed.lines())
            .position(|(left, right)| left != right)
            .unwrap_or_else(|| expected.lines().count().min(committed.lines().count()))
            + 1;
        return Err(Error::Stale { line });
    }
    let files: BTreeSet<&str> = index
        .entries
        .iter()
        .flat_map(|entry| entry.files.iter().map(|file| file.path.as_str()))
        .collect();
    Ok(Summary {
        entries: index.entries.len(),
        files: files.len(),
        panels: index.panels.len(),
    })
}

/// The bytes of a repository file, refusing one beyond [`MAX_FILE_BYTES`].
fn read(root: &Path, path: &str) -> Result<Vec<u8>, Error> {
    let full: PathBuf = root.join(path);
    let io = |error| Error::Io {
        path: path.to_owned(),
        error,
    };
    let bytes = std::fs::metadata(&full).map_err(io)?.len();
    if bytes > MAX_FILE_BYTES {
        return Err(Error::TooLarge {
            path: path.to_owned(),
            bytes,
        });
    }
    std::fs::read(&full).map_err(io)
}

/// Lowercase hexadecimal SHA-256.
fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .fold(String::with_capacity(64), |mut text, byte| {
            use std::fmt::Write as _;
            let _ = write!(text, "{byte:02x}");
            text
        })
}

/// `relative` resolved lexically against the directory `base`, both with
/// `/`; `None` when it is absolute or leaves the repository root.
fn resolve(base: &str, relative: &str) -> Option<String> {
    if relative.starts_with('/') {
        return None;
    }
    let mut parts: Vec<&str> = base.split('/').filter(|part| !part.is_empty()).collect();
    for part in relative.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            name => parts.push(name),
        }
    }
    Some(parts.join("/"))
}

/// The directory of a repository-relative file path.
fn parent(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(directory, _)| directory)
}

/// The file's includes, parsed and resolved from its directory.
fn includes(root: &Path, path: &str, bytes: &[u8]) -> Result<Vec<Include>, Error> {
    let syntax = || Error::Syntax {
        path: path.to_owned(),
    };
    let text = std::str::from_utf8(bytes).map_err(|_| syntax())?;
    let parsed = parse_str(text, Dialect::Clingo).map_err(|_| syntax())?;
    if !parsed.diagnostics().is_empty() {
        return Err(syntax());
    }
    let include = |detail: &str| Error::Include {
        path: path.to_owned(),
        detail: detail.to_owned(),
    };
    let mut found = Vec::new();
    for statement in parsed.tree().statements() {
        let themelios_syntax::ast::Statement::Include(directive) = statement else {
            continue;
        };
        let spelling = directive
            .path()
            .ok_or_else(|| include("a library include names no repository file"))?
            .value(Dialect::Clingo)
            .map_err(|_| include("an include spelling cannot be read"))?;
        let target = resolve(parent(path), &spelling).ok_or_else(|| {
            include(&format!(
                "`{spelling}` is absolute or leaves the repository"
            ))
        })?;
        if !root.join(&target).is_file() {
            return Err(include(&format!("`{spelling}` names no file ({target})")));
        }
        found.push(Include { spelling, target });
    }
    Ok(found)
}

/// The program and every file it includes, transitively, each once, in
/// breadth-first discovery order.
fn closure(root: &Path, program: &str) -> Result<Vec<File>, Error> {
    let mut seen = BTreeSet::from([program.to_owned()]);
    let mut queue = VecDeque::from([program.to_owned()]);
    let mut files = Vec::new();
    while let Some(path) = queue.pop_front() {
        let bytes = read(root, &path)?;
        let includes = includes(root, &path, &bytes)?;
        for include in &includes {
            if seen.insert(include.target.clone()) {
                queue.push_back(include.target.clone());
            }
        }
        files.push(File {
            sha256: sha256(&bytes),
            path,
            includes,
        });
    }
    Ok(files)
}

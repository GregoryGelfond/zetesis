//! The schema 3 corpus index of rulings 0002 and 0017: a stable id for every
//! program zetesis is validated or measured against, over the files' current
//! locations.
//!
//! [`build`] derives the index from the source manifests and the files on
//! disk. It admits every manifest as the campaign that runs it does, with the
//! same seals; reads every program file inside the repository, at most
//! [`MAX_FILE_BYTES`] of it; recomputes its SHA-256 and parses its `#include`
//! directives; and refuses any difference from what a manifest records.
//!
//! The committed [`INDEX_PATH`] is the registry of ids. An entry whose bytes
//! and contract are unchanged keeps its id, also when its files move. An entry
//! whose bytes or contract changed, or that is gone, is refused until its id
//! is retired with [`retire`], so a saved report always names exactly one
//! program. [`check`] also requires the committed file to equal what
//! [`build`] renders. Nothing here runs a solver.

mod collect;
mod model;
mod registry;
#[cfg(test)]
mod tests;

use std::collections::{BTreeSet, VecDeque};
use std::fmt;
use std::path::Path;

use themelios_syntax::{dialect::Dialect, parse::parse_str};

use crate::corpus_files::{self, Failure};
use crate::digest::sha256;

pub use model::{
    ContractRef, DerivedFrom, Entry, File, Flag, Include, Index, Origin, OriginKind, Panel,
    PanelEntry, Retired, SourceManifest,
};

/// The committed index, relative to the repository root.
pub const INDEX_PATH: &str = "validation/corpus/index.json";

/// Largest file the index reads or writes, in bytes.
pub const MAX_FILE_BYTES: usize = 16 * 1024 * 1024;

/// The confined, bounded reads of the corpus index.
type Files = corpus_files::Files<Error>;

/// Why the index could not be built, written or verified.
#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
    /// A file could not be read or written.
    Io {
        /// The path.
        path: String,
        /// The underlying failure.
        error: std::io::Error,
    },
    /// A path names something outside the repository root.
    Unconfined {
        /// The path as written.
        path: String,
    },
    /// A path names something other than a regular file.
    Irregular {
        /// The path.
        path: String,
    },
    /// A file exceeds [`MAX_FILE_BYTES`].
    TooLarge {
        /// The path.
        path: String,
        /// Its size in bytes, as far as it was read.
        bytes: u128,
    },
    /// A manifest or the committed index is not the JSON expected.
    Json {
        /// Repository-relative path.
        path: String,
        /// The underlying failure.
        error: serde_json::Error,
    },
    /// A manifest is refused by its campaign's admission, or is outside what
    /// the index supports.
    Manifest {
        /// Repository-relative path.
        path: String,
        /// What is wrong.
        detail: String,
    },
    /// Bytes differ from the digest recorded for them.
    Digest {
        /// Repository-relative path, or what the bytes are.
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
    /// Two entries share an id or an alias, or a live id is also retired.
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
    /// The bytes or contract of a registered id changed.
    Changed {
        /// The id.
        id: String,
    },
    /// A registered id names no program any more.
    Vanished {
        /// The id.
        id: String,
    },
    /// [`retire`] was asked for an id that no entry has.
    UnknownId {
        /// The id.
        id: String,
    },
    /// The committed index differs from the one the manifests give.
    Stale {
        /// The line of the first differing byte, counted from 1.
        line: usize,
    },
}

impl Error {
    /// The same failure, naming the repository-relative `path` in place of
    /// the resolved one.
    fn at(self, path: &str) -> Self {
        let path = path.to_owned();
        match self {
            Self::Io { error, .. } => Self::Io { path, error },
            Self::Irregular { .. } => Self::Irregular { path },
            Self::TooLarge { bytes, .. } => Self::TooLarge { path, bytes },
            other => other,
        }
    }
}

impl Failure for Error {
    type Resource = ();

    fn io(path: &Path, error: std::io::Error) -> Self {
        Self::Io {
            path: path.display().to_string(),
            error,
        }
    }

    fn unconfined(path: String) -> Self {
        Self::Unconfined { path }
    }

    fn irregular(path: &Path) -> Self {
        Self::Irregular {
            path: path.display().to_string(),
        }
    }

    fn limit((): (), observed: u128, _limit: usize) -> Self {
        Self::TooLarge {
            path: String::new(),
            bytes: observed,
        }
    }

    fn digest(path: String, recorded: String, actual: String) -> Self {
        Self::Digest {
            path,
            recorded,
            actual,
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, error } => write!(formatter, "{path}: {error}"),
            Self::Unconfined { path } => {
                write!(formatter, "{path}: names something outside the repository")
            }
            Self::Irregular { path } => write!(formatter, "{path}: not a regular file"),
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
                "{path}: SHA-256 is {actual}, but {recorded} is recorded"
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
            Self::Changed { id } => write!(
                formatter,
                "the bytes or contract of `{id}` changed; retire it with \
                 `zetesis-corpus retire {id} --reason <why>`"
            ),
            Self::Vanished { id } => write!(
                formatter,
                "`{id}` names no program any more; retire it with \
                 `zetesis-corpus retire {id} --reason <why>`"
            ),
            Self::UnknownId { id } => write!(formatter, "`{id}` is no entry of {INDEX_PATH}"),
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
/// `root`, with the ids the committed [`INDEX_PATH`] registers, if it exists.
///
/// Cost: each manifest's campaign admission, and one bounded read, digest
/// and parse of each program file per entry that reaches it.
///
/// # Errors
/// Refuses unreadable, unconfined or oversized files; manifests their
/// campaign refuses or whose seal differs; digests or includes that differ
/// from a manifest; [`Error::Changed`] and [`Error::Vanished`] ids; duplicate
/// ids or aliases; and panels that name a missing entry.
pub fn build(root: &Path) -> Result<Index, Error> {
    let root = Files::canonical(root)?;
    let prior = committed(&root)?;
    registry::assign(prior.as_ref(), collect::index(&root)?)
}

/// Build the index and replace the committed [`INDEX_PATH`] with it. A
/// failure leaves the committed file as it was.
///
/// # Errors
/// Any [`build`] refusal, a rendered index beyond [`MAX_FILE_BYTES`], or a
/// failed write.
pub fn write(root: &Path) -> Result<Index, Error> {
    let index = build(root)?;
    persist(&Files::canonical(root)?, &index)?;
    Ok(index)
}

/// Retire the id `id` of the committed index for `reason`, and write the
/// index rebuilt without it. A program still at the retired entry's place
/// gets a new id, which the retirement names as its replacement.
///
/// # Errors
/// [`Error::UnknownId`], or any [`write()`] refusal.
pub fn retire(root: &Path, id: &str, reason: &str) -> Result<Index, Error> {
    let root = Files::canonical(root)?;
    let mut prior = committed(&root)?.ok_or_else(|| Error::UnknownId { id: id.to_owned() })?;
    let position = prior
        .entries
        .iter()
        .position(|entry| entry.id == id)
        .ok_or_else(|| Error::UnknownId { id: id.to_owned() })?;
    prior.entries.remove(position);
    prior.retired.push(Retired {
        id: id.to_owned(),
        replaced_by: None,
        reason: reason.to_owned(),
    });
    let index = registry::assign(Some(&prior), collect::index(&root)?)?;
    persist(&root, &index)?;
    Ok(index)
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

/// Build the index and require the committed [`INDEX_PATH`] to equal it
/// byte for byte.
///
/// # Errors
/// Any [`build`] refusal, an unreadable index file, or [`Error::Stale`].
pub fn check(root: &Path) -> Result<Summary, Error> {
    let index = build(root)?;
    let expected = render(&index);
    let committed = read(&Files::canonical(root)?, INDEX_PATH)?;
    if committed != expected.as_bytes() {
        return Err(Error::Stale {
            line: first_difference(expected.as_bytes(), &committed),
        });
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

/// The line, counted from 1, of the first byte where `left` and `right`
/// differ, or where the shorter one ends.
fn first_difference(left: &[u8], right: &[u8]) -> usize {
    let at = left
        .iter()
        .zip(right)
        .position(|(left, right)| left != right)
        .unwrap_or(left.len().min(right.len()));
    // Splitting at each newline gives one more piece than there are newlines.
    left[..at].split(|byte| *byte == b'\n').count()
}

/// The committed index, if the file exists.
fn committed(root: &Path) -> Result<Option<Index>, Error> {
    if !root.join(INDEX_PATH).exists() {
        return Ok(None);
    }
    let bytes = read(root, INDEX_PATH)?;
    serde_json::from_slice(&bytes)
        .map(Some)
        .map_err(|error| Error::Json {
            path: INDEX_PATH.to_owned(),
            error,
        })
}

/// Replace the committed index through a staged file in its directory,
/// keeping the existing file's permissions.
fn persist(root: &Path, index: &Index) -> Result<(), Error> {
    let text = render(index);
    if text.len() > MAX_FILE_BYTES {
        return Err(Error::TooLarge {
            path: INDEX_PATH.to_owned(),
            bytes: text.len() as u128,
        });
    }
    let target = root.join(INDEX_PATH);
    let staged = root.join(format!("{INDEX_PATH}.partial"));
    let result = std::fs::write(&staged, text).and_then(|()| {
        if let Ok(existing) = std::fs::metadata(&target) {
            std::fs::set_permissions(&staged, existing.permissions())?;
        }
        std::fs::rename(&staged, &target)
    });
    if result.is_err() {
        // The staged copy is incomplete or unplaced; the committed index is
        // untouched either way, and the first failure is the one reported.
        let _ = std::fs::remove_file(&staged);
    }
    result.map_err(|error| Error::Io {
        path: INDEX_PATH.to_owned(),
        error,
    })
}

/// The bytes of the regular file `path` names inside the canonical `root`,
/// at most [`MAX_FILE_BYTES`] of them.
fn read(root: &Path, path: &str) -> Result<Vec<u8>, Error> {
    Files::confined(root, path)
        .and_then(|full| Files::read(&full, MAX_FILE_BYTES, ()))
        .map_err(|error| error.at(path))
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

/// The file's includes, parsed and resolved lexically from its directory.
/// [`closure`] then reads each target through [`read`], which confines it.
fn includes(path: &str, bytes: &[u8]) -> Result<Vec<Include>, Error> {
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
        let includes = includes(&path, &bytes)?;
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

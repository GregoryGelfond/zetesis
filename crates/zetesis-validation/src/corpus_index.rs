//! The corpus index of ruling 0018: a stable id for every runnable program
//! of the `corpus/` tree.
//!
//! The committed [`INDEX_PATH`] is the registry. Only [`add`] and [`retire`]
//! change which ids exist; [`write()`] (`zetesis-corpus index`) refreshes the
//! fields derived from the files; [`check`] writes nothing. All of them read
//! the tree the same way, through [`build`]: every `.lp` file under
//! `corpus/instances/` and `corpus/standalone/` is a runnable program, read
//! inside the repository, at most [`MAX_FILE_BYTES`] of it, with its SHA-256
//! and the files it includes. A program whose bytes are unchanged keeps its
//! id, also when it moves; one whose bytes changed, or that is gone, is
//! refused until its id is retired, so a saved report always names exactly one
//! program. Nothing here runs a solver.

mod batch;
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

pub use batch::{BATCHES, Profile};
pub(crate) use batch::{Refusal, parse as parse_batch, path as batch_path, valid_name};
pub use model::{Entry, File, Include, Included, Index, Origin, Retired, SCHEMA_VERSION, Source};

/// The corpus tree, relative to the repository root.
pub const CORPUS: &str = "corpus";

/// The committed index, relative to the repository root.
pub const INDEX_PATH: &str = "corpus/index.json";

/// The licence and notice files of taken programs, relative to the
/// repository root.
pub const LICENSES: &str = "corpus/licenses";

/// The folders an include may name a file in (ruling 0018, rule 3): domain
/// models and shared data, never a runnable program or a file outside the
/// corpus.
const INCLUDABLE: [&str; 2] = ["corpus/domains/", "corpus/shared/"];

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
    /// A path names something other than a regular file or directory.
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
    /// The committed index is not the JSON expected.
    Json {
        /// Repository-relative path.
        path: String,
        /// The underlying failure.
        error: serde_json::Error,
    },
    /// The committed index has another schema.
    Schema {
        /// The schema it declares.
        found: u32,
    },
    /// A program file cannot be parsed for its includes.
    Syntax {
        /// Repository-relative path.
        path: String,
    },
    /// An include is absolute, or names no file under `corpus/domains/` or
    /// `corpus/shared/`.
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
    /// Bytes differ from the digest recorded for them.
    Digest {
        /// Repository-relative path.
        path: String,
        /// The recorded digest.
        recorded: String,
        /// The digest of the bytes on disk.
        actual: String,
    },
    /// The bytes of a registered id changed.
    Changed {
        /// The id.
        id: String,
    },
    /// A registered id names no program any more.
    Vanished {
        /// The id.
        id: String,
    },
    /// Runnable programs that no id names.
    Unregistered {
        /// Their repository-relative paths.
        paths: Vec<String>,
    },
    /// ASP files of the tree that no runnable program includes.
    Orphan {
        /// Their repository-relative paths.
        paths: Vec<String>,
    },
    /// [`add`] was asked for a program that already has an id, or that is no
    /// runnable program of the tree.
    Registered {
        /// The path.
        path: String,
    },
    /// A retirement's replacement link names no id, or its chain of links
    /// returns to an id it has passed.
    Replacement {
        /// The retired id whose link is broken.
        id: String,
    },
    /// [`retire`] or [`add`] was asked for an id that no entry has.
    UnknownId {
        /// The id.
        id: String,
    },
    /// A taken file's licence is not a regular file under [`LICENSES`].
    License {
        /// The id, or the path of a domain or shared file.
        id: String,
        /// The licence path recorded.
        path: String,
    },
    /// A taken file's recorded digest is not 64 lowercase hexadecimal
    /// digits.
    TakenDigest {
        /// The id, or the path of a domain or shared file.
        id: String,
    },
    /// Domain or shared files with no origin record.
    Unrecorded {
        /// Their repository-relative paths.
        paths: Vec<String>,
    },
    /// An origin record names no domain or shared file of the tree.
    Unknown {
        /// The path it names.
        path: String,
    },
    /// A batch file is refused, or lists an id that is no live entry.
    Batch {
        /// Repository-relative path of the batch file.
        path: String,
        /// What is wrong.
        detail: String,
    },
    /// The committed index differs from the one the tree gives.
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
            Self::Irregular { path } => {
                write!(formatter, "{path}: not a regular file or directory")
            }
            Self::TooLarge { path, bytes } => write!(
                formatter,
                "{path}: {bytes} bytes exceed the {MAX_FILE_BYTES}-byte limit"
            ),
            Self::Json { path, error } => write!(formatter, "{path}: {error}"),
            Self::Schema { found } => write!(
                formatter,
                "{INDEX_PATH} declares schema {found}; this zetesis reads schema {SCHEMA_VERSION}"
            ),
            Self::Include { path, detail } | Self::Batch { path, detail } => {
                write!(formatter, "{path}: {detail}")
            }
            Self::Syntax { path } => {
                write!(formatter, "{path}: the parser reports syntax errors")
            }
            Self::Digest {
                path,
                recorded,
                actual,
            } => write!(
                formatter,
                "{path}: SHA-256 is {actual}, but {recorded} is recorded"
            ),
            Self::Duplicate { value } => {
                write!(formatter, "`{value}` names more than one entry")
            }
            Self::Changed { id } => write!(
                formatter,
                "the bytes of `{id}` changed; register the new program with \
                 `zetesis-corpus add <path> --replaces {id} --reason <why> ...`"
            ),
            Self::Vanished { id } => write!(
                formatter,
                "`{id}` names no program any more; retire it with \
                 `zetesis-corpus retire {id} --reason <why>`"
            ),
            Self::Unregistered { paths } => write!(
                formatter,
                "no id names {}; register each with `zetesis-corpus add`",
                paths.join(", ")
            ),
            Self::Orphan { paths } => write!(
                formatter,
                "no runnable program includes {}",
                paths.join(", ")
            ),
            Self::Registered { path } => write!(
                formatter,
                "{path} already has an id, or is no runnable program of {CORPUS}/"
            ),
            Self::UnknownId { id } => write!(formatter, "`{id}` is no entry of {INDEX_PATH}"),
            Self::Replacement { id } => write!(
                formatter,
                "the replacement of retired `{id}` names no id, or its links form a cycle"
            ),
            Self::Unrecorded { paths } => write!(
                formatter,
                "no origin is recorded for {}; record each with `zetesis-corpus add`",
                paths.join(", ")
            ),
            Self::Unknown { path } => write!(
                formatter,
                "an origin is recorded for {path}, which is no domain or shared file"
            ),
            Self::TakenDigest { id } => write!(
                formatter,
                "`{id}` records a taken digest that is not a SHA-256 in lowercase hexadecimal"
            ),
            Self::License { id, path } => write!(
                formatter,
                "`{id}` records the licence {path}, which is no file under {LICENSES}/"
            ),
            Self::Stale { line } => write!(
                formatter,
                "{INDEX_PATH} differs from the tree at line {line}; refresh it with \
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
    /// Retired ids.
    pub retired: usize,
}

/// A program to register with [`add`].
#[derive(Clone, Debug)]
pub struct Registration {
    /// Repository-relative path of a runnable program of the tree.
    pub program: String,
    /// Where it came from.
    pub origin: Origin,
    /// Earlier paths or names of it.
    pub aliases: Vec<String>,
    /// The id it replaces, retired with a link to it, and why.
    pub replaces: Option<(String, String)>,
}

/// The registry brought up to date with the tree under the repository
/// `root`, without the entries whose ids are in `aside`; the runnable
/// programs it does not name; the orphan files; and the entries set aside,
/// unmatched against the tree, so that a changed or vanished program can be
/// retired or replaced. A missing committed index is an empty registry.
///
/// Cost: one bounded read, digest and parse of each file per program that
/// reaches it.
///
/// # Errors
/// Refuses unreadable, unconfined, irregular or oversized files; includes
/// that leave the repository; an index of another schema; [`Error::Changed`]
/// and [`Error::Vanished`] ids; and duplicate ids or aliases.
fn reconcile(root: &Path, aside: &BTreeSet<String>) -> Result<Reconciled, Error> {
    let prior = committed(root)?.unwrap_or(Index {
        schema_version: SCHEMA_VERSION,
        entries: Vec::new(),
        included: Vec::new(),
        retired: Vec::new(),
    });
    let collect::Tree {
        found,
        orphans,
        includable,
    } = collect::tree(root)?;
    let (index, unregistered, set_aside) = registry::reconcile(prior, found, aside)?;
    Ok(Reconciled {
        index,
        unregistered,
        orphans,
        includable,
        set_aside,
    })
}

/// What [`reconcile`] gives.
struct Reconciled {
    /// The registry, without the entries set aside.
    index: Index,
    /// Runnable programs no id names.
    unregistered: Vec<String>,
    /// ASP files no program includes.
    orphans: Vec<String>,
    /// Every domain or shared file of the tree.
    includable: Vec<String>,
    /// The entries set aside, unmatched.
    set_aside: Vec<Entry>,
}

/// The index the tree under the repository `root` gives: the committed
/// registry, with its derived fields recomputed.
///
/// # Errors
/// Any refusal of the registry's reconciliation, [`Error::Unregistered`]
/// programs, [`Error::Orphan`] files, [`Error::License`], and
/// [`Error::Digest`] for an unedited taken program whose bytes are not those
/// taken.
pub fn build(root: &Path) -> Result<Index, Error> {
    let root = Files::canonical(root)?;
    let reconciled = reconcile(&root, &BTreeSet::new())?;
    if !reconciled.unregistered.is_empty() {
        return Err(Error::Unregistered {
            paths: reconciled.unregistered,
        });
    }
    if !reconciled.orphans.is_empty() {
        return Err(Error::Orphan {
            paths: reconciled.orphans,
        });
    }
    let index = reconciled.index;
    recorded(&index, &reconciled.includable)?;
    registry::unique(&index)?;
    origins(&root, &index)?;
    Ok(index)
}

/// Refuse a domain or shared file with no origin record or more than one
/// ([`Error::Unrecorded`]), and a record that names no such file
/// ([`Error::Unknown`]).
fn recorded(index: &Index, includable: &[String]) -> Result<(), Error> {
    let mut records = BTreeSet::new();
    for record in &index.included {
        if !includable.contains(&record.path) {
            return Err(Error::Unknown {
                path: record.path.clone(),
            });
        }
        if !records.insert(record.path.as_str()) {
            return Err(Error::Duplicate {
                value: record.path.clone(),
            });
        }
    }
    let unrecorded: Vec<String> = includable
        .iter()
        .filter(|path| !records.contains(path.as_str()))
        .cloned()
        .collect();
    if unrecorded.is_empty() {
        Ok(())
    } else {
        Err(Error::Unrecorded { paths: unrecorded })
    }
}

/// Refuse a taken file, program or included file, whose licence is not a
/// regular file under [`LICENSES`] ([`Error::License`]), whose taken digest
/// is malformed ([`Error::TakenDigest`]), or whose bytes, recorded as taken
/// without edits, differ from those taken ([`Error::Digest`]).
fn origins(root: &Path, index: &Index) -> Result<(), Error> {
    let digests: std::collections::BTreeMap<&str, &str> = index
        .entries
        .iter()
        .flat_map(|entry| &entry.files)
        .map(|file| (file.path.as_str(), file.sha256.as_str()))
        .collect();
    let programs = index
        .entries
        .iter()
        .map(|entry| (entry.id.as_str(), entry.program.as_str(), &entry.origin));
    let included = index
        .included
        .iter()
        .map(|record| (record.path.as_str(), record.path.as_str(), &record.origin));
    for (name, path, origin) in programs.chain(included) {
        let Origin::Taken { source } = origin else {
            continue;
        };
        let entry = Named {
            id: name,
            program: path,
            actual: digests.get(path).copied(),
        };
        let licensed = source
            .license
            .strip_prefix(LICENSES)
            .is_some_and(|rest| rest.starts_with('/'))
            && Files::confined(root, &source.license).is_ok_and(|full| full.is_file());
        if !licensed {
            return Err(Error::License {
                id: entry.id.to_owned(),
                path: source.license.clone(),
            });
        }
        let digest = &source.taken_sha256;
        if digest.len() != 64
            || !digest
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        {
            return Err(Error::TakenDigest {
                id: entry.id.to_owned(),
            });
        }
        if source.edits.is_empty() && entry.actual != Some(source.taken_sha256.as_str()) {
            return Err(Error::Digest {
                path: entry.program.to_owned(),
                recorded: source.taken_sha256.clone(),
                actual: entry.actual.unwrap_or_default().to_owned(),
            });
        }
    }
    Ok(())
}

/// A taken file as [`origins`] checks it.
struct Named<'a> {
    /// The id, or the path of a domain or shared file.
    id: &'a str,
    /// Repository-relative path.
    program: &'a str,
    /// The digest of its bytes, as the closures record it.
    actual: Option<&'a str>,
}

/// Refuse a batch file of [`BATCHES`] that cannot be read, or that lists an
/// id no live entry of `index` has. A tree without the folder has no batch.
fn batches(root: &Path, index: &Index) -> Result<(), Error> {
    if !root.join(BATCHES).exists() {
        return Ok(());
    }
    let live: BTreeSet<&str> = index
        .entries
        .iter()
        .map(|entry| entry.id.as_str())
        .collect();
    let full = Files::confined(root, BATCHES).map_err(|error| error.at(BATCHES))?;
    let io = |error| Error::Io {
        path: BATCHES.to_owned(),
        error,
    };
    let mut paths = Vec::new();
    for item in std::fs::read_dir(&full).map_err(io)? {
        let name = item.map_err(io)?.file_name().to_string_lossy().into_owned();
        let path = format!("{BATCHES}/{name}");
        if !name.strip_suffix(".json").is_some_and(valid_name) {
            return Err(Error::Batch {
                path,
                detail: "not a batch file `<name>.json`".to_owned(),
            });
        }
        paths.push(path);
    }
    paths.sort();
    for path in paths {
        let refused = |detail: String| Error::Batch {
            path: path.clone(),
            detail,
        };
        let batch = parse_batch(&read(root, &path)?).map_err(|refusal| match refusal {
            Refusal::Json(error) => refused(error.to_string()),
            Refusal::Contract(detail) => refused(detail),
        })?;
        if let Some(id) = batch.ids.iter().find(|id| !live.contains(id.as_str())) {
            return Err(refused(format!("{id} is not a live corpus id")));
        }
    }
    Ok(())
}

/// Build the index and replace the committed [`INDEX_PATH`] with it
/// (`zetesis-corpus index`). It writes only derived fields and the moves of
/// unchanged programs. A failure leaves the committed file as it was.
///
/// # Errors
/// Any [`build`] refusal, a rendered index beyond [`MAX_FILE_BYTES`], or a
/// failed write.
pub fn write(root: &Path) -> Result<Index, Error> {
    let index = build(root)?;
    persist(&Files::canonical(root)?, &index)?;
    Ok(index)
}

/// Register each of `registrations` (`zetesis-corpus add`), and write the
/// index. Other programs may stay unregistered; [`check`] refuses them.
///
/// # Errors
/// Any refusal of the registry's reconciliation; [`Error::Registered`] for a
/// program that has an id or is no runnable program of the tree;
/// [`Error::UnknownId`] for a replaced id that no entry has;
/// [`Error::License`] or [`Error::Digest`] for a taken program's origin; or
/// a failed write.
pub fn add(root: &Path, registrations: Vec<Registration>) -> Result<Index, Error> {
    let root = Files::canonical(root)?;
    let retiring = registrations
        .iter()
        .filter_map(|registration| registration.replaces.as_ref())
        .map(|(id, _)| id.clone())
        .collect();
    let Reconciled {
        mut index,
        unregistered,
        includable,
        set_aside: mut aside,
        ..
    } = reconcile(&root, &retiring)?;
    for registration in registrations {
        if includable.contains(&registration.program)
            && registration.aliases.is_empty()
            && registration.replaces.is_none()
            && !index
                .included
                .iter()
                .any(|record| record.path == registration.program)
        {
            index.included.push(Included {
                path: registration.program,
                origin: registration.origin,
            });
            index
                .included
                .sort_by(|left, right| left.path.cmp(&right.path));
            continue;
        }
        if !unregistered.contains(&registration.program) {
            return Err(Error::Registered {
                path: registration.program,
            });
        }
        let files = closure(&root, &registration.program)?;
        let replaces = registration
            .replaces
            .as_ref()
            .map(|(id, reason)| (id.as_str(), reason.as_str()));
        registry::register(
            &mut index,
            &mut aside,
            &registration.program,
            files,
            registration.origin,
            registration.aliases,
            replaces,
        )?;
    }
    registry::unique(&index)?;
    origins(&root, &index)?;
    persist(&root, &index)?;
    Ok(index)
}

/// Retire the ids `ids` of the committed index for `reason`, together, and
/// write the index (`zetesis-corpus retire`). A retired program's files are
/// removed in the same change, or registered again with [`add`].
///
/// # Errors
/// [`Error::UnknownId`] for an id that no live entry has, any refusal of the
/// registry's reconciliation, or a failed write.
pub fn retire(root: &Path, ids: &[String], reason: &str) -> Result<Index, Error> {
    let root = Files::canonical(root)?;
    let Reconciled {
        mut index,
        set_aside: mut aside,
        ..
    } = reconcile(&root, &ids.iter().cloned().collect())?;
    for id in ids {
        let position = aside
            .iter()
            .position(|entry| entry.id == *id)
            .ok_or_else(|| Error::UnknownId { id: id.clone() })?;
        registry::retire(&mut index, aside.remove(position), None, reason);
    }
    registry::unique(&index)?;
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
/// byte for byte, and every batch of [`BATCHES`] to list live ids only
/// (`zetesis-corpus check`). Writes nothing.
///
/// # Errors
/// Any [`build`] refusal, an unreadable index file, [`Error::Stale`], or
/// [`Error::Batch`].
pub fn check(root: &Path) -> Result<Summary, Error> {
    let index = build(root)?;
    let expected = render(&index);
    let committed = read(&Files::canonical(root)?, INDEX_PATH)?;
    if committed != expected.as_bytes() {
        return Err(Error::Stale {
            line: first_difference(expected.as_bytes(), &committed),
        });
    }
    batches(&Files::canonical(root)?, &index)?;
    let files: BTreeSet<&str> = index
        .entries
        .iter()
        .flat_map(|entry| entry.files.iter().map(|file| file.path.as_str()))
        .collect();
    Ok(Summary {
        entries: index.entries.len(),
        files: files.len(),
        retired: index.retired.len(),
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
    parse(&read(root, INDEX_PATH)?).map(Some)
}

/// The index in `bytes`: of [`SCHEMA_VERSION`], every id, alias and retired
/// id naming one thing, and every replacement link ending at a live id or
/// none. Every reader of the committed index reads it through this.
///
/// # Errors
/// [`Error::Json`], [`Error::Schema`], [`Error::Duplicate`] or
/// [`Error::Replacement`].
pub fn parse(bytes: &[u8]) -> Result<Index, Error> {
    let json = |error| Error::Json {
        path: INDEX_PATH.to_owned(),
        error,
    };
    let version: serde_json::Value = serde_json::from_slice(bytes).map_err(json)?;
    let found = version
        .get("schema_version")
        .and_then(serde_json::Value::as_u64)
        .unwrap_or(0);
    if found != u64::from(SCHEMA_VERSION) {
        return Err(Error::Schema {
            found: u32::try_from(found).unwrap_or(u32::MAX),
        });
    }
    let index: Index = serde_json::from_slice(bytes).map_err(json)?;
    registry::unique(&index)?;
    Ok(index)
}

/// Replace the committed index through a new, uniquely named file created
/// exclusively in its directory, with the existing file's permissions (or
/// read access for all, when there is none).
fn persist(root: &Path, index: &Index) -> Result<(), Error> {
    let text = render(index);
    if text.len() > MAX_FILE_BYTES {
        return Err(Error::TooLarge {
            path: INDEX_PATH.to_owned(),
            bytes: text.len() as u128,
        });
    }
    let io = |error: std::io::Error| Error::Io {
        path: INDEX_PATH.to_owned(),
        error,
    };
    let target = root.join(INDEX_PATH);
    let directory = Files::canonical(target.parent().unwrap_or(root))?;
    if !directory.starts_with(root) {
        return Err(Error::Unconfined {
            path: INDEX_PATH.to_owned(),
        });
    }
    let mut staged = tempfile::NamedTempFile::new_in(&directory).map_err(io)?;
    std::io::Write::write_all(&mut staged, text.as_bytes()).map_err(io)?;
    let permissions = match std::fs::metadata(&target) {
        Ok(existing) => existing.permissions(),
        Err(_) => readable(&staged.as_file().metadata().map_err(io)?.permissions()),
    };
    staged.as_file().set_permissions(permissions).map_err(io)?;
    // A failed persist drops the staged file, which removes it.
    staged
        .persist(&target)
        .map(drop)
        .map_err(|error| io(error.error))
}

/// `permissions` with read access for everyone, as an ordinary checked-in
/// file has.
#[cfg(unix)]
fn readable(permissions: &std::fs::Permissions) -> std::fs::Permissions {
    use std::os::unix::fs::PermissionsExt as _;
    std::fs::Permissions::from_mode(permissions.mode() | 0o444)
}

#[cfg(not(unix))]
fn readable(permissions: &std::fs::Permissions) -> std::fs::Permissions {
    permissions.clone()
}

/// The bytes of the regular file `path` names inside the canonical `root`,
/// at most [`MAX_FILE_BYTES`] of them.
fn read(root: &Path, path: &str) -> Result<Vec<u8>, Error> {
    Files::confined(root, path)
        .and_then(|full| Files::read(&full, MAX_FILE_BYTES, ()))
        .map_err(|error| error.at(path))
}

/// `relative` resolved lexically against the directory `base`, both with
/// `/`; `None` when it is absolute, leaves the repository root, or has a
/// `..` that cancels a folder it names itself (`missing/../x`), which
/// lexical resolution cannot tell exists and clingo refuses when it does not.
fn resolve(base: &str, relative: &str) -> Option<String> {
    if relative.starts_with('/') {
        return None;
    }
    let mut parts: Vec<&str> = base.split('/').filter(|part| !part.is_empty()).collect();
    let mut named = 0;
    for part in relative.split('/') {
        match part {
            "" | "." => {}
            ".." if named > 0 => return None,
            ".." => {
                parts.pop()?;
            }
            name => {
                parts.push(name);
                named += 1;
            }
        }
    }
    Some(parts.join("/"))
}

/// The directory of a repository-relative file path.
fn parent(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(directory, _)| directory)
}

/// The file's includes, parsed and resolved lexically from its directory,
/// each a domain or shared file ([`INCLUDABLE`]). [`closure`] then reads each
/// target through [`read`], which confines it.
///
/// # Errors
/// [`Error::Syntax`] for a file the parser refuses; [`Error::Include`] for
/// an include that is no path, or that names no includable file.
pub(crate) fn includes(path: &str, bytes: &[u8]) -> Result<Vec<Include>, Error> {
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
        let target = resolve(parent(path), &spelling)
            .filter(|target| INCLUDABLE.iter().any(|folder| target.starts_with(folder)))
            .ok_or_else(|| {
                include(&format!(
                    "`{spelling}` names no file under corpus/domains/ or corpus/shared/"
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

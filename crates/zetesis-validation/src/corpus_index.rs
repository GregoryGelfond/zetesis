//! The corpus index of ruling 0018: a stable id for every runnable program
//! of the `corpus/` tree.
//!
//! The committed [`INDEX_PATH`] is the registry: ids, program paths, origins,
//! aliases and retirements. Only [`add`] and [`retire`] write it. It records
//! nothing derived from the files: an edited program keeps its id, and a run
//! seals the bytes it reads. [`check`] writes nothing and runs no solver; it
//! requires the registry and the tree to agree and every program to be well
//! formed.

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
use crate::examples::annotations;

use batch::COMPREHENSIVE;
pub use batch::{BATCHES, Profile};
pub(crate) use batch::{Batch, Refusal, parse as parse_batch, path as batch_path, valid_name};
pub use model::{Entry, Include, Included, Index, Origin, Retired, SCHEMA_VERSION, Source};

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

/// Most ids a refusal names; it counts the rest.
const NAMED_IDS: usize = 10;

/// Largest file the index reads or writes, in bytes.
pub const MAX_FILE_BYTES: usize = 16 * 1024 * 1024;

/// The confined, bounded reads of the corpus index.
type Files = corpus_files::Files<Error>;

/// Why the index could not be written or verified.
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
    /// A program's header contract is refused, or an included file carries
    /// an annotation.
    Contract {
        /// Repository-relative path.
        path: String,
        /// What is wrong.
        detail: String,
    },
    /// Two entries share an id or an alias, a live id is also retired, or
    /// two live records claim one file.
    Duplicate {
        /// The shared value.
        value: String,
    },
    /// A registered id names no program of the tree.
    Vanished {
        /// The id.
        id: String,
    },
    /// Runnable programs that no id names.
    Unregistered {
        /// Their repository-relative paths.
        paths: Vec<String>,
    },
    /// Domain or shared files that no program includes.
    Orphan {
        /// Their repository-relative paths.
        paths: Vec<String>,
    },
    /// [`add`] was asked for a program that already has an id, or that is no
    /// runnable program, domain model or shared file of the tree.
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
    /// Live ids that the batch `comprehensive` does not list.
    Unbatched {
        /// The ids, sorted.
        ids: Vec<String>,
    },
    /// A batch file is refused, lists an id that is no live entry, or is the
    /// batch `comprehensive` and is absent.
    Batch {
        /// Repository-relative path of the batch file.
        path: String,
        /// What is wrong.
        detail: String,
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
            Self::Include { path, detail }
            | Self::Batch { path, detail }
            | Self::Contract { path, detail } => {
                write!(formatter, "{path}: {detail}")
            }
            Self::Syntax { path } => {
                write!(formatter, "{path}: the parser reports syntax errors")
            }
            Self::Duplicate { value } => {
                write!(formatter, "`{value}` names more than one entry")
            }
            Self::Vanished { id } => write!(
                formatter,
                "`{id}` names no program any more; retire it with \
                 `zetesis-corpus retire {id} --reason <why>`, or register its new \
                 place with `zetesis-corpus add <path> --replaces {id} --reason <why> ...`"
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
                "{path} already has an id, or is no program, domain model or shared file \
                 of {CORPUS}/"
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
            Self::Unbatched { ids } => write!(
                formatter,
                "{} does not list {}; it lists every live id",
                batch_path(COMPREHENSIVE),
                bounded(ids)
            ),
        }
    }
}

/// `ids` joined, the first [`NAMED_IDS`] named and the rest counted.
fn bounded(ids: &[String]) -> String {
    let named = ids[..ids.len().min(NAMED_IDS)].join(", ");
    match ids.len().saturating_sub(NAMED_IDS) {
        0 => named,
        rest => format!("{named} and {rest} more"),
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
    /// Distinct files the programs read: themselves and what they include.
    pub files: usize,
    /// Retired ids.
    pub retired: usize,
}

/// A program, domain model or shared file to register with [`add`].
#[derive(Clone, Debug)]
pub struct Registration {
    /// Repository-relative path of a file of the tree.
    pub program: String,
    /// Where it came from.
    pub origin: Origin,
    /// Earlier paths or names of it; a runnable program only.
    pub aliases: Vec<String>,
    /// The id it replaces, retired with a link to it, and why; a runnable
    /// program only.
    pub replaces: Option<(String, String)>,
}

/// One file a program reads: its bytes and its includes.
pub(crate) struct Read {
    /// Repository-relative path.
    pub path: String,
    /// Its bytes.
    pub bytes: Vec<u8>,
    /// Its `#include` directives, in source order.
    pub includes: Vec<Include>,
}

/// Require the registry and the tree under the repository `root` to agree,
/// and every program to be well formed (`zetesis-corpus check`). Writes
/// nothing and runs no solver.
///
/// It requires that every runnable program has exactly one id and every id
/// names a program of the tree; that every include names a domain or shared
/// file, and every such file is included by some program and has one origin
/// record; that every program's header contract parses and no included file
/// carries an annotation; that every taken item's licence is a file under
/// [`LICENSES`]; that every batch names live ids; and that the batch
/// `comprehensive` exists and lists every live id.
///
/// Headers are judged by this crate's older reader, which does not read every
/// claim a corpus program may state (`@brave` and `@query` among them). The
/// committed corpus is judged by [`check_with`] under the corpus reader, as
/// `zetesis-corpus check` does.
///
/// Cost: one bounded read and parse of each file per program that reaches it.
///
/// # Errors
/// The first refusal found, as an [`Error`] that names what to fix.
pub fn check(root: &Path) -> Result<Summary, Error> {
    check_with(root, &own_header)
}

/// How a program's header contract is judged: `Ok` when it reads, else why
/// not. A reader above this crate supplies its own.
pub type Header<'a> = &'a dyn Fn(&str) -> Result<(), String>;

/// This crate's reader of a header contract, [`crate::examples::Contract`].
fn own_header(text: &str) -> Result<(), String> {
    annotations::contract("", text)
        .map(drop)
        .map_err(|error| error.to_string())
}

/// Every entry's program is in the tree, and every program of the tree has
/// an entry.
fn registered_exactly(index: &Index, tree: &collect::Tree) -> Result<(), Error> {
    let runnable: BTreeSet<&str> = tree.runnable.iter().map(String::as_str).collect();
    if let Some(entry) = index
        .entries
        .iter()
        .find(|entry| !runnable.contains(entry.program.as_str()))
    {
        return Err(Error::Vanished {
            id: entry.id.clone(),
        });
    }
    let registered: BTreeSet<&str> = index
        .entries
        .iter()
        .map(|entry| entry.program.as_str())
        .collect();
    let unregistered: Vec<String> = tree
        .runnable
        .iter()
        .filter(|path| !registered.contains(path.as_str()))
        .cloned()
        .collect();
    if unregistered.is_empty() {
        Ok(())
    } else {
        Err(Error::Unregistered {
            paths: unregistered,
        })
    }
}

/// Every domain and shared file is reached by some entry's closure.
fn no_orphans(tree: &collect::Tree, reached: &BTreeSet<String>) -> Result<(), Error> {
    let orphans: Vec<String> = tree
        .includable
        .iter()
        .filter(|path| !reached.contains(*path))
        .cloned()
        .collect();
    if orphans.is_empty() {
        Ok(())
    } else {
        Err(Error::Orphan { paths: orphans })
    }
}

/// Every file the entries' closures reach, each closure checked: every file
/// it includes must be one of the tree's domain or shared files, so that it
/// has an origin record; an included program or a file of another kind has
/// none.
fn reached(
    root: &Path,
    index: &Index,
    tree: &collect::Tree,
    header: Header<'_>,
) -> Result<BTreeSet<String>, Error> {
    let includable: BTreeSet<&str> = tree.includable.iter().map(String::as_str).collect();
    let mut reached = BTreeSet::new();
    for entry in &index.entries {
        let paths = closure(&entry.program, |path| {
            checked(root, &entry.program, path, header)
        })?;
        let unrecorded: Vec<String> = paths[1..]
            .iter()
            .filter(|path| !includable.contains(path.as_str()))
            .cloned()
            .collect();
        if !unrecorded.is_empty() {
            return Err(Error::Unrecorded { paths: unrecorded });
        }
        reached.extend(paths);
    }
    Ok(reached)
}

/// [`check`], with each program's header contract judged by `header`.
///
/// # Errors
/// As [`check`].
pub fn check_with(root: &Path, header: Header<'_>) -> Result<Summary, Error> {
    let root = Files::canonical(root)?;
    // Unlike `add`, `check` does not start from an empty registry.
    let index = parse(&read(&root, INDEX_PATH)?)?;
    let tree = collect::tree(&root)?;
    registered_exactly(&index, &tree)?;
    let reached = reached(&root, &index, &tree, header)?;
    no_orphans(&tree, &reached)?;
    recorded(&index, &tree.includable)?;
    origins(&root, &index)?;
    batches(&root, &index)?;
    Ok(Summary {
        entries: index.entries.len(),
        files: reached.len(),
        retired: index.retired.len(),
    })
}

/// Refuse a program whose header contract is refused, or an included file
/// that carries an annotation.
fn well_formed(program: &str, file: &Read, header: Header<'_>) -> Result<(), Error> {
    let refused = |detail: String| Error::Contract {
        path: file.path.clone(),
        detail,
    };
    let text = std::str::from_utf8(&file.bytes).map_err(|_| Error::Syntax {
        path: file.path.clone(),
    })?;
    if file.path == program {
        header(text).map_err(refused)?;
    } else {
        annotations::none(&file.path, text).map_err(|error| refused(error.to_string()))?;
    }
    Ok(())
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

/// Refuse a taken program or included file whose licence is not a regular
/// file under [`LICENSES`] ([`Error::License`]), or whose taken digest is
/// malformed ([`Error::TakenDigest`]).
fn origins(root: &Path, index: &Index) -> Result<(), Error> {
    let programs = index
        .entries
        .iter()
        .map(|entry| (entry.id.as_str(), &entry.origin));
    let included = index
        .included
        .iter()
        .map(|record| (record.path.as_str(), &record.origin));
    for (name, origin) in programs.chain(included) {
        let Origin::Taken { source } = origin else {
            continue;
        };
        let licensed = source
            .license
            .strip_prefix(LICENSES)
            .is_some_and(|rest| rest.starts_with('/'))
            && Files::confined(root, &source.license).is_ok_and(|full| full.is_file());
        if !licensed {
            return Err(Error::License {
                id: name.to_owned(),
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
                id: name.to_owned(),
            });
        }
    }
    Ok(())
}

/// Refuse a batch file of [`BATCHES`] that cannot be read, or that lists an
/// id no live entry of `index` has; then refuse a batch `comprehensive` that
/// is absent or does not list every live id (ruling 0018, rule 10).
fn batches(root: &Path, index: &Index) -> Result<(), Error> {
    let live: BTreeSet<&str> = index
        .entries
        .iter()
        .map(|entry| entry.id.as_str())
        .collect();
    let mut comprehensive = None;
    for path in batch_files(root)? {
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
        if path == batch_path(COMPREHENSIVE) {
            comprehensive = Some(batch.ids);
        }
    }
    complete(&live, comprehensive.as_deref())
}

/// The batch files of [`BATCHES`], sorted; none when the folder is absent.
fn batch_files(root: &Path) -> Result<Vec<String>, Error> {
    if !root.join(BATCHES).exists() {
        return Ok(Vec::new());
    }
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
    Ok(paths)
}

/// Refuse an absent batch `comprehensive` ([`Error::Batch`]), and live ids
/// it does not list ([`Error::Unbatched`]). An id it lists that is not live
/// is refused with the other batches.
fn complete(live: &BTreeSet<&str>, comprehensive: Option<&[String]>) -> Result<(), Error> {
    let Some(listed) = comprehensive else {
        return Err(Error::Batch {
            path: batch_path(COMPREHENSIVE),
            detail: "absent; this batch lists every live id".to_owned(),
        });
    };
    let listed: BTreeSet<&str> = listed.iter().map(String::as_str).collect();
    let ids: Vec<String> = live
        .iter()
        .filter(|id| !listed.contains(*id))
        .map(|id| (*id).to_owned())
        .collect();
    if ids.is_empty() {
        Ok(())
    } else {
        Err(Error::Unbatched { ids })
    }
}

/// Register each of `registrations` (`zetesis-corpus add`), and write the
/// index. A runnable program gets a new id; a domain model or shared file
/// gets its origin record. Other files of the tree may stay unregistered;
/// [`check`] refuses them.
///
/// # Errors
/// [`Error::Registered`] for a file that is registered already or is not of
/// the tree; an include of the program that [`check`] would refuse;
/// [`Error::UnknownId`] for a replaced id that no entry has; a licence or
/// taken digest that [`check`] would refuse; or a failed write.
pub fn add(root: &Path, registrations: Vec<Registration>) -> Result<Index, Error> {
    add_with(root, registrations, &own_header)
}

/// Apply each registration in order: a domain or shared file is included,
/// a program of the tree registered; any other path is refused.
fn apply(
    root: &Path,
    index: &mut Index,
    tree: &collect::Tree,
    registrations: Vec<Registration>,
    header: Header<'_>,
) -> Result<(), Error> {
    for registration in registrations {
        if tree.includable.contains(&registration.program) {
            include(index, registration)?;
        } else if tree.runnable.contains(&registration.program) {
            register_program(root, index, registration, header)?;
        } else {
            return Err(Error::Registered {
                path: registration.program,
            });
        }
    }
    Ok(())
}

/// Record the origin of a domain or shared file: it has no aliases, replaces
/// nothing and is recorded once.
fn include(index: &mut Index, registration: Registration) -> Result<(), Error> {
    if !registration.aliases.is_empty()
        || registration.replaces.is_some()
        || index
            .included
            .iter()
            .any(|record| record.path == registration.program)
    {
        return Err(Error::Registered {
            path: registration.program,
        });
    }
    index.included.push(Included {
        path: registration.program,
        origin: registration.origin,
    });
    index
        .included
        .sort_by(|left, right| left.path.cmp(&right.path));
    Ok(())
}

/// Register a runnable program, its closure checked first.
fn register_program(
    root: &Path,
    index: &mut Index,
    registration: Registration,
    header: Header<'_>,
) -> Result<(), Error> {
    closure(&registration.program, |path| {
        checked(root, &registration.program, path, header)
    })?;
    let replaces = registration
        .replaces
        .as_ref()
        .map(|(id, reason)| (id.as_str(), reason.as_str()));
    registry::register(
        index,
        &registration.program,
        registration.origin,
        registration.aliases,
        replaces,
    )?;
    Ok(())
}

/// [`add`], with each program's header contract judged by `header`.
///
/// # Errors
/// As [`add`].
pub fn add_with(
    root: &Path,
    registrations: Vec<Registration>,
    header: Header<'_>,
) -> Result<Index, Error> {
    let root = Files::canonical(root)?;
    let mut index = committed(&root)?;
    let tree = collect::tree(&root)?;
    apply(&root, &mut index, &tree, registrations, header)?;
    origins(&root, &index)?;
    persist(&root, &index)?;
    Ok(index)
}

/// Retire the ids `ids` of the committed index for `reason`, together, and
/// write the index (`zetesis-corpus retire`). A retired program's files are
/// removed in the same change, or registered again with [`add`].
///
/// # Errors
/// [`Error::UnknownId`] for an id that no live entry has, a committed index
/// that does not parse, or a failed write.
pub fn retire(root: &Path, ids: &[String], reason: &str) -> Result<Index, Error> {
    let root = Files::canonical(root)?;
    let mut index = committed(&root)?;
    for id in ids {
        let position = index
            .entries
            .iter()
            .position(|entry| entry.id == *id)
            .ok_or_else(|| Error::UnknownId { id: id.clone() })?;
        let entry = index.entries.remove(position);
        registry::retire(&mut index, entry, None, reason);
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

/// The committed index; an empty registry when the file does not exist.
fn committed(root: &Path) -> Result<Index, Error> {
    if !root.join(INDEX_PATH).exists() {
        return Ok(Index {
            schema_version: SCHEMA_VERSION,
            entries: Vec::new(),
            included: Vec::new(),
            retired: Vec::new(),
        });
    }
    parse(&read(root, INDEX_PATH)?)
}

/// The index in `bytes`: of [`SCHEMA_VERSION`], every id, alias and retired
/// id naming one thing, every file claimed by one live record, and every replacement link ending at a live id or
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
/// each a domain or shared file ([`INCLUDABLE`]).
///
/// # Errors
/// [`Error::Syntax`] for a file the parser refuses; [`Error::Include`] for
/// an include that is no path, or that names no includable file.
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
/// breadth-first discovery order. `visit` reads one file and returns the
/// targets of its includes; what it keeps of the file is the caller's
/// choice, so no file's bytes need outlive its visit. The one definition of
/// a program's files, for [`check`], [`add`] and the batch loader.
///
/// # Errors
/// The first failure of `visit`.
pub(crate) fn closure<E>(
    program: &str,
    mut visit: impl FnMut(&str) -> Result<Vec<String>, E>,
) -> Result<Vec<String>, E> {
    let mut seen = BTreeSet::from([program.to_owned()]);
    let mut queue = VecDeque::from([program.to_owned()]);
    let mut paths = Vec::new();
    while let Some(path) = queue.pop_front() {
        for target in visit(&path)? {
            if seen.insert(target.clone()) {
                queue.push_back(target);
            }
        }
        paths.push(path);
    }
    Ok(paths)
}

/// `path`'s bytes, read within the per-file bound, and its includes.
pub(crate) fn file(path: String, bytes: Vec<u8>) -> Result<Read, Error> {
    let includes = includes(&path, &bytes)?;
    Ok(Read {
        path,
        bytes,
        includes,
    })
}

/// The targets of `file`'s includes, in source order.
pub(crate) fn targets(file: &Read) -> Vec<String> {
    file.includes
        .iter()
        .map(|include| include.target.clone())
        .collect()
}

/// Visit one file of `program`'s closure for [`check`] and [`add`]: read
/// it, check that it is well formed, and keep nothing but its targets.
fn checked(
    root: &Path,
    program: &str,
    path: &str,
    header: Header<'_>,
) -> Result<Vec<String>, Error> {
    let file = file(path.to_owned(), read(root, path)?)?;
    well_formed(program, &file, header)?;
    Ok(targets(&file))
}

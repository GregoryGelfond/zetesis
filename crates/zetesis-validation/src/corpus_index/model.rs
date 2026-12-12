//! The schema 4 index document (ruling 0018). Every path is relative to the
//! repository root and uses `/`. Field order is the serialization order, so a
//! rendered index is byte-stable.
//!
//! The index holds the registry (ids, aliases, origins, retirements), which
//! only `zetesis-corpus add` and `retire` write, and beside it fields derived
//! from the files (digests, includes), which any checkout recomputes. It holds
//! no batch, contract or panel: those live in `corpus/batches/` and in the
//! programs themselves.

use serde::{Deserialize, Serialize};

/// Schema of the index document this module reads and writes.
pub const SCHEMA_VERSION: u32 = 4;

/// The corpus index: every runnable program with a stable id.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Index {
    /// Always [`SCHEMA_VERSION`].
    pub schema_version: u32,
    /// The runnable programs (instances and standalone programs), each once.
    pub entries: Vec<Entry>,
    /// Every file of `corpus/domains/` and `corpus/shared/`, each once, with
    /// where it came from (ruling 0018, rule 6). Registry.
    pub included: Vec<Included>,
    /// Ids no longer in use, with what replaced them.
    pub retired: Vec<Retired>,
}

/// One runnable program.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    /// Stable identity, independent of where the files live. Registry.
    pub id: String,
    /// The file a solver is given. Registry; follows a move of unchanged
    /// bytes.
    pub program: String,
    /// Where the program came from. Registry.
    pub origin: Origin,
    /// Every earlier path or name of the program. Registry.
    pub aliases: Vec<String>,
    /// The program and every file it includes, transitively, in discovery
    /// order from the program. Derived.
    pub files: Vec<File>,
}

/// A domain model or shared file and where it came from. It has no id: it
/// runs only through the programs that include it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Included {
    /// Repository-relative path.
    pub path: String,
    /// Where the file came from.
    pub origin: Origin,
}

/// One file of a program. Derived.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct File {
    /// Repository-relative path.
    pub path: String,
    /// Lowercase hexadecimal SHA-256 of the file's bytes.
    pub sha256: String,
    /// Its `#include` directives, in source order.
    pub includes: Vec<Include>,
}

/// One `#include` directive and the file it names.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Include {
    /// The path as written.
    pub spelling: String,
    /// The repository-relative file it resolves to from the including file's
    /// directory.
    pub target: String,
}

/// Where a program came from (ruling 0018, rule 6). Each kind carries
/// exactly the record it needs, so a taken program without its source, or a
/// generated one without its generator, cannot be written.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Origin {
    /// Written for this corpus.
    Authored,
    /// Taken from another source, possibly edited.
    Taken {
        /// Where it was taken from.
        source: Source,
    },
    /// Produced once by a generator, then committed (rule 1).
    Generated {
        /// The generator, its parameters and the commit it ran at.
        generator: String,
    },
}

/// The source a taken program came from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    /// The source repository or publication.
    pub upstream: String,
    /// Its revision.
    pub revision: String,
    /// Where the program is in the source.
    pub path: String,
    /// The licence and notice file, a repository-relative path under
    /// `corpus/licenses/`.
    pub license: String,
    /// SHA-256 of the program's bytes as taken.
    pub taken_sha256: String,
    /// The edits made since, in plain words; empty when the bytes are as
    /// taken.
    pub edits: Vec<String>,
}

/// An id no longer in use. Registry.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Retired {
    /// The retired id.
    pub id: String,
    /// The program the id named when it was retired.
    pub program: String,
    /// Every earlier path or name of the program, kept so that a name a
    /// saved report used still resolves, and no later entry claims it.
    pub aliases: Vec<String>,
    /// The id that replaced it, if any.
    pub replaced_by: Option<String>,
    /// Why it was retired.
    pub reason: String,
}

//! The schema 3 index document. Every path is relative to the repository
//! root and uses `/`. Field order is the serialization order, so a rendered
//! index is byte-stable.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// The corpus index: every program with a stable id, and the panels that run
/// them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Index {
    /// Always 3.
    pub schema_version: u32,
    /// The corpus version; a change to an entry's bytes or contract retires
    /// its id.
    pub corpus_version: String,
    /// Every manifest the index was derived from, with its digest.
    pub sources: Vec<SourceManifest>,
    /// The programs, each once.
    pub entries: Vec<Entry>,
    /// Named lists of entries, as the campaigns run them.
    pub panels: Vec<Panel>,
    /// Ids no longer in use, with what replaced them.
    pub retired: Vec<Retired>,
}

/// A manifest the index reads, by path and SHA-256 of its bytes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceManifest {
    /// Repository-relative path.
    pub path: String,
    /// Lowercase hexadecimal SHA-256 of the file's bytes.
    pub sha256: String,
}

/// One program.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    /// Stable identity, independent of where the files live.
    pub id: String,
    /// The entry file a solver is given.
    pub program: String,
    /// The program and every file it includes, transitively, in discovery
    /// order from the program.
    pub files: Vec<File>,
    /// Where the expected result is recorded, if anywhere.
    pub contract: Option<ContractRef>,
    /// Where the program came from.
    pub origin: Origin,
    /// Closed descriptive flags.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub flags: Vec<Flag>,
    /// Every earlier path or name of the program.
    pub aliases: Vec<String>,
}

/// One file of a program.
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

/// Where an entry's expected result is recorded. Until Stage B of ruling
/// 0002 the contract stays in its manifest; the index points to it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged, deny_unknown_fields)]
pub enum ContractRef {
    /// A case of a manifest, by the key that manifest uses for it.
    Manifest {
        /// Repository-relative manifest path.
        manifest: String,
        /// The case's key: its path or id in that manifest.
        case: String,
        /// SHA-256 of the case's contract, as canonical JSON.
        sha256: String,
    },
    /// A contract written in code, by its item path.
    Code {
        /// The Rust item that states the contract.
        code: String,
        /// SHA-256 of the contract it builds, as canonical JSON.
        sha256: String,
    },
}

impl ContractRef {
    /// The digest of the contract's content, wherever it is stated.
    #[must_use]
    pub fn identity(&self) -> &str {
        match self {
            Self::Manifest { sha256, .. } | Self::Code { sha256, .. } => sha256,
        }
    }
}

/// Where a program came from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Origin {
    /// How the program came to be.
    pub kind: OriginKind,
    /// The upstream source, when vendored.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upstream: Option<String>,
    /// The upstream revision, when vendored.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision: Option<String>,
    /// The license, when recorded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub license: Option<String>,
    /// The original the program was adapted from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub derived_from: Option<DerivedFrom>,
    /// The repository file that states the provenance.
    pub record: String,
}

/// How a program came to be (ruling 0002).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OriginKind {
    /// Third-party bytes kept with their upstream identity.
    Vendored,
    /// Written for this repository.
    Authored,
    /// Produced by a generator in the repository.
    Generated,
    /// Generated to match the shape of a third-party workload, without being
    /// it.
    Reconstructed,
}

/// The original of an adapted program.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DerivedFrom {
    /// Repository-relative path of the original.
    pub path: String,
    /// Its SHA-256.
    pub sha256: String,
}

/// A closed descriptive flag (ruling 0002).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Flag {
    /// Beyond the ordinary campaign timeout; run separately.
    Slow,
    /// The contract is the family of optimal answer sets.
    Optimization,
}

/// A named list of entries.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Panel {
    /// Stable identity of the panel.
    pub id: String,
    /// What the panel is and which code runs it.
    pub description: String,
    /// The workloads, in run order.
    pub entries: Vec<PanelEntry>,
}

/// One workload of a panel: an entry, with constants given as `-c` would.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PanelEntry {
    /// The entry's id.
    pub id: String,
    /// Constant values, by name, as terms.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub constants: BTreeMap<String, String>,
    /// What qualifies this workload's answers.
    #[serde(default, skip_serializing_if = "is_default")]
    pub qualification: Qualification,
}

/// What qualifies a panel workload's answers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Qualification {
    /// The entry's contract.
    #[default]
    Contract,
    /// A fresh complete reference enumeration: the entry's contract holds
    /// for the program as written, not with these constants.
    Reference,
}

/// Whether `value` is its type's default, which the index omits.
fn is_default<T: Default + PartialEq>(value: &T) -> bool {
    *value == T::default()
}

/// An id no longer in use.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Retired {
    /// The retired id.
    pub id: String,
    /// The program the id named when it was retired.
    pub program: String,
    /// The id that replaced it, if any.
    pub replaced_by: Option<String>,
    /// Why it was retired.
    pub reason: String,
}

//! The batch files of `corpus/batches/` (ruling 0018, rule 8): a named list
//! of live ids and the profile its runs are judged under. This module is
//! their one reader; [`super::check`] verifies every batch against the
//! index, and the batch loader reads one through it.

use serde::Deserialize;

/// The folder of batch files, relative to the repository root.
pub const BATCHES: &str = "corpus/batches";

/// The batch that lists every live id (ruling 0018, rule 10).
pub(crate) const COMPREHENSIVE: &str = "comprehensive";

/// The batch file format this reader accepts. Version 1's profile bounded a
/// solver process; version 2's bounds a case of a library run.
const SCHEMA: u32 = 2;

/// The settings under which a batch's runs give one verdict (ruling 0018,
/// rule 8). A run that exceeds them is a failure to decide, never a verdict.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    /// Wall-clock limit of one case, in seconds: every search it runs, from
    /// admission to its last answer set.
    pub deadline_seconds: u64,
    /// Bytes of shown answers one case may collect across its searches,
    /// each answer set charged its display's text.
    pub answer_bytes: u64,
}

/// A batch file as read: its schema checked, each id listed once.
#[derive(Debug)]
pub(crate) struct Batch {
    /// What the batch is for.
    pub description: String,
    /// The settings its runs are judged under.
    pub profile: Profile,
    /// Corpus ids, in run order.
    pub ids: Vec<String>,
}

/// A batch file of this schema, read strictly: no unknown or repeated field.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
    schema_version: serde_json::Value,
    description: String,
    profile: Profile,
    ids: Vec<String>,
}

/// Only the `schema_version` of a batch file, read leniently, to name the
/// schema of a file the strict reading refuses.
#[derive(Deserialize)]
struct Version {
    schema_version: Option<serde_json::Value>,
}

/// Why a batch file is refused.
#[derive(Debug)]
pub(crate) enum Refusal {
    /// The bytes are not the JSON expected.
    Json(serde_json::Error),
    /// Another schema, or an id listed twice.
    Contract(String),
}

/// Whether `name` can name a batch: lowercase ASCII letters, digits and
/// `-`, not empty.
pub(crate) fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

/// The batch file of `name`, relative to the repository root.
pub(crate) fn path(name: &str) -> String {
    format!("{BATCHES}/{name}.json")
}

fn version_refusal(version: &serde_json::Value) -> Refusal {
    Refusal::Contract(format!("batch schema {version} is not {SCHEMA}"))
}

fn missing_version() -> Refusal {
    Refusal::Contract("a batch names its schema_version".to_owned())
}

/// Read a batch file's bytes.
///
/// # Errors
/// [`Refusal::Json`] for other JSON; [`Refusal::Contract`] for another
/// schema or an id listed twice.
pub(crate) fn parse(bytes: &[u8]) -> Result<Batch, Refusal> {
    // Read from the bytes, so that a repeated field is refused. When the
    // strict reading fails, another schema is named before its fields are.
    let document: Document = serde_json::from_slice(bytes).map_err(|strict| {
        match serde_json::from_slice::<Version>(bytes) {
            Ok(Version {
                schema_version: Some(version),
            }) if version != SCHEMA => version_refusal(&version),
            Ok(Version {
                schema_version: None,
            }) => missing_version(),
            _ => Refusal::Json(strict),
        }
    })?;
    if document.schema_version != SCHEMA {
        return Err(version_refusal(&document.schema_version));
    }
    let mut seen = std::collections::BTreeSet::new();
    if let Some(id) = document.ids.iter().find(|id| !seen.insert(id.as_str())) {
        return Err(Refusal::Contract(format!("{id} is listed twice")));
    }
    Ok(Batch {
        description: document.description,
        profile: document.profile,
        ids: document.ids,
    })
}

//! Exact byte replacements in a source, for workloads that derive one
//! program from another by recorded edits.

use serde::{Deserialize, Serialize};

use super::{Error, Resource};
use crate::corpus_files::Failure as _;

/// One exact replacement in an explicitly supplied source.
///
/// Coordinates refer to the source before any replacements. Exact derivation
/// does not prove that a replacement preserves answer sets.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Edit {
    start_byte: usize,
    end_byte: usize,
    before: String,
    after: String,
}
impl Edit {
    /// Retain caller-owned replacement metadata after checking its span length.
    ///
    /// The caller bounds input metadata before allocation. Applying a list
    /// through `derive_source` checks the actual source, order and output bound.
    ///
    /// # Errors
    /// Refuses an empty, reversed or mismatched byte span.
    pub fn replacement(
        start_byte: usize,
        end_byte: usize,
        before: String,
        after: String,
    ) -> Result<Self, Error> {
        if start_byte >= end_byte || end_byte - start_byte != before.len() {
            return Err(Error::Contract(
                "replacement span differs from its bytes".into(),
            ));
        }
        Ok(Self {
            start_byte,
            end_byte,
            before,
            after,
        })
    }

    /// Inclusive byte offset in the supplied source before any replacements.
    #[must_use]
    pub const fn start_byte(&self) -> usize {
        self.start_byte
    }
    /// Exclusive byte offset in the supplied source before any replacements.
    #[must_use]
    pub const fn end_byte(&self) -> usize {
        self.end_byte
    }
    /// Exact bytes replaced.
    #[must_use]
    pub fn before(&self) -> &str {
        &self.before
    }
    /// Exact replacement bytes.
    #[must_use]
    pub fn after(&self) -> &str {
        &self.after
    }
}

/// Apply exact ordered replacements without changing unselected source bytes.
///
/// Coordinates refer to the supplied UTF-8 source before any replacement.
/// The caller bounds the supplied source and metadata allocations. The output
/// content-byte ceiling is checked before reservation; it does not measure RSS.
/// This operation proves byte derivation only, not semantic equivalence.
///
/// # Errors
/// Refuses invalid, overlapping or mismatched spans, exceeded output bytes and
/// allocation failure without returning a partial source.
pub fn derive_source(source: &str, edits: &[Edit], limit: usize) -> Result<String, Error> {
    let mut previous_end = 0;
    let mut length = source.len() as u128;
    for edit in edits {
        if edit.start_byte < previous_end
            || edit.start_byte >= edit.end_byte
            || source.get(edit.start_byte..edit.end_byte) != Some(edit.before.as_str())
        {
            return Err(invalid(
                "source edits overlap or differ from the recorded bytes",
            ));
        }
        length = length - edit.before.len() as u128 + edit.after.len() as u128;
        previous_end = edit.end_byte;
    }
    Error::ceiling(Resource::SourceBytes, length, limit)?;
    let capacity = usize::try_from(length)
        .map_err(|_| invalid("source derivation exceeds addressable storage"))?;
    let mut result = String::new();
    result
        .try_reserve_exact(capacity)
        .map_err(Error::Allocation)?;
    previous_end = 0;
    for edit in edits {
        // The validation pass established ordered, disjoint UTF-8 boundaries.
        result.push_str(&source[previous_end..edit.start_byte]);
        result.push_str(&edit.after);
        previous_end = edit.end_byte;
    }
    result.push_str(&source[previous_end..]);
    Ok(result)
}

fn invalid(detail: &str) -> Error {
    Error::Contract(detail.into())
}

#[cfg(test)]
mod tests;

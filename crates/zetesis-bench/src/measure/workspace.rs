//! The private directory one process runs in: the case's closure, written
//! with its relative paths kept, so that the child reads exactly the bytes
//! whose SHA-256 the report records.

use std::collections::BTreeMap;
use std::io;
use std::path::Path;

use tempfile::TempDir;
use zetesis_validation::examples::{Case, Source};

/// A fresh private directory holding the program of `case` and every file
/// it includes, each at its path relative to the repository root. The
/// directory and its files are removed when the returned value is dropped.
///
/// `sources` maps each path of the batch to its file, as loaded and sealed;
/// every file a case reads is among them, so a missing one is an error of
/// the caller.
pub(super) fn write(case: &Case<()>, sources: &BTreeMap<&str, &Source>) -> io::Result<TempDir> {
    let directory = tempfile::Builder::new()
        .prefix("zetesis-bench-")
        .tempdir()?;
    for path in case.transitive_source_paths() {
        let source = sources.get(path.as_str()).ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                format!("{path} is not a file of the batch"),
            )
        })?;
        write_file(directory.path(), path, source.source())?;
    }
    Ok(directory)
}

fn write_file(directory: &Path, path: &str, text: &str) -> io::Result<()> {
    let target = directory.join(path);
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(target, text)
}

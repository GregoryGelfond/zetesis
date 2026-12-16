//! The private directory one process runs in: the case's closure, written
//! with its relative paths kept, so that the child reads exactly the bytes
//! whose SHA-256 the report records. A version command runs in such a
//! directory too, empty.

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
    let directory = private()?;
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

/// A fresh, empty directory that only its user may enter: mode 0700 where
/// the platform has modes, narrowed further by the umask, never widened.
/// It is removed when the returned value is dropped.
pub(super) fn private() -> io::Result<TempDir> {
    let mut builder = tempfile::Builder::new();
    builder.prefix("zetesis-bench-");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        builder.permissions(std::fs::Permissions::from_mode(0o700));
    }
    builder.tempdir()
}

fn write_file(directory: &Path, path: &str, text: &str) -> io::Result<()> {
    let target = directory.join(path);
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(target, text)
}

//! Where a run's JSON report is written: checked before the run, so that a
//! refused path costs no run, and published after it, whole or not at all.

use std::io::{self, Write as _};
use std::path::{Path, PathBuf};

/// A report path that held no file when the run started.
#[derive(Debug)]
pub struct Destination {
    path: PathBuf,
    directory: PathBuf,
}

impl Destination {
    /// Check `path` before a run: its directory exists and it holds no file.
    /// Nothing is created, so a run that is refused later leaves nothing.
    ///
    /// # Errors
    /// `AlreadyExists` for an existing file, `NotFound` for a missing
    /// directory, or the error of reading either.
    pub fn check(path: &Path) -> io::Result<Self> {
        let directory = match path.parent() {
            Some(parent) if !parent.as_os_str().is_empty() => parent.to_owned(),
            _ => PathBuf::from("."),
        };
        if !std::fs::metadata(&directory)?.is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                "the report's directory is not a directory",
            ));
        }
        if path.try_exists()? {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "a report file is never replaced",
            ));
        }
        Ok(Self {
            path: path.to_owned(),
            directory,
        })
    }

    /// The path the report is published at.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Write `document` to a temporary file beside the destination, sync it,
    /// then publish it at the destination without replacing a file that
    /// appeared there meanwhile. On failure nothing is published and the
    /// temporary file is removed.
    ///
    /// # Errors
    /// The error of writing, syncing or publishing.
    pub fn publish(&self, document: &serde_json::Value) -> io::Result<()> {
        let mut temporary = tempfile::NamedTempFile::new_in(&self.directory)?;
        serde_json::to_writer_pretty(&mut temporary, document)?;
        temporary.write_all(b"\n")?;
        temporary.as_file().sync_all()?;
        temporary
            .persist_noclobber(&self.path)
            .map(drop)
            .map_err(|error| error.error)
    }
}

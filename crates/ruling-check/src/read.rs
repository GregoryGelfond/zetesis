//! Read the notes in one directory. A note that cannot be read is a [`Fault`].

use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

/// A note was not read. The check stops; it does not report the directory as clean.
#[derive(Debug)]
pub enum Fault {
    /// The operating system refused the path.
    Unreadable {
        /// The path that was refused.
        path: PathBuf,
        /// The operating system's error.
        source: io::Error,
    },
    /// The bytes are not UTF-8.
    NotUtf8 {
        /// The path whose bytes or name are not UTF-8.
        path: PathBuf,
    },
    /// The path is a symbolic link, and the check does not follow one.
    SymbolicLink {
        /// The link.
        path: PathBuf,
    },
    /// A bound on the walk was exceeded.
    Limit {
        /// The path at which the walk stopped.
        path: PathBuf,
        /// `file bytes`, `total bytes` or `directory entries`.
        resource: &'static str,
        /// The bound.
        limit: usize,
    },
}

/// Bounds on one [`crate::check_within`] call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// Bytes read from one note. The default is 1 MiB.
    pub file_bytes: usize,
    /// Bytes read from the directory. The default is 16 MiB.
    pub total_bytes: usize,
    /// Directory entries visited, including names that are not notes. The default is 4096.
    pub entries: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            file_bytes: 1_048_576,
            total_bytes: 16_777_216,
            entries: 4_096,
        }
    }
}

impl std::fmt::Display for Fault {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unreadable { path, source } => write!(formatter, "{}: {source}", path.display()),
            Self::NotUtf8 { path } => write!(formatter, "{}: not UTF-8", path.display()),
            Self::SymbolicLink { path } => write!(formatter, "{}: symbolic link", path.display()),
            Self::Limit {
                path,
                resource,
                limit,
            } => write!(formatter, "{}: {resource} exceeds {limit}", path.display()),
        }
    }
}

impl std::error::Error for Fault {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Unreadable { source, .. } => Some(source),
            Self::NotUtf8 { .. } | Self::SymbolicLink { .. } | Self::Limit { .. } => None,
        }
    }
}

pub(crate) fn read_markdown(dir: &Path, limits: Limits) -> Result<Vec<(PathBuf, String)>, Fault> {
    let metadata = fs::symlink_metadata(dir).map_err(|source| unreadable(dir, source))?;
    if metadata.file_type().is_symlink() {
        return Err(Fault::SymbolicLink {
            path: dir.to_path_buf(),
        });
    }
    if !metadata.is_dir() {
        return Err(unreadable(dir, io::Error::other("not a directory")));
    }
    let mut paths = Vec::new();
    let mut visited = 0_usize;
    let entries = fs::read_dir(dir).map_err(|source| unreadable(dir, source))?;
    for entry in entries {
        let entry = entry.map_err(|source| unreadable(dir, source))?;
        visited = visited
            .checked_add(1)
            .ok_or_else(|| limit(dir, "directory entries", limits.entries))?;
        if visited > limits.entries {
            return Err(limit(dir, "directory entries", limits.entries));
        }
        let path = entry.path();
        let file_name = entry.file_name();
        let Some(name) = file_name.to_str() else {
            return Err(Fault::NotUtf8 { path });
        };
        // `Note.MD` is not a ruling note. The comparison is case-sensitive.
        if Path::new(name).extension() != Some("md".as_ref()) {
            continue;
        }
        let file_type = entry
            .file_type()
            .map_err(|source| unreadable(&path, source))?;
        if file_type.is_symlink() {
            return Err(Fault::SymbolicLink { path });
        }
        if !file_type.is_file() {
            return Err(unreadable(&path, io::Error::other("not a file")));
        }
        paths.push(path);
    }
    paths.sort();
    let mut remaining = limits.total_bytes;
    let mut notes = Vec::with_capacity(paths.len());
    for path in paths {
        let text = read_text(&path, limits.file_bytes, limits.total_bytes, &mut remaining)?;
        notes.push((path, text));
    }
    Ok(notes)
}

fn read_text(
    path: &Path,
    file_bytes: usize,
    total_bytes: usize,
    remaining: &mut usize,
) -> Result<String, Fault> {
    let file = File::open(path).map_err(|source| unreadable(path, source))?;
    let cap = file_bytes.saturating_add(1);
    let mut bytes = Vec::new();
    file.take(u64::try_from(cap).unwrap_or(u64::MAX))
        .read_to_end(&mut bytes)
        .map_err(|source| unreadable(path, source))?;
    if bytes.len() > file_bytes {
        return Err(limit(path, "file bytes", file_bytes));
    }
    if bytes.len() > *remaining {
        return Err(limit(path, "total bytes", total_bytes));
    }
    *remaining -= bytes.len();
    String::from_utf8(bytes).map_err(|_| Fault::NotUtf8 {
        path: path.to_path_buf(),
    })
}

fn unreadable(path: &Path, source: io::Error) -> Fault {
    Fault::Unreadable {
        path: path.to_path_buf(),
        source,
    }
}

fn limit(path: &Path, resource: &'static str, bound: usize) -> Fault {
    Fault::Limit {
        path: path.to_path_buf(),
        resource,
        limit: bound,
    }
}

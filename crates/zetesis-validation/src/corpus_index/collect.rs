//! Reading the corpus tree (ruling 0018, rule 3).
//!
//! The runnable programs are the `.lp` files under `corpus/instances/` and
//! `corpus/standalone/`. Domain models and shared data under `corpus/domains/`
//! and `corpus/shared/` are reached only through includes. Every ASP file of
//! the tree belongs to some program's closure, or it is an orphan.

use std::collections::BTreeSet;
use std::path::Path;

use super::registry::Found;
use super::{CORPUS, Error, Files, closure};

/// Directories whose ASP files run.
const RUNNABLE: [&str; 2] = ["instances", "standalone"];

/// Every runnable program, in path order, with its derived files; every ASP
/// file of the tree that no program's closure reaches; and every domain or
/// shared file, in path order.
///
/// Cost: one bounded read, digest and parse of each file per program that
/// reaches it.
pub(super) fn tree(root: &Path) -> Result<Tree, Error> {
    let all = asp_files(root, CORPUS)?;
    let mut found = Vec::new();
    let mut reached = BTreeSet::new();
    for program in all.iter().filter(|path| runnable(path)) {
        let files = closure(root, program)?;
        reached.extend(files.iter().map(|file| file.path.clone()));
        found.push(Found {
            program: program.clone(),
            files,
        });
    }
    let orphans = all
        .iter()
        .filter(|path| !reached.contains(*path))
        .cloned()
        .collect();
    let includable = all.into_iter().filter(|path| !runnable(path)).collect();
    Ok(Tree {
        found,
        orphans,
        includable,
    })
}

/// The corpus tree as [`tree`] reads it.
pub(super) struct Tree {
    /// The runnable programs, in path order, with their derived files.
    pub found: Vec<Found>,
    /// ASP files no program's closure reaches.
    pub orphans: Vec<String>,
    /// Every domain or shared file, in path order.
    pub includable: Vec<String>,
}

/// Whether a corpus file is a runnable program.
fn runnable(path: &str) -> bool {
    path.strip_prefix(CORPUS)
        .and_then(|rest| rest.strip_prefix('/'))
        .and_then(|rest| rest.split_once('/'))
        .is_some_and(|(top, _)| RUNNABLE.contains(&top))
}

/// The repository-relative paths of the `.lp` files under `directory`, sorted.
/// A link or other irregular entry is refused, so every file is inside the
/// tree.
fn asp_files(root: &Path, directory: &str) -> Result<Vec<String>, Error> {
    let mut files = Vec::new();
    let mut pending = vec![directory.to_owned()];
    while let Some(directory) = pending.pop() {
        let full = Files::confined(root, &directory).map_err(|error| error.at(&directory))?;
        let io = |error| Error::Io {
            path: directory.clone(),
            error,
        };
        for item in std::fs::read_dir(&full).map_err(io)? {
            let item = item.map_err(io)?;
            let name = item.file_name().to_string_lossy().into_owned();
            let path = format!("{directory}/{name}");
            let kind = item.file_type().map_err(io)?;
            if kind.is_dir() {
                pending.push(path);
            } else if !kind.is_file() {
                return Err(Error::Irregular { path });
            } else if Path::new(&name)
                .extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("lp"))
            {
                // Any case, so a misspelled extension cannot hide a program.
                files.push(path);
            }
        }
    }
    files.sort();
    Ok(files)
}

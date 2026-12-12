//! Reading the corpus tree (ruling 0018, rule 3).
//!
//! The runnable programs are the `.lp` files under `corpus/instances/` and
//! `corpus/standalone/`. Domain models and shared data under `corpus/domains/`
//! and `corpus/shared/` are reached only through includes.

use std::path::Path;

use super::{CORPUS, Error, Files};

/// Directories whose ASP files run.
const RUNNABLE: [&str; 2] = ["instances", "standalone"];

/// The ASP files of the corpus tree, each list in path order.
pub(super) struct Tree {
    /// The runnable programs.
    pub runnable: Vec<String>,
    /// Every other ASP file: the domain models and shared files.
    pub includable: Vec<String>,
}

/// The ASP files of the corpus tree under the canonical `root`. A link or
/// other irregular entry is refused, so every file is inside the tree.
///
/// Cost: one directory listing per folder; no file is read.
pub(super) fn tree(root: &Path) -> Result<Tree, Error> {
    let (runnable, includable) = asp_files(root, CORPUS)?
        .into_iter()
        .partition(|path| is_runnable(path));
    Ok(Tree {
        runnable,
        includable,
    })
}

/// Whether a corpus file is a runnable program.
fn is_runnable(path: &str) -> bool {
    path.strip_prefix(CORPUS)
        .and_then(|rest| rest.strip_prefix('/'))
        .and_then(|rest| rest.split_once('/'))
        .is_some_and(|(top, _)| RUNNABLE.contains(&top))
}

/// The repository-relative paths of the `.lp` files under `directory`, sorted.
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

//! The repository's directories that tests read in place.

use std::path::{Path, PathBuf};

/// The repository's root directory.
#[must_use]
pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The repository's examples directory.
#[must_use]
pub fn examples() -> PathBuf {
    root().join("examples")
}

/// The repository's ASP corpus (ruling 0018).
#[must_use]
pub fn corpus() -> PathBuf {
    root().join("corpus")
}

/// Copy the repository's `corpus/` tree to `root/corpus`, so that `root` can
/// stand in for the repository root in a test that changes the corpus.
///
/// # Panics
/// Panics if a directory cannot be read or a file cannot be copied.
pub fn copy_corpus(root: &Path) {
    copy_tree(&corpus(), &root.join("corpus"));
}

fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for item in std::fs::read_dir(from).unwrap() {
        let item = item.unwrap();
        let target = to.join(item.file_name());
        if item.file_type().unwrap().is_dir() {
            copy_tree(&item.path(), &target);
        } else {
            std::fs::copy(item.path(), &target).unwrap();
        }
    }
}

/// The vendored clingo 5.8.2 upstream sources.
#[must_use]
pub fn upstream() -> PathBuf {
    root().join("validation/upstream/clingo-5.8.2")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_root_holds_the_workspace_manifest() {
        let manifest = std::fs::read_to_string(root().join("Cargo.toml")).unwrap();
        assert!(manifest.lines().any(|line| line == "[workspace]"));
    }

    #[test]
    fn the_corpus_holds_its_index() {
        assert!(corpus().join("index.json").is_file());
    }

    #[test]
    fn a_corpus_copy_holds_every_corpus_file() {
        let directory = std::env::temp_dir().join(format!("corpus-copy-{}", std::process::id()));
        copy_corpus(&directory);
        let count = |root: &Path| {
            let mut count = 0;
            let mut pending = vec![root.to_path_buf()];
            while let Some(path) = pending.pop() {
                for item in std::fs::read_dir(path).unwrap() {
                    let item = item.unwrap();
                    if item.file_type().unwrap().is_dir() {
                        pending.push(item.path());
                    } else {
                        count += 1;
                    }
                }
            }
            count
        };
        let copied = count(&directory.join("corpus"));
        std::fs::remove_dir_all(&directory).unwrap();
        assert_eq!(copied, count(&corpus()));
    }

    #[test]
    fn the_upstream_sources_hold_the_curated_corpus() {
        assert!(upstream().join("curated/manifest.json").is_file());
    }
}

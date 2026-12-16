//! The fixtures' git, out of reach of the git state of the process that runs
//! the tests.
use crate::support::{git::git, process::Command};
use std::{
    collections::BTreeMap,
    env, fs,
    path::{Path, PathBuf},
};

/// The test that the isolation test runs again in a child process.
const SCRATCH_COMMIT: &str = "fixture_git::a_fixture_commit_lands_in_the_scratch_repository";

/// A scratch repository with one commit, standing for the caller's.
fn callers_repository() -> tempfile::TempDir {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    git(root, &["init", "-q", "--template="]);
    fs::write(root.join("callers"), "the caller's file\n").unwrap();
    git(root, &["add", "callers"]);
    git(root, &["commit", "-qm", "the caller's commit"]);
    directory
}
/// Every file under `directory`, with its bytes, by its path.
fn files(directory: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    fs::read_dir(directory)
        .unwrap()
        .flat_map(|entry| {
            let path = entry.unwrap().path();
            if path.is_dir() {
                files(&path)
            } else {
                let bytes = fs::read(&path).unwrap();
                BTreeMap::from([(path, bytes)])
            }
        })
        .collect()
}

#[test]
fn a_fixture_commit_lands_in_the_scratch_repository() {
    let scratch = tempfile::tempdir().unwrap();
    let root = scratch.path();
    git(root, &["init", "-q", "--template="]);
    fs::write(root.join("fixture"), "the fixture's file\n").unwrap();
    git(root, &["add", "fixture"]);
    git(root, &["commit", "-qm", "the fixture's commit"]);
    // `--git-dir` names the scratch repository whatever the environment says.
    let committed = git(root, &["--git-dir=.git", "show", "HEAD:fixture"]);
    assert_eq!(committed.stdout, b"the fixture's file\n");
}
#[test]
fn the_callers_git_variables_do_not_reach_the_fixture() {
    // Each variable names a part of another repository, the caller's.
    for (variable, part) in [
        ("GIT_DIR", ".git"),
        ("GIT_WORK_TREE", ""),
        ("GIT_INDEX_FILE", ".git/index"),
    ] {
        let callers = callers_repository();
        let before = files(callers.path());
        let child = Command::new(env::current_exe().unwrap())
            .args(["--exact", SCRATCH_COMMIT])
            .env(variable, callers.path().join(part))
            .bounded_output();
        assert!(
            files(callers.path()) == before,
            "{variable} changed the caller's repository"
        );
        let report = String::from_utf8_lossy(&child.stdout);
        assert!(
            child.status.success() && report.contains(&format!("test {SCRATCH_COMMIT} ... ok")),
            "{variable}: {report}{}",
            String::from_utf8_lossy(&child.stderr)
        );
    }
}

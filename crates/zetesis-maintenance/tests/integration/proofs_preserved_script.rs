//! `scripts/proofs-preserved.sh` in a scratch repository, with the real git
//! and the built maintenance command.
use crate::support::{
    git::{git, isolated},
    process::{Command, Output},
};
use serde_json::json;
use std::{env, fs, os::unix::fs::PermissionsExt, path::Path};
use zetesis_maintenance::proofs::Limits;

/// What the command prints when it keeps the one theorem of a record.
const KEPT: &str = "Proof preservation: PASS: 1 theorems kept; 0 by rename; 0 by axiom exception\n";
/// What the command reports when the later record lacks `Zetesis.A.plain`.
const PLAIN_LOST: &str = "Maintenance: FAIL: proof record loses 1 theorem\n\
    Zetesis.A.plain: absent, with no rename\n";

/// A scratch repository that holds the script and the launcher it calls.
struct Repository(tempfile::TempDir);
impl Repository {
    /// A repository whose first commit holds the two scripts and no proof
    /// record.
    fn new() -> Self {
        let directory = tempfile::tempdir_in(env::temp_dir().canonicalize().unwrap()).unwrap();
        let repository = Self(directory);
        for (path, bytes) in [
            (
                "scripts/proofs-preserved.sh",
                include_bytes!("../../../../scripts/proofs-preserved.sh").as_slice(),
            ),
            (
                "scripts/maintenance.sh",
                include_bytes!("../../../../scripts/maintenance.sh").as_slice(),
            ),
        ] {
            repository.write(path, bytes);
            let script = repository.root().join(path);
            fs::set_permissions(script, fs::Permissions::from_mode(0o700)).unwrap();
        }
        git(repository.root(), &["init", "-q", "--template="]);
        repository.stage("scripts");
        repository.commit();
        repository
    }
    fn root(&self) -> &Path {
        self.0.path()
    }
    fn write(&self, path: &str, bytes: &[u8]) {
        let path = self.root().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }
    /// Put the proof records of the one theorem `theorem`, with no rename
    /// and no exception, into the working tree.
    fn record(&self, theorem: &str) {
        let index = json!([{"name": theorem, "file": "Zetesis/A.lean", "line": 1}]);
        let audit = format!("'{theorem}' does not depend on any axioms\n");
        self.write("proofs/theorems.json", index.to_string().as_bytes());
        self.write("proofs/axiom-audit.txt", audit.as_bytes());
        self.write("proofs/renames.json", b"{}");
        self.write("proofs/axiom-exceptions.json", b"[]");
    }
    /// Stage `directory` as the working tree holds it.
    fn stage(&self, directory: &str) {
        git(self.root(), &["add", directory]);
    }
    /// Commit what is staged; the id of the new commit.
    fn commit(&self) -> String {
        git(self.root(), &["commit", "-qm", "fixture"]);
        let head = git(self.root(), &["rev-parse", "HEAD"]);
        text(&head.stdout).trim().to_owned()
    }
    /// Commit the records of the one theorem `theorem`; the commit's id.
    fn commit_record(&self, theorem: &str) -> String {
        self.record(theorem);
        self.stage("proofs");
        self.commit()
    }
    /// Run the script with `arguments`, out of reach of the host's git
    /// configuration and of any git state of the calling process.
    fn preserved(&self, arguments: &[&str]) -> Outcome {
        self.shell(&["scripts/proofs-preserved.sh"], arguments)
    }
    /// Run the script with `arguments` where no file it writes may grow past
    /// `bytes`: a longer write ends the writer.
    fn preserved_writing_at_most(&self, bytes: usize, arguments: &[&str]) -> Outcome {
        // `ulimit -f` counts blocks of 512 bytes in a POSIX shell and of 1024
        // in bash; blocks of 1024 bytes keep the bound in both.
        let blocks = (bytes / 1024).to_string();
        let bounded = r#"ulimit -f "$1" && shift && exec /bin/sh scripts/proofs-preserved.sh "$@""#;
        self.shell(&["-c", bounded, "sh", &blocks], arguments)
    }
    /// `/bin/sh` with `leading` and then `arguments`, in the repository, with
    /// the built maintenance command.
    fn shell(&self, leading: &[&str], arguments: &[&str]) -> Outcome {
        let mut command = Command::new("/bin/sh");
        command
            .args(leading)
            .args(arguments)
            .current_dir(self.root());
        let result = isolated(&mut command)
            .env(
                "ZETESIS_MAINTENANCE",
                env!("CARGO_BIN_EXE_zetesis-maintenance"),
            )
            .bounded_output();
        Outcome::of(&result)
    }
}

/// One run of the script: its exit code and what it wrote.
#[derive(Debug, PartialEq, Eq)]
struct Outcome {
    code: Option<i32>,
    stdout: String,
    stderr: String,
}
impl Outcome {
    fn of(result: &Output) -> Self {
        Self {
            code: result.status.code(),
            stdout: text(&result.stdout),
            stderr: text(&result.stderr),
        }
    }
    /// The outcome of an argument that the script refuses with `message`.
    fn refused(message: &str) -> Self {
        Self {
            code: Some(2),
            stdout: String::new(),
            stderr: format!("{message}\n"),
        }
    }
    /// The outcome of a comparison that the command fails with `report`.
    fn failed(report: &str) -> Self {
        Self {
            code: Some(1),
            stdout: String::new(),
            stderr: report.into(),
        }
    }
}
fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[test]
fn a_commit_with_the_working_trees_records_passes() {
    let repository = Repository::new();
    let commit = repository.commit_record("Zetesis.A.plain");
    assert_eq!(
        repository.preserved(&[&commit]),
        Outcome {
            code: Some(0),
            stdout: KEPT.into(),
            stderr: String::new(),
        }
    );
}
#[test]
fn an_earlier_commit_gives_the_earlier_records() {
    // The later commit and the working tree hold another theorem, so only
    // the named commit's record can report the loss of `plain`.
    let repository = Repository::new();
    let earlier = repository.commit_record("Zetesis.A.plain");
    repository.commit_record("Zetesis.A.other");
    assert_eq!(
        repository.preserved(&[&earlier]),
        Outcome::failed(PLAIN_LOST)
    );
}
#[test]
fn a_tag_gives_the_records_of_its_commit() {
    let repository = Repository::new();
    repository.commit_record("Zetesis.A.plain");
    git(
        repository.root(),
        &["tag", "-a", "-m", "baseline", "baseline"],
    );
    repository.commit_record("Zetesis.A.other");
    assert_eq!(
        repository.preserved(&["baseline"]),
        Outcome::failed(PLAIN_LOST)
    );
}
#[test]
fn an_empty_argument_is_refused() {
    // No commit holds the records. The index does: an empty revision before
    // `:path` names the index, where the working tree's records would pass.
    let repository = Repository::new();
    repository.record("Zetesis.A.plain");
    repository.stage("proofs");
    assert_eq!(
        repository.preserved(&[""]),
        Outcome::refused("Not a commit: ''")
    );
}
#[test]
fn an_unknown_revision_is_refused() {
    let repository = Repository::new();
    repository.commit_record("Zetesis.A.plain");
    assert_eq!(
        repository.preserved(&["no-such-revision"]),
        Outcome::refused("Not a commit: 'no-such-revision'")
    );
}
#[test]
fn a_tree_is_refused() {
    // A tree holds the two files, but it is no commit.
    let repository = Repository::new();
    repository.commit_record("Zetesis.A.plain");
    let outcome = repository.preserved(&["HEAD^{tree}"]);
    assert_eq!(
        (outcome.code, outcome.stdout.as_str()),
        (Some(2), ""),
        "{}",
        outcome.stderr
    );
    assert!(
        outcome.stderr.ends_with("Not a commit: 'HEAD^{tree}'\n"),
        "{}",
        outcome.stderr
    );
}
#[test]
fn a_commit_without_the_records_is_refused() {
    let repository = Repository::new();
    let bare = text(&git(repository.root(), &["rev-parse", "HEAD"]).stdout);
    repository.record("Zetesis.A.plain");
    let outcome = repository.preserved(&[bare.trim()]);
    assert_eq!(
        (outcome.code == Some(0), outcome.stdout.as_str()),
        (false, ""),
        "{}",
        outcome.stderr
    );
}
#[test]
fn a_record_that_is_no_file_is_refused() {
    let repository = Repository::new();
    repository.write("proofs/theorems.json/part", b"[]");
    repository.write("proofs/axiom-audit.txt", b"");
    repository.stage("proofs");
    let earlier = repository.commit();
    fs::remove_dir_all(repository.root().join("proofs")).unwrap();
    repository.record("Zetesis.A.plain");
    assert_eq!(
        repository.preserved(&[&earlier]),
        Outcome::failed(&format!("Not a file: proofs/theorems.json in {earlier}\n"))
    );
}
#[test]
fn an_oversized_record_is_refused_before_it_is_written() {
    // No file the script writes may hold the record: extracting it would end
    // the extracting git.
    let limit = Limits::default().file_bytes;
    for name in ["theorems.json", "axiom-audit.txt"] {
        let repository = Repository::new();
        repository.record("Zetesis.A.plain");
        repository.write(&format!("proofs/{name}"), &vec![b' '; limit + 1]);
        repository.stage("proofs");
        let earlier = repository.commit();
        repository.record("Zetesis.A.plain");
        assert_eq!(
            repository.preserved_writing_at_most(limit, &[&earlier]),
            Outcome::failed(&format!(
                "Maintenance: FAIL: file bytes exceeds {limit}\n\
                 Not compared: proofs/{name} in {earlier}\n"
            )),
            "{name}"
        );
    }
}
#[test]
fn a_missing_argument_prints_the_usage() {
    let repository = Repository::new();
    assert_eq!(
        repository.preserved(&[]),
        Outcome::refused("Usage: scripts/proofs-preserved.sh <earlier-commit>")
    );
}

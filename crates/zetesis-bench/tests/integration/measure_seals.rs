//! Every executable a run measures is sealed before it runs, a bounded
//! regular file, and sealed again when the run ends; the executable that
//! solved is recorded apart from the one the command launched.

use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc;
use std::time::Duration;

use zetesis_bench::config::Configuration;
use zetesis_bench::measure::{self, Error};
use zetesis_bench::report::{Report, Solver};
use zetesis_validation::selected::{self, MAX_EXECUTABLE_BYTES};

use crate::support::measure::{Repository, run_file};

/// The two-answer zetesis fixture, whose statistics name `executable`.
fn naming(repository: &Repository, executable: &serde_json::Value) -> String {
    let fixture =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/bench/zetesis-two-answers.json");
    let mut document: serde_json::Value =
        serde_json::from_slice(&std::fs::read(fixture).unwrap()).unwrap();
    document["statistics"] = serde_json::json!({ "executable": executable });
    let path = repository.root().join("document.json");
    std::fs::write(&path, document.to_string()).unwrap();
    format!("cat {}", zetesis_test_support::scripts::quote(&path))
}

/// The solvers recorded for a run's processes, in the order run.
fn solvers(report: &Report) -> Vec<&Solver> {
    report
        .observations()
        .iter()
        .map(|observation| &observation.solver)
        .collect()
}

#[test]
fn an_executable_that_is_not_a_regular_file_is_refused_before_the_run() {
    let repository = Repository::standard();
    // /dev/zero reads without end, so a read of it that is not refused
    // never returns; the run has its own thread so that it fails by time.
    let file = "batch = \"b\"\nrounds = 1\n[[system]]\nname = \"z\"\n\
                command = [\"/dev/zero\", \"{program}\"]\nreads = \"none\"\n";
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = sender.send(repository.measure(file).map(|_| ()));
    });
    let refused = receiver
        .recv_timeout(Duration::from_secs(5))
        .expect("the run is refused at once");
    assert!(
        matches!(
            refused,
            Err(Error::Executable {
                error: selected::Error::Path { .. },
                ..
            })
        ),
        "{refused:?}"
    );
}

#[test]
fn an_executable_over_the_executable_bytes_is_refused_before_the_run() {
    let repository = Repository::standard();
    let path = repository.system("s", "exit 0");
    // A sparse file: over the ceiling in length, not in blocks written.
    let length = u64::try_from(MAX_EXECUTABLE_BYTES).unwrap() + 1;
    let file = std::fs::OpenOptions::new().write(true).open(path).unwrap();
    file.set_len(length).unwrap();
    let refused = repository.measure(&run_file("rounds = 1", &[("s", "none")]));
    assert!(
        matches!(
            refused,
            Err(Error::Executable {
                error: selected::Error::Bytes { .. },
                ..
            })
        ),
        "{refused:?}"
    );
}

// A report's paths are UTF-8, so a path that is not is refused before the
// run rather than lost when the report is written.
#[test]
#[cfg_attr(target_os = "macos", ignore = "APFS refuses a name that is not UTF-8")]
fn an_executable_whose_path_is_not_utf8_is_refused_before_the_run() {
    use std::os::unix::ffi::OsStrExt as _;
    let repository = Repository::standard();
    let name = std::ffi::OsStr::from_bytes(b"bin-\xff");
    let directory = repository.root().join(name);
    std::fs::create_dir(&directory).unwrap();
    zetesis_test_support::scripts::executable(&directory.join("s"), "exit 0");
    let mut environment = repository.environment();
    environment.search_path = Some(directory.into_os_string());
    let file = run_file("rounds = 1", &[("s", "none")]);
    let configuration = Configuration::parse(file.as_bytes()).unwrap();
    let refused = measure::measure(&configuration, environment, &AtomicBool::new(false));
    assert!(
        matches!(
            refused,
            Err(Error::Executable {
                error: selected::Error::Path { .. },
                ..
            })
        ),
        "{refused:?}"
    );
}

#[test]
fn an_executable_that_changes_during_the_run_is_not_held() {
    let repository = Repository::standard();
    repository.system("s", "echo '# ran' >> \"$0\"");
    let report = repository.run_once("s", "none");
    assert!(!report.systems()[0].held());
}

#[test]
fn a_run_whose_executable_changed_does_not_pass() {
    let repository = Repository::standard();
    repository.system("s", "echo '# ran' >> \"$0\"");
    assert!(!repository.run_once("s", "none").passes());
}

#[test]
fn a_complete_run_whose_executables_held_passes() {
    let repository = Repository::standard();
    repository.system("s", "exit 0");
    assert!(repository.run_once("s", "none").passes());
}

#[test]
fn an_executable_that_does_not_change_is_held() {
    let repository = Repository::standard();
    repository.system("s", "exit 0");
    let report = repository.run_once("s", "none");
    assert!(report.systems()[0].held());
}

#[test]
fn a_document_that_names_no_executable_leaves_the_solver_unknown() {
    let repository = Repository::standard();
    let body = format!("{}\nexit 0", naming(&repository, &serde_json::Value::Null));
    repository.system("zetesis", &body);
    let report = repository.run_once("zetesis", "zetesis-json");
    assert_eq!(solvers(&report), [&Solver::Unknown, &Solver::Unknown]);
}

#[test]
fn a_document_that_names_the_launched_executable_names_its_seal() {
    let repository = Repository::standard();
    let launched = repository.root().join("bin/zetesis");
    let named = serde_json::json!(launched.to_str().unwrap());
    let body = format!("{}\nexit 0", naming(&repository, &named));
    repository.system("zetesis", &body);
    let report = repository.run_once("zetesis", "zetesis-json");
    let system = &report.systems()[0];
    let canonical = system.executable.seal.canonical().to_str().unwrap();
    assert_eq!(
        solvers(&report)[0],
        &Solver::Named {
            path: canonical.to_owned()
        }
    );
    assert!(system.solvers.is_empty());
}

#[test]
fn another_executable_a_document_names_is_sealed_once_for_its_system() {
    let repository = Repository::standard();
    let sibling = repository.system("sibling", "exit 0");
    let named = serde_json::json!(sibling.to_str().unwrap());
    let body = format!("{}\nexit 0", naming(&repository, &named));
    repository.system("zetesis", &body);
    let report = repository.run_once("zetesis", "zetesis-json");
    let sealed = &report.systems()[0].solvers;
    assert_eq!(sealed.len(), 1);
    assert_eq!(
        sealed[0].seal.canonical(),
        std::fs::canonicalize(sibling).unwrap()
    );
}

#[test]
fn an_executable_a_document_names_that_cannot_be_sealed_is_recorded_so() {
    let repository = Repository::standard();
    let absent = repository.root().join("absent");
    let named = serde_json::json!(absent.to_str().unwrap());
    let body = format!("{}\nexit 0", naming(&repository, &named));
    repository.system("zetesis", &body);
    let report = repository.run_once("zetesis", "zetesis-json");
    assert!(matches!(solvers(&report)[0], Solver::Unsealed { .. }));
}

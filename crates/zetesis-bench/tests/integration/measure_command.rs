//! `zetesis-bench measure FILE` maps a run file to a run and its views.

use std::path::Path;
use std::process::{Command, Output, Stdio};
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use clap::Parser as _;
use zetesis_bench::config::RUN_FILE_BYTES;
use zetesis_bench::{Cli, Completion, Error, measure};
use zetesis_presentation::Layout;
use zetesis_validation::files::Refusal;

use crate::support::measure::{
    CHANGES_ITSELF, Repository, Stage, appears, run_file, signalling, unstartable, versioned,
};
use crate::support::table::assert_rows;

/// `zetesis-bench measure` with `arguments` at the repository's root, its
/// fake systems first on `PATH`, after writing `run` to `run.toml`.
fn command(repository: &Repository, run: &str, arguments: &[&str]) -> Command {
    std::fs::write(repository.root().join("run.toml"), run).unwrap();
    let path = format!("{}:/usr/bin:/bin", repository.root().join("bin").display());
    let mut command = Command::new(env!("CARGO_BIN_EXE_zetesis-bench"));
    command
        .args(["measure", "run.toml"])
        .args(arguments)
        .current_dir(repository.root())
        .env("PATH", path);
    command
}

/// Run `zetesis-bench measure` as [`command`] makes it.
fn measure(repository: &Repository, run: &str, arguments: &[&str]) -> Output {
    command(repository, run, arguments).output().unwrap()
}

/// The exit status of a run of one round of the system `s` of `body`.
fn exit_of(body: &str) -> Option<i32> {
    let repository = Repository::standard();
    repository.system("s", body);
    let run = run_file("rounds = 1", &[("s", "none")]);
    measure(&repository, &run, &[]).status.code()
}

/// The exit status of a run whose one process could not start.
fn unstartable_exit() -> Option<i32> {
    let repository = Repository::standard();
    let run = unstartable(&repository);
    measure(&repository, &run, &[]).status.code()
}

/// The exit status of a run interrupted by SIGINT once its version command
/// has signalled its start.
fn interrupted_exit() -> Option<i32> {
    let repository = Repository::standard();
    let started = signalling(&repository, Stage::Version);
    let mut child = command(&repository, &versioned("1.2.3"), &[])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    assert!(appears(&started, Duration::from_secs(10)));
    let interrupt = Command::new("kill")
        .args(["-INT", &child.id().to_string()])
        .status()
        .unwrap();
    assert!(interrupt.success());
    child.wait().unwrap().code()
}

/// The exit status of a run whose file does not exist.
fn missing_file_exit() -> Option<i32> {
    let repository = Repository::standard();
    Command::new(env!("CARGO_BIN_EXE_zetesis-bench"))
        .args(["measure", "absent.toml"])
        .current_dir(repository.root())
        .output()
        .unwrap()
        .status
        .code()
}

// 0: the run passes; 1: it ran and does not pass, or it was cancelled;
// 2: it could not be made.
#[test]
fn each_way_a_run_ends_has_its_exit_status_as_tabled() {
    assert_rows([
        ("a complete run", exit_of("exit 0"), Some(0)),
        (
            "an executable that changed",
            exit_of(CHANGES_ITSELF),
            Some(1),
        ),
        (
            "a process that could not start",
            unstartable_exit(),
            Some(1),
        ),
        (
            "a cancellation during a version command",
            interrupted_exit(),
            Some(1),
        ),
        ("a missing run file", missing_file_exit(), Some(2)),
    ]);
}

fn unchecked_run(repository: &Repository) -> String {
    let body = repository.logging("s", "exit 0");
    repository.system("s", &body);
    run_file("rounds = 1", &[("s", "none")])
}

/// The command on the run file at `path`, its run cancelled before it
/// starts.
fn cancelled_from_the_start(path: &Path) -> Result<Completion, Error> {
    let arguments = ["zetesis-bench", "measure", path.to_str().unwrap()];
    let command = Cli::try_parse_from(arguments).unwrap().command;
    zetesis_bench::execute_with_cancellation(
        &command,
        Layout::default(),
        &mut Vec::new(),
        &mut Vec::new(),
        &AtomicBool::new(true),
    )
}

// The host is read before any version command or process; a cancellation
// then ends the command as a run cancelled before its first process.
#[test]
fn a_run_cancelled_while_the_host_is_read_is_refused_as_cancelled() {
    let repository = Repository::standard();
    let path = repository.root().join("run.toml");
    std::fs::write(&path, unchecked_run(&repository)).unwrap();
    let result = cancelled_from_the_start(&path);
    assert!(
        matches!(result, Err(Error::Measure(measure::Error::Cancelled))),
        "{result:?}"
    );
}

/// What the command made of its run file: `read` when the run went on to
/// its cancellation, the refusal otherwise.
fn reading(result: &Result<Completion, Error>) -> String {
    match result {
        Err(Error::Measure(measure::Error::Cancelled)) => "read".to_owned(),
        Err(Error::RunFile(Refusal::Oversized { maximum, .. })) => format!("over {maximum}"),
        other => format!("{other:?}"),
    }
}

/// A run file of `run` and a comment, `bytes` bytes in all, at `path`.
fn padded(path: &Path, run: &str, bytes: usize) {
    let comment = "x".repeat(bytes - run.len() - "#\n".len());
    std::fs::write(path, format!("{run}#{comment}\n")).unwrap();
}

// A run file is read up to its ceiling, inclusive; one past it, or one
// that is not a regular file, is refused before it is parsed.
#[test]
fn each_run_file_is_read_or_refused_as_tabled() {
    let repository = Repository::standard();
    let run = unchecked_run(&repository);
    let (at, past) = (repository.root().join("at"), repository.root().join("past"));
    padded(&at, &run, RUN_FILE_BYTES);
    padded(&past, &run, RUN_FILE_BYTES + 1);
    let irregular = Err::<Completion, _>(Error::RunFile(Refusal::Irregular));
    assert_rows([
        (
            "at its ceiling",
            reading(&cancelled_from_the_start(&at)),
            "read".to_owned(),
        ),
        (
            "past its ceiling",
            reading(&cancelled_from_the_start(&past)),
            format!("over {RUN_FILE_BYTES}"),
        ),
        (
            "a directory",
            reading(&cancelled_from_the_start(repository.root())),
            format!("{irregular:?}"),
        ),
    ]);
}

#[test]
fn the_summary_labels_one_round_a_screen() {
    let repository = Repository::standard();
    let run = unchecked_run(&repository);
    let output = measure(&repository, &run, &[]);
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.starts_with("1 measured round: a screen"), "{text}");
}

#[test]
fn json_prints_the_report() {
    let repository = Repository::standard();
    let run = unchecked_run(&repository);
    let output = measure(&repository, &run, &["--json"]);
    let document: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(document["schema"], "zetesis-bench-report");
}

#[test]
fn a_report_is_written_to_its_new_file() {
    let repository = Repository::standard();
    let run = unchecked_run(&repository);
    measure(&repository, &run, &["--report", "report.json"]);
    let bytes = std::fs::read(repository.root().join("report.json")).unwrap();
    let document: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(document["observations"].as_array().unwrap().len(), 2);
}

#[test]
fn the_summary_names_the_written_report() {
    let repository = Repository::standard();
    let run = unchecked_run(&repository);
    let output = measure(&repository, &run, &["--report", "report.json"]);
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.ends_with("report: report.json\n"), "{text}");
}

#[test]
fn an_existing_report_is_refused_before_any_process_runs() {
    let repository = Repository::standard();
    let run = unchecked_run(&repository);
    std::fs::write(repository.root().join("report.json"), "kept").unwrap();
    let output = measure(&repository, &run, &["--report", "report.json"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(repository.log(), [] as [String; 0]);
}

#[test]
fn an_existing_report_is_kept() {
    let repository = Repository::standard();
    let run = unchecked_run(&repository);
    std::fs::write(repository.root().join("report.json"), "kept").unwrap();
    measure(&repository, &run, &["--report", "report.json"]);
    let kept = std::fs::read_to_string(repository.root().join("report.json")).unwrap();
    assert_eq!(kept, "kept");
}

#[test]
fn a_claim_run_is_refused_with_its_reason() {
    let repository = Repository::standard();
    let run = run_file("rounds = 3\nclaim = true", &[("s", "none")]);
    let output = measure(&repository, &run, &[]);
    let diagnostics = String::from_utf8(output.stderr).unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(diagnostics.contains("build record"), "{diagnostics}");
}

#[test]
fn a_refused_run_file_in_json_prints_a_failure_document() {
    let repository = Repository::standard();
    let output = measure(&repository, "rounds = 1", &["--json"]);
    let document: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(document["error"]["kind"], "configuration");
}

#[test]
fn the_help_says_measure_replaces_run() {
    let output = Command::new(env!("CARGO_BIN_EXE_zetesis-bench"))
        .args(["measure", "--help"])
        .output()
        .unwrap();
    let help = String::from_utf8(output.stdout).unwrap();
    assert!(help.contains("replaces `run`"), "{help}");
}

//! `zetesis-bench measure FILE` maps a run file to a run and its views.

use std::process::{Command, Output, Stdio};
use std::time::Duration;

use crate::support::measure::{Repository, appears, run_file, unstartable, versioned};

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

fn unchecked_run(repository: &Repository) -> String {
    let body = repository.logging("s", "exit 0");
    repository.system("s", &body);
    run_file("rounds = 1", &[("s", "none")])
}

#[test]
fn a_complete_run_exits_zero() {
    let repository = Repository::standard();
    let run = unchecked_run(&repository);
    assert_eq!(measure(&repository, &run, &[]).status.code(), Some(0));
}

#[test]
fn a_run_whose_executable_changed_exits_one() {
    let repository = Repository::standard();
    repository.system("s", "echo '# ran' >> \"$0\"");
    let run = run_file("rounds = 1", &[("s", "none")]);
    assert_eq!(measure(&repository, &run, &[]).status.code(), Some(1));
}

#[test]
fn a_run_cancelled_during_a_version_command_exits_one() {
    let repository = Repository::standard();
    let started = repository.root().join("started");
    let quoted = zetesis_test_support::scripts::quote(&started);
    let body = format!("if [ \"$1\" = --version ]; then touch {quoted}; exec sleep 30; fi");
    repository.system("s", &body);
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
    assert_eq!(child.wait().unwrap().code(), Some(1));
}

#[test]
fn a_run_with_a_process_that_could_not_start_exits_one() {
    let repository = Repository::standard();
    let run = unstartable(&repository);
    assert_eq!(measure(&repository, &run, &[]).status.code(), Some(1));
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
    assert!(repository.log().is_empty());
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
fn a_missing_run_file_exits_two() {
    let repository = Repository::standard();
    let output = Command::new(env!("CARGO_BIN_EXE_zetesis-bench"))
        .args(["measure", "absent.toml"])
        .current_dir(repository.root())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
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

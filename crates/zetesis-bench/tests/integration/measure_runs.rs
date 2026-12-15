//! `measure` runs the real loop over fake systems: each process is planned,
//! written, run, read and recorded.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use zetesis_bench::measure;
use zetesis_bench::report::{
    DocumentIssue, PeakMemory, Role, RunStatus, StopReason, Unread, Verdict,
};

use crate::measure_support::{Repository, SHARED, print_fixture, run_file, verdicts};

/// A fake clingo that prints a fixture of two answer sets and ends as
/// clingo ends a complete satisfiable search.
fn clingo_two(repository: &Repository) {
    let body = format!("{}\nexit 30", print_fixture("clingo-two-answers.json"));
    repository.system("clingo", &body);
}

#[test]
fn a_run_observes_every_planned_process() {
    let repository = Repository::new(60, 1 << 20);
    repository.system("s", "exit 0");
    let report = repository
        .measure(&run_file("rounds = 2\nwarmups = 1", &[("s", "none")]))
        .unwrap();
    assert_eq!(report.observations().len(), report.planned_processes());
}

#[test]
fn a_complete_run_says_so() {
    let repository = Repository::new(60, 1 << 20);
    repository.system("s", "exit 0");
    let report = repository
        .measure(&run_file("rounds = 1", &[("s", "none")]))
        .unwrap();
    assert_eq!(report.status(), RunStatus::Complete);
}

#[test]
fn warmups_are_observed_before_measured_rounds() {
    let repository = Repository::new(60, 1 << 20);
    repository.system("s", "exit 0");
    let report = repository
        .measure(&run_file("rounds = 1\nwarmups = 1", &[("s", "none")]))
        .unwrap();
    let roles: Vec<Role> = report.observations().iter().map(|o| o.role).collect();
    assert_eq!(
        roles,
        [Role::Warmup, Role::Warmup, Role::Measured, Role::Measured]
    );
}

#[test]
fn the_systems_alternate_from_round_to_round() {
    let repository = Repository::new(60, 1 << 20);
    let first = repository.logging("first", "exit 0");
    let second = repository.logging("second", "exit 0");
    repository.system("first", &first);
    repository.system("second", &second);
    let systems = [("first", "none"), ("second", "none")];
    repository
        .measure(&run_file("rounds = 2", &systems))
        .unwrap();
    let names: Vec<String> = repository
        .log()
        .iter()
        .map(|line| line.split(' ').next().unwrap().to_owned())
        .collect();
    assert_eq!(
        names,
        [
            "first", "second", "first", "second", "second", "first", "second", "first"
        ]
    );
}

#[test]
fn the_program_is_passed_by_its_relative_path() {
    let repository = Repository::new(60, 1 << 20);
    let body = repository.logging("s", "exit 0");
    repository.system("s", &body);
    repository
        .measure(&run_file("rounds = 1", &[("s", "none")]))
        .unwrap();
    assert_eq!(
        repository.log(),
        ["s corpus/standalone/t/a.lp", "s corpus/standalone/t/b.lp"]
    );
}

#[test]
fn a_process_reads_the_included_file_beside_its_program() {
    // The system exits 0 only when the program and its included file are
    // in its working directory at their relative paths.
    let repository = Repository::new(60, 1 << 20);
    repository.system(
        "s",
        &format!("test -f \"$1\" && test -f {SHARED} && exit 0\nexit 1"),
    );
    let report = repository
        .measure(&run_file("rounds = 1", &[("s", "none")]))
        .unwrap();
    let codes: Vec<_> = report
        .observations()
        .iter()
        .map(|o| o.exit.and_then(|exit| exit.code))
        .collect();
    assert_eq!(codes, [Some(1), Some(0)]);
}

#[test]
fn a_process_reads_the_sealed_bytes_of_its_program() {
    let repository = Repository::new(60, 1 << 20);
    repository.system("s", "cat \"$1\"");
    let report = repository
        .measure(&run_file("rounds = 1", &[("s", "none")]))
        .unwrap();
    let program = &report.cases()[0].files[0];
    assert_eq!(report.observations()[0].output.sha256, program.sha256);
}

#[test]
fn each_process_runs_in_its_own_directory() {
    let repository = Repository::new(60, 1 << 20);
    let log = zetesis_test_support::scripts::quote(&repository.root().join("log"));
    repository.system("s", &format!("pwd >> {log}"));
    repository
        .measure(&run_file("rounds = 1", &[("s", "none")]))
        .unwrap();
    let directories = repository.log();
    assert_ne!(directories[0], directories[1]);
}

#[test]
fn a_process_directory_is_removed_after_its_process() {
    let repository = Repository::new(60, 1 << 20);
    let log = zetesis_test_support::scripts::quote(&repository.root().join("log"));
    repository.system("s", &format!("pwd >> {log}"));
    repository
        .measure(&run_file("rounds = 1", &[("s", "none")]))
        .unwrap();
    assert!(
        repository
            .log()
            .iter()
            .all(|directory| !std::path::Path::new(directory).exists())
    );
}

#[test]
fn a_read_family_is_recorded() {
    let repository = Repository::new(60, 1 << 20);
    clingo_two(&repository);
    let report = repository
        .measure(&run_file("rounds = 1", &[("clingo", "clingo-json")]))
        .unwrap();
    assert!(
        verdicts(&report)
            .iter()
            .all(|verdict| matches!(verdict, Verdict::Read { family } if family.answer_sets == 2))
    );
}

#[test]
fn a_zetesis_family_is_read() {
    let repository = Repository::new(60, 1 << 20);
    repository.system("zetesis", &print_fixture("zetesis-two-answers.json"));
    let report = repository
        .measure(&run_file("rounds = 1", &[("zetesis", "zetesis-json")]))
        .unwrap();
    assert!(matches!(verdicts(&report)[0], Verdict::Read { .. }));
}

#[test]
fn an_unread_system_is_unchecked() {
    let repository = Repository::new(60, 1 << 20);
    repository.system("s", "exit 7");
    let report = repository
        .measure(&run_file("rounds = 1", &[("s", "none")]))
        .unwrap();
    assert_eq!(verdicts(&report)[0], &Verdict::Unchecked);
}

#[test]
fn a_contradicting_exit_status_is_unread() {
    let repository = Repository::new(60, 1 << 20);
    let body = format!("{}\nexit 20", print_fixture("clingo-two-answers.json"));
    repository.system("clingo", &body);
    let report = repository
        .measure(&run_file("rounds = 1", &[("clingo", "clingo-json")]))
        .unwrap();
    assert!(matches!(
        verdicts(&report)[0],
        Verdict::Unread {
            reason: Unread::ExitContradicts { code: 20, .. }
        }
    ));
}

#[test]
fn a_malformed_document_is_unread() {
    let repository = Repository::new(60, 1 << 20);
    repository.system("clingo", "echo SATISFIABLE\nexit 30");
    let report = repository
        .measure(&run_file("rounds = 1", &[("clingo", "clingo-json")]))
        .unwrap();
    assert!(matches!(
        verdicts(&report)[0],
        Verdict::Unread {
            reason: Unread::Document {
                issue: DocumentIssue::Json,
                ..
            }
        }
    ));
}

#[test]
fn displays_over_the_answer_bytes_are_unavailable() {
    let repository = Repository::new(60, 4);
    clingo_two(&repository);
    let report = repository
        .measure(&run_file("rounds = 1", &[("clingo", "clingo-json")]))
        .unwrap();
    assert_eq!(
        verdicts(&report)[0],
        &Verdict::OverAnswerBytes { answer_bytes: 4 }
    );
}

#[test]
fn the_solver_s_own_deadline_is_a_stop() {
    let repository = Repository::new(60, 1 << 20);
    let body = format!("{}\nexit 3", print_fixture("zetesis-deadline.json"));
    repository.system("zetesis", &body);
    let report = repository
        .measure(&run_file("rounds = 1", &[("zetesis", "zetesis-json")]))
        .unwrap();
    assert_eq!(
        verdicts(&report)[0],
        &Verdict::Stopped {
            reason: StopReason::SolverDeadline
        }
    );
}

#[test]
fn the_bench_deadline_stops_a_slow_process() {
    let repository = Repository::new(1, 1 << 20);
    repository.system("s", "exec sleep 30");
    let report = repository
        .measure(&run_file("rounds = 1", &[("s", "none")]))
        .unwrap();
    assert_eq!(
        verdicts(&report)[0],
        &Verdict::Stopped {
            reason: StopReason::BenchDeadline
        }
    );
}

#[test]
fn the_capture_allowance_stops_a_verbose_process() {
    let repository = Repository::new(60, 1 << 20);
    repository.system("s", "head -c 100000 /dev/zero");
    let report = repository
        .measure(&run_file(
            "rounds = 1\ncapture_bytes = 1000",
            &[("s", "none")],
        ))
        .unwrap();
    assert_eq!(
        verdicts(&report)[0],
        &Verdict::Stopped {
            reason: StopReason::CaptureAllowance
        }
    );
}

#[test]
fn a_signal_stops_a_process() {
    let repository = Repository::new(60, 1 << 20);
    repository.system("s", "kill -KILL $$");
    let report = repository
        .measure(&run_file("rounds = 1", &[("s", "none")]))
        .unwrap();
    assert_eq!(
        verdicts(&report)[0],
        &Verdict::Stopped {
            reason: StopReason::Signal { signal: 9 }
        }
    );
}

#[test]
fn a_process_that_cannot_start_is_a_failed_start() {
    let repository = Repository::new(60, 1 << 20);
    let path = repository.system("s", "exit 0");
    std::fs::set_permissions(&path, std::os::unix::fs::PermissionsExt::from_mode(0o600)).unwrap();
    let run = format!(
        "batch = \"b\"\nrounds = 1\n[[system]]\nname = \"s\"\n\
         command = ['{}', \"{{program}}\"]\nreads = \"none\"\n",
        path.display()
    );
    let report = repository.measure(&run).unwrap();
    assert!(matches!(
        verdicts(&report)[0],
        Verdict::Stopped {
            reason: StopReason::FailedStart { .. }
        }
    ));
}

#[test]
fn a_run_cancelled_before_it_starts_runs_nothing() {
    let repository = Repository::new(60, 1 << 20);
    repository.system("s", "exit 0");
    let report = repository
        .measure_with(
            &run_file("rounds = 1", &[("s", "none")]),
            &AtomicBool::new(true),
        )
        .unwrap();
    assert_eq!(
        (report.status(), report.observations().len()),
        (RunStatus::Cancelled, 0)
    );
}

#[test]
fn a_cancelled_run_records_the_process_it_stopped() {
    let repository = Repository::new(60, 1 << 20);
    repository.system("s", "exec sleep 30");
    let cancelled = AtomicBool::new(false);
    let report = std::thread::scope(|scope| {
        scope.spawn(|| {
            std::thread::sleep(Duration::from_millis(300));
            cancelled.store(true, Ordering::Relaxed);
        });
        repository
            .measure_with(&run_file("rounds = 1", &[("s", "none")]), &cancelled)
            .unwrap()
    });
    assert_eq!(report.status(), RunStatus::Cancelled);
    assert_eq!(
        verdicts(&report),
        [&Verdict::Stopped {
            reason: StopReason::Cancelled
        }]
    );
}

#[test]
fn peak_memory_is_recorded_as_not_measured() {
    let repository = Repository::new(60, 1 << 20);
    repository.system("s", "exit 0");
    let report = repository
        .measure(&run_file("rounds = 1", &[("s", "none")]))
        .unwrap();
    assert_eq!(
        report.observations()[0].peak_memory,
        PeakMemory::NotMeasured
    );
}

#[test]
fn a_system_s_executable_is_sealed() {
    let repository = Repository::new(60, 1 << 20);
    let path = repository.system("s", "exit 0");
    let report = repository
        .measure(&run_file("rounds = 1", &[("s", "none")]))
        .unwrap();
    let executable = &report.systems()[0].executable;
    let bytes = std::fs::read(&path).unwrap();
    let digest = format!("{:x}", <sha2::Sha256 as sha2::Digest>::digest(bytes));
    assert_eq!((&executable.path, &executable.sha256), (&path, &digest));
}

fn versioned(expected: &str) -> String {
    format!(
        "batch = \"b\"\nrounds = 1\n[[system]]\nname = \"s\"\n\
         command = [\"s\", \"{{program}}\"]\nreads = \"none\"\n\
         expect_version = \"{expected}\"\n"
    )
}

#[test]
fn the_reported_version_is_recorded() {
    let repository = Repository::new(60, 1 << 20);
    repository.system("s", "echo \"s 1.2.3\"");
    let report = repository.measure(&versioned("1.2.3")).unwrap();
    let version = report.systems()[0].version.as_ref().unwrap();
    assert_eq!(version.reported, "s 1.2.3");
}

#[test]
fn another_version_refuses_the_run_before_measuring() {
    let repository = Repository::new(60, 1 << 20);
    let body = repository.logging("s", "echo \"s 1.2.4\"");
    repository.system("s", &body);
    let refusal = repository.measure(&versioned("1.2.3"));
    assert!(matches!(
        refusal,
        Err(measure::Error::VersionMismatch { .. })
    ));
    // Only the version command ran.
    assert_eq!(repository.log(), ["s --version"]);
}

#[test]
fn a_failing_version_command_refuses_the_run() {
    let repository = Repository::new(60, 1 << 20);
    repository.system("s", "exit 1");
    assert!(matches!(
        repository.measure(&versioned("1.2.3")),
        Err(measure::Error::Version { .. })
    ));
}

#[test]
fn a_silent_version_command_refuses_the_run() {
    let repository = Repository::new(60, 1 << 20);
    repository.system("s", "exit 0");
    assert!(matches!(
        repository.measure(&versioned("1.2.3")),
        Err(measure::Error::Version { .. })
    ));
}

#[test]
fn a_missing_executable_refuses_the_run() {
    let repository = Repository::new(60, 1 << 20);
    assert!(matches!(
        repository.measure(&run_file("rounds = 1", &[("absent", "none")])),
        Err(measure::Error::Executable { .. })
    ));
}

#[test]
fn an_unknown_batch_refuses_the_run() {
    let repository = Repository::new(60, 1 << 20);
    repository.system("s", "exit 0");
    let run = run_file("rounds = 1", &[("s", "none")]).replace("\"b\"", "\"c\"");
    assert!(matches!(
        repository.measure(&run),
        Err(measure::Error::Corpus(_))
    ));
}

#[test]
fn the_report_records_the_limits_in_force() {
    let repository = Repository::new(7, 9);
    repository.system("s", "exit 0");
    let report = repository
        .measure(&run_file(
            "rounds = 1\ncapture_bytes = 11",
            &[("s", "none")],
        ))
        .unwrap();
    let limits = &report.to_json().unwrap()["limits"];
    assert_eq!(
        limits,
        &serde_json::json!({"deadline_seconds": 7, "answer_bytes": 9, "capture_bytes": 11})
    );
}

#[test]
fn the_report_seals_each_case_s_files() {
    let repository = Repository::new(60, 1 << 20);
    repository.system("s", "exit 0");
    let report = repository
        .measure(&run_file("rounds = 1", &[("s", "none")]))
        .unwrap();
    let paths: Vec<&str> = report.cases()[1]
        .files
        .iter()
        .map(|file| file.path.as_str())
        .collect();
    assert_eq!(paths, ["corpus/standalone/t/b.lp", SHARED]);
}

#[test]
fn the_report_names_its_reference() {
    let repository = Repository::new(60, 1 << 20);
    repository.system("s", "exit 0");
    let report = repository
        .measure(&run_file("rounds = 1\nreference = \"s\"", &[("s", "none")]))
        .unwrap();
    assert_eq!(report.to_json().unwrap()["reference"], "s");
}

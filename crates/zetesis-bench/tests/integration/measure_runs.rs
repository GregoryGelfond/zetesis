//! `measure` runs the real loop over fake systems: each process is planned,
//! written, run, read and recorded.

use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use zetesis_bench::measure;
use zetesis_bench::report::{
    DocumentIssue, PeakMemory, Report, Role, RunStatus, StopReason, Unread, Verdict,
};
use zetesis_test_support::scripts;
use zetesis_validation::process::Exit;

use crate::support::measure::{
    CHANGES_ITSELF, Repository, SHARED, Stage, appears, escaping, naming_an_absent_executable,
    one_round, print_fixture, run_file, signalling, unstartable, verdicts, versioned,
};
use crate::support::table::assert_rows;

/// A fake clingo that prints a fixture of two answer sets and ends as
/// clingo ends a complete satisfiable search.
fn clingo_two(repository: &Repository) {
    let body = format!("{}\nexit 30", print_fixture("clingo-two-answers.json"));
    repository.system("clingo", &body);
}

#[test]
fn a_run_observes_every_planned_process() {
    let repository = Repository::standard();
    repository.system("s", "exit 0");
    let report = repository
        .measure(&run_file("rounds = 2\nwarmups = 1", &[("s", "none")]))
        .unwrap();
    assert_eq!(report.observations().len(), report.planned_processes());
}

#[test]
fn a_complete_run_says_so() {
    let report = one_round("s", "exit 0", "none");
    assert_eq!(report.status(), RunStatus::Complete);
}

#[test]
fn warmups_are_observed_before_measured_rounds() {
    let repository = Repository::standard();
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
    let repository = Repository::standard();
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
    let repository = Repository::standard();
    let body = repository.logging("s", "exit 0");
    repository.system("s", &body);
    repository.run_once("s", "none");
    assert_eq!(
        repository.log(),
        ["s corpus/standalone/t/a.lp", "s corpus/standalone/t/b.lp"]
    );
}

#[test]
fn a_process_reads_the_included_file_beside_its_program() {
    // The system exits 0 only when the program and its included file are
    // in its working directory at their relative paths.
    let repository = Repository::standard();
    repository.system(
        "s",
        &format!("test -f \"$1\" && test -f {SHARED} && exit 0\nexit 1"),
    );
    let report = repository.run_once("s", "none");
    let codes: Vec<_> = report
        .observations()
        .iter()
        .map(|o| o.exit.and_then(|exit| exit.code))
        .collect();
    assert_eq!(codes, [Some(1), Some(0)]);
}

#[test]
fn a_process_reads_the_sealed_bytes_of_its_program() {
    let report = one_round("s", "cat \"$1\"", "none");
    let program = &report.cases()[0].files[0];
    assert_eq!(report.observations()[0].output.sha256, program.sha256);
}

#[test]
fn each_process_runs_in_its_own_directory() {
    let repository = Repository::standard();
    let log = zetesis_test_support::scripts::quote(&repository.root().join("log"));
    repository.system("s", &format!("pwd >> {log}"));
    repository.run_once("s", "none");
    let directories = repository.log();
    assert_ne!(directories[0], directories[1]);
}

#[test]
fn a_process_directory_is_removed_after_its_process() {
    let repository = Repository::standard();
    let log = zetesis_test_support::scripts::quote(&repository.root().join("log"));
    repository.system("s", &format!("pwd >> {log}"));
    repository.run_once("s", "none");
    assert!(
        repository
            .log()
            .iter()
            .all(|directory| !std::path::Path::new(directory).exists())
    );
}

#[test]
fn a_read_family_is_recorded() {
    let repository = Repository::standard();
    clingo_two(&repository);
    let report = repository.run_once("clingo", "clingo-json");
    assert!(
        verdicts(&report)
            .iter()
            .all(|verdict| matches!(verdict, Verdict::Read { family } if family.answer_sets == 2))
    );
}

#[test]
fn a_zetesis_family_is_read() {
    let report = one_round(
        "zetesis",
        &print_fixture("zetesis-two-answers.json"),
        "zetesis-json",
    );
    assert!(matches!(verdicts(&report)[0], Verdict::Read { .. }));
}

#[test]
fn an_unread_system_is_unchecked() {
    let report = one_round("s", "exit 7", "none");
    assert_eq!(verdicts(&report)[0], &Verdict::Unchecked);
}

#[test]
fn a_contradicting_exit_status_is_unread() {
    let repository = Repository::standard();
    let body = format!("{}\nexit 20", print_fixture("clingo-two-answers.json"));
    repository.system("clingo", &body);
    let report = repository.run_once("clingo", "clingo-json");
    assert!(matches!(
        verdicts(&report)[0],
        Verdict::Unread {
            reason: Unread::ExitContradicts { code: 20, .. }
        }
    ));
}

#[test]
fn a_malformed_document_is_unread() {
    let report = one_round("clingo", "echo SATISFIABLE\nexit 30", "clingo-json");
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
    let report = repository.run_once("clingo", "clingo-json");
    assert_eq!(
        verdicts(&report)[0],
        &Verdict::OverAnswerBytes { answer_bytes: 4 }
    );
}

#[test]
fn the_solver_s_own_deadline_is_a_stop() {
    let repository = Repository::standard();
    let body = format!("{}\nexit 3", print_fixture("zetesis-deadline.json"));
    repository.system("zetesis", &body);
    let report = repository.run_once("zetesis", "zetesis-json");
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
    let report = repository.run_once("s", "none");
    assert_eq!(
        verdicts(&report)[0],
        &Verdict::Stopped {
            reason: StopReason::BenchDeadline
        }
    );
}

/// Seconds a child that left its group lives: past the 1-second deadline
/// and the first 1-second cleanup interval, within the second.
const REAPED_IN_THE_SECOND_INTERVAL: &str = "2.5";

/// Seconds a child that left its group lives: longer than any test.
const OUTLIVES_THE_TEST: &str = "30";

/// The report of one round of a system that leaves its process group and
/// lives `seconds`, under a 1-second deadline; the deadline's group kill
/// misses it.
fn escaped(seconds: &str) -> Report {
    let repository = Repository::new(1, 1 << 20);
    repository.system("s", &escaping(seconds));
    repository.run_once("s", "none")
}

#[test]
fn a_child_reaped_in_a_second_cleanup_interval_keeps_its_exit() {
    let report = escaped(REAPED_IN_THE_SECOND_INTERVAL);
    let exit = Exit {
        code: Some(0),
        signal: None,
    };
    assert_eq!(report.observations()[0].exit, Some(exit));
}

#[test]
fn an_unreaped_child_keeps_the_failure_of_each_cleanup_interval() {
    let report = escaped(OUTLIVES_THE_TEST);
    if let RunStatus::ChildNotReaped { child } = report.status() {
        let killed = Command::new("kill")
            .args(["-KILL", &child.to_string()])
            .status()
            .unwrap();
        assert!(killed.success());
    }
    assert_eq!(report.observations()[0].cleanup_failures.len(), 2);
}

#[test]
fn the_capture_allowance_stops_a_verbose_process() {
    let repository = Repository::standard();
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
    let report = one_round("s", "kill -KILL $$", "none");
    assert_eq!(
        verdicts(&report)[0],
        &Verdict::Stopped {
            reason: StopReason::Signal { signal: 9 }
        }
    );
}

#[test]
fn a_process_that_cannot_start_is_a_failed_start() {
    let repository = Repository::standard();
    let report = repository.measure(&unstartable(&repository)).unwrap();
    assert!(matches!(
        verdicts(&report)[0],
        Verdict::Stopped {
            reason: StopReason::FailedStart { .. }
        }
    ));
}

#[test]
fn a_process_that_cannot_start_did_not_run() {
    let repository = Repository::standard();
    let report = repository.measure(&unstartable(&repository)).unwrap();
    assert_eq!(report.processes_run(), 0);
}

/// Whether a run passes whose run file `setup` writes, cancelled from the
/// start when `cancelled` holds.
fn passes(setup: fn(&Repository) -> String, cancelled: bool) -> bool {
    let repository = Repository::standard();
    let run = setup(&repository);
    repository
        .measure_with(&run, &AtomicBool::new(cancelled))
        .unwrap()
        .passes()
}

/// A run of one round of the system `s` that exits 0.
fn plain(repository: &Repository) -> String {
    repository.system("s", "exit 0");
    run_file("rounds = 1", &[("s", "none")])
}

/// A run of one round of the system `s` that changes its own executable.
fn self_changing(repository: &Repository) -> String {
    repository.system("s", CHANGES_ITSELF);
    run_file("rounds = 1", &[("s", "none")])
}

// A run passes when it ran every process it planned, each started, and
// every executable was sealed and as sealed when it ended.
#[test]
fn whether_a_run_passes_is_as_tabled() {
    assert_rows([
        (
            "complete, every executable held",
            passes(plain, false),
            true,
        ),
        ("an executable changed", passes(self_changing, false), false),
        (
            "an executable an output named could not be sealed",
            passes(naming_an_absent_executable, false),
            false,
        ),
        (
            "a process could not start",
            passes(unstartable, false),
            false,
        ),
        ("cancelled", passes(plain, true), false),
    ]);
}

#[test]
fn a_run_cancelled_before_it_starts_runs_nothing() {
    let repository = Repository::standard();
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

// A run follows its plan one process at a time and never holds it whole,
// so a run file of the most rounds it can state is cancelled before its
// first process at once. The run has its own thread: a plan held whole
// fails this test by the time it takes, not by the memory it would take
// if the test waited.
#[test]
fn a_run_of_the_most_rounds_is_cancelled_at_once() {
    let repository = Repository::standard();
    repository.system("s", "exit 0");
    let file = run_file(&format!("rounds = {}", u32::MAX), &[("s", "none")]);
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let report = repository.measure_with(&file, &AtomicBool::new(true));
        let _ = sender.send(report.map(|report| {
            let planned = report.planned_processes();
            (report.status(), report.observations().len(), planned)
        }));
    });
    let ran = receiver
        .recv_timeout(Duration::from_secs(2))
        .expect("the cancelled run returns at once");
    let planned = 2 * usize::try_from(u32::MAX).unwrap();
    assert_eq!(ran.unwrap(), (RunStatus::Cancelled, 0, planned));
}

#[test]
fn a_run_cancelled_during_a_version_command_is_refused_as_cancelled() {
    let repository = Repository::standard();
    let started = signalling(&repository, Stage::Version);
    let cancelled = AtomicBool::new(false);
    let refused = std::thread::scope(|scope| {
        scope.spawn(|| {
            assert!(appears(&started, Duration::from_secs(10)));
            cancelled.store(true, Ordering::Relaxed);
        });
        repository.measure_with(&versioned("1.2.3"), &cancelled)
    });
    assert!(
        matches!(refused, Err(measure::Error::Cancelled)),
        "{refused:?}"
    );
}

#[test]
fn a_cancelled_run_records_the_process_it_stopped() {
    let repository = Repository::standard();
    let started = signalling(&repository, Stage::Run);
    let cancelled = AtomicBool::new(false);
    let report = std::thread::scope(|scope| {
        scope.spawn(|| {
            assert!(appears(&started, Duration::from_secs(10)));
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
    let report = one_round("s", "exit 0", "none");
    assert_eq!(
        report.observations()[0].peak_memory,
        PeakMemory::NotMeasured
    );
}

#[test]
fn a_system_s_executable_is_sealed() {
    let repository = Repository::standard();
    let path = repository.system("s", "exit 0");
    let report = repository.run_once("s", "none");
    let executable = &report.systems()[0].executable.seal;
    let bytes = std::fs::read(&path).unwrap();
    let digest = format!("{:x}", <sha2::Sha256 as sha2::Digest>::digest(bytes));
    let sealed = (executable.requested(), executable.sha256());
    assert_eq!(sealed, (path.as_path(), digest.as_str()));
}

// A process's directory holds the case's sources, and a version command's
// directory is made the same way: only the user may enter either.
#[test]
fn every_directory_a_run_makes_is_private_to_its_user() {
    let repository = Repository::standard();
    let modes = repository.root().join("modes");
    let log = zetesis_test_support::scripts::quote(&modes);
    let body = format!("ls -ld . | cut -c1-10 >> {log}\necho \"s 1.2.3\"");
    repository.system("s", &body);
    repository.measure(&versioned("1.2.3")).unwrap();
    // The version command's directory, then each process's.
    let modes = std::fs::read_to_string(modes).unwrap();
    assert_eq!(modes.lines().collect::<Vec<_>>(), ["drwx------"; 3]);
}

#[test]
fn the_reported_version_is_recorded() {
    let repository = Repository::standard();
    repository.system("s", "echo \"s 1.2.3\"");
    let report = repository.measure(&versioned("1.2.3")).unwrap();
    let version = report.systems()[0].version.as_ref().unwrap();
    assert_eq!(version.reported, "s 1.2.3");
}

#[test]
fn another_version_refuses_the_run_before_measuring() {
    let repository = Repository::standard();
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

/// The system and detail of the refusal of a run whose system `s` is
/// `body`, asked its version by `s --version`; `None` for any other end.
fn version_refusal(body: &str) -> Option<(String, String)> {
    let repository = Repository::standard();
    repository.system("s", body);
    match repository.measure(&versioned("1.2.3")) {
        Err(measure::Error::Version { system, detail }) => Some((system, detail)),
        _ => None,
    }
}

// A version command that fails refuses the run whatever it prints, and so
// does one that prints nothing.
#[test]
fn each_faulty_version_command_refuses_the_run_as_tabled() {
    let refused = |detail: &str| Some(("s".to_owned(), detail.to_owned()));
    let failed = refused("the command did not end with exit status 0");
    assert_rows([
        (
            "a failing command",
            version_refusal("exit 1"),
            failed.clone(),
        ),
        (
            "a failing command that prints the version",
            version_refusal("echo \"s 1.2.3\"\nexit 1"),
            failed,
        ),
        (
            "a silent command",
            version_refusal("exit 0"),
            refused("the command printed no line"),
        ),
    ]);
}

/// Whether a run is refused because the version command of its system `s`,
/// `v --version`, runs another executable than the one `s` resolves to;
/// `make` makes `bin/v` from the path of `s`'s executable.
fn version_of_another_executable(make: impl FnOnce(&Path, &Path)) -> bool {
    let repository = Repository::standard();
    let sealed = repository.system("s", "echo \"s 1.2.3\"");
    make(&sealed, &repository.root().join("bin/v"));
    let run = versioned("1.2.3").replace(
        "expect_version",
        "version = [\"v\", \"--version\"]\nexpect_version",
    );
    matches!(
        repository.measure(&run),
        Err(measure::Error::VersionExecutable { .. })
    )
}

// What a version command prints is the version of the executable it runs,
// so it must run the one the system's command resolved to and sealed.
#[test]
fn whether_a_version_executable_is_refused_as_tabled() {
    assert_rows([
        (
            "a link to the sealed executable",
            version_of_another_executable(|s, v| std::os::unix::fs::symlink(s, v).unwrap()),
            false,
        ),
        (
            "a copy of the sealed executable",
            version_of_another_executable(|s, v| {
                std::fs::copy(s, v).unwrap();
            }),
            true,
        ),
        (
            "another executable",
            version_of_another_executable(|_, v| scripts::executable(v, "echo \"s 1.2.3\"\n# v")),
            true,
        ),
    ]);
}

#[test]
fn a_missing_executable_refuses_the_run() {
    let repository = Repository::standard();
    assert!(matches!(
        repository.measure(&run_file("rounds = 1", &[("absent", "none")])),
        Err(measure::Error::Executable { .. })
    ));
}

#[test]
fn an_unknown_batch_refuses_the_run() {
    let repository = Repository::standard();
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
    let report = one_round("s", "exit 0", "none");
    let paths: Vec<&str> = report.cases()[1]
        .files
        .iter()
        .map(|file| file.path.as_str())
        .collect();
    assert_eq!(paths, ["corpus/standalone/t/b.lp", SHARED]);
}

#[test]
fn the_report_names_its_reference() {
    let repository = Repository::standard();
    repository.system("s", "exit 0");
    let report = repository
        .measure(&run_file("rounds = 1\nreference = \"s\"", &[("s", "none")]))
        .unwrap();
    assert_eq!(report.to_json().unwrap()["reference"], "s");
}

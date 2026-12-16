//! The run's own pieces: version matching, the tool's seal and the
//! refusals of a run that cannot be made.

use std::collections::BTreeSet;
use std::io;

use sha2::Digest as _;
use zetesis_bench::measure::{Error, reports_version, tool};
use zetesis_bench::report::{Mismatch, RunStatus};
use zetesis_validation::selected;

use crate::support::table::assert_rows;

// A line reports the version 5.8.3 when the version is one of its words.
#[test]
fn whether_a_line_reports_a_version_is_as_tabled() {
    let rows = [
        ("a whole word", "clingo version 5.8.3", true),
        ("a prefix of a word", "clingo version 5.8.30", false),
        ("inside a word", "clingo-5.8.3", false),
    ];
    assert_rows(rows.map(|(row, line, expected)| (row, reports_version(line, "5.8.3"), expected)));
}

#[test]
fn the_tool_names_itself() {
    assert_eq!(tool().unwrap().name, "zetesis-bench");
}

#[test]
fn the_tool_seals_the_running_executable() {
    let tool = tool().unwrap();
    let bytes = std::fs::read(tool.executable.requested()).unwrap();
    let digest = format!("{:x}", sha2::Sha256::digest(bytes));
    assert_eq!(tool.executable.sha256(), digest);
}

/// Each refusal of a run, by name, with whether its message names the
/// system `s` and whether it keeps a cause.
fn refusals() -> Vec<(&'static str, Error, bool, bool)> {
    let io = || io::Error::other("e");
    let unsealed = || selected::Error::Io {
        path: "s".into(),
        source: io(),
    };
    let executable = Error::Executable {
        system: "s".into(),
        error: unsealed(),
    };
    let version = Error::Version {
        system: "s".into(),
        detail: "d".into(),
    };
    let mismatch = Error::VersionMismatch {
        system: "s".into(),
        expected: "1".into(),
        reported: "2".into(),
    };
    let mismatch_of_plan = Mismatch {
        status: RunStatus::Complete,
        planned: 1,
        observed: 0,
    };
    let version_executable = Error::VersionExecutable {
        system: "s".into(),
        version: "/v".into(),
        sealed: "/s".into(),
    };
    vec![
        ("an executable", executable, true, true),
        ("the tool", Error::Tool(unsealed()), false, true),
        ("a version", version, true, false),
        ("a version's executable", version_executable, true, false),
        ("a version mismatch", mismatch, true, false),
        ("too many processes", Error::TooManyProcesses, false, false),
        ("a cancellation", Error::Cancelled, false, false),
        ("a workspace", Error::Workspace(io()), false, true),
        ("a report", Error::Report(mismatch_of_plan), false, true),
    ]
}

#[test]
fn each_run_refusal_has_its_own_message() {
    let messages: BTreeSet<String> = refusals()
        .iter()
        .map(|(_, error, ..)| error.to_string())
        .collect();
    assert_eq!(messages.len(), refusals().len());
}

// Whether a refusal names its system and keeps its cause, by refusal.
#[test]
fn run_refusals_name_their_system_and_keep_their_cause_as_tabled() {
    use std::error::Error as _;
    assert_rows(refusals().into_iter().map(|(row, error, system, cause)| {
        let found = (
            error.to_string().starts_with("system s: "),
            error.source().is_some(),
        );
        (row, found, (system, cause))
    }));
}

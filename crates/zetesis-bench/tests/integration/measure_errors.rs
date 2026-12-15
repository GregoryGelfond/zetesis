//! The run's own pieces: version matching, the tool's seal and the
//! refusals of a run that cannot be made.

use std::io;

use sha2::Digest as _;
use zetesis_bench::measure::{Error, reports_version, tool};

#[test]
fn a_version_line_reports_a_whole_word() {
    assert!(reports_version("clingo version 5.8.3", "5.8.3"));
}

#[test]
fn a_version_prefix_is_not_the_version() {
    assert!(!reports_version("clingo version 5.8.30", "5.8.3"));
}

#[test]
fn a_version_inside_a_word_is_not_the_version() {
    assert!(!reports_version("clingo-5.8.3", "5.8.3"));
}

#[test]
fn the_tool_names_itself() {
    assert_eq!(tool().unwrap().name, "zetesis-bench");
}

#[test]
fn the_tool_seals_the_running_executable() {
    let tool = tool().unwrap();
    let bytes = std::fs::read(&tool.executable).unwrap();
    assert_eq!(tool.sha256, format!("{:x}", sha2::Sha256::digest(bytes)));
}

fn errors() -> Vec<Error> {
    let io = || io::Error::other("e");
    vec![
        Error::Executable {
            system: "s".into(),
            error: io(),
        },
        Error::Version {
            system: "s".into(),
            detail: "d".into(),
        },
        Error::VersionMismatch {
            system: "s".into(),
            expected: "1".into(),
            reported: "2".into(),
        },
        Error::Workspace(io()),
    ]
}

#[test]
fn each_run_refusal_has_its_own_message() {
    let messages: std::collections::BTreeSet<String> =
        errors().iter().map(ToString::to_string).collect();
    assert_eq!(messages.len(), errors().len());
}

#[test]
fn a_system_s_refusal_names_the_system() {
    for error in &errors()[..3] {
        assert!(error.to_string().starts_with("system s: "), "{error}");
    }
}

#[test]
fn an_input_output_refusal_keeps_its_cause() {
    use std::error::Error as _;
    let errors = errors();
    assert!(errors[0].source().is_some() && errors[3].source().is_some());
}

#[test]
fn a_version_refusal_has_no_cause() {
    use std::error::Error as _;
    let errors = errors();
    assert!(errors[1].source().is_none() && errors[2].source().is_none());
}

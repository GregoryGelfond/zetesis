//! A file's bytes are read up to a ceiling, or refused.

use std::io;
use std::path::Path;

use zetesis_validation::files::{self, Error, Refusal};

/// The ceiling of each read here, in bytes.
const CEILING: usize = 4;

/// What reading `path` within [`CEILING`] gives: the number of bytes read,
/// the refusal, or the kind of the failure.
fn reading(path: &Path) -> String {
    match files::read(path, CEILING) {
        Ok(bytes) => format!("read {}", bytes.len()),
        Err(Error::Refused(refusal)) => format!("{refusal:?}"),
        Err(Error::Io(error)) => format!("{:?}", error.kind()),
    }
}

// The ceiling is inclusive; a file past it is refused with its length.
#[test]
fn each_file_is_read_or_refused_as_tabled() {
    let directory = tempfile::tempdir().unwrap();
    let file = |name: &str, bytes: usize| {
        let path = directory.path().join(name);
        std::fs::write(&path, vec![b'x'; bytes]).unwrap();
        path
    };
    let past = Refusal::Oversized {
        observed: u128::try_from(CEILING + 1).unwrap(),
        maximum: CEILING,
    };
    let rows = [
        (
            "at its ceiling",
            reading(&file("at", CEILING)),
            format!("read {CEILING}"),
        ),
        (
            "past its ceiling",
            reading(&file("past", CEILING + 1)),
            format!("{past:?}"),
        ),
        (
            "a directory",
            reading(directory.path()),
            format!("{:?}", Refusal::Irregular),
        ),
        (
            "a missing file",
            reading(&directory.path().join("none")),
            "NotFound".to_owned(),
        ),
    ];
    let wrong: Vec<String> = rows
        .iter()
        .filter(|(_, found, expected)| found != expected)
        .map(|(row, found, expected)| format!("{row}: found {found}, expected {expected}"))
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

// A refusal says what was refused and has no cause; a failed read keeps
// the operating system's error as its cause.
#[test]
fn each_read_error_s_message_and_cause_are_as_tabled() {
    use std::error::Error as _;
    let oversized = Refusal::Oversized {
        observed: 9,
        maximum: CEILING,
    };
    let rows = [
        (
            "not regular",
            Error::Refused(Refusal::Irregular),
            ("not a regular file", false),
        ),
        (
            "oversized",
            Error::Refused(oversized),
            ("more than 4 bytes", false),
        ),
        ("io", Error::Io(io::Error::other("e")), ("e", true)),
    ];
    let wrong: Vec<String> = rows
        .iter()
        .filter_map(|(row, error, (message, cause))| {
            let found = (error.to_string(), error.source().is_some());
            let expected = ((*message).to_owned(), *cause);
            (found != expected).then(|| format!("{row}: found {found:?}, expected {expected:?}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

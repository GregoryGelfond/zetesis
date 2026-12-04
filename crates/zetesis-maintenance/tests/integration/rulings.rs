//! `check-rulings` maps `ruling_check` to an exit code and does not restate it.

use crate::support::process::Command;
use std::fs;

#[test]
fn check_rulings_prints_the_library_report() {
    let dir = tempfile::tempdir().unwrap();
    let note = include_str!("../../../ruling-check/tests/fixtures/card_one_option.md");
    fs::write(dir.path().join("note.md"), note).unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_zetesis-maintenance"))
        .arg("check-rulings")
        .arg(dir.path())
        .bounded_output();
    assert_eq!(result.status.code(), Some(1));
    assert!(result.stdout.is_empty());
    let found = ruling_check::check(dir.path()).unwrap();
    assert_eq!(result.stderr, ruling_check::report(&found).into_bytes());
}

#[test]
fn check_rulings_is_silent_for_a_clean_directory() {
    let dir = tempfile::tempdir().unwrap();
    let note = include_str!("../../../ruling-check/tests/fixtures/typed_passes.md");
    fs::write(dir.path().join("note.md"), note).unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_zetesis-maintenance"))
        .arg("check-rulings")
        .arg(dir.path())
        .bounded_output();
    assert!(result.status.success());
    assert!(result.stdout.is_empty());
    assert!(result.stderr.is_empty());
}

#[test]
fn check_rulings_prints_a_fault_without_a_maintenance_prefix() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("absent");
    let result = Command::new(env!("CARGO_BIN_EXE_zetesis-maintenance"))
        .arg("check-rulings")
        .arg(&missing)
        .bounded_output();
    assert_eq!(result.status.code(), Some(1));
    assert!(result.stdout.is_empty());
    let stderr = String::from_utf8(result.stderr).unwrap();
    assert!(!stderr.contains("Maintenance:"));
    assert_eq!(
        stderr,
        format!("{}\n", ruling_check::check(&missing).unwrap_err())
    );
}

//! The clingo release pin has one source, `validation/clingo-version`.
//!
//! Each test reads that file first. Until the file exists, the suite fails
//! because the pin is missing, not because a later site still has its own copy.

use std::path::PathBuf;

use zetesis_clingo_support::VERSION;

fn repo() -> PathBuf {
    zetesis_test_support::repository::root()
        .canonicalize()
        .unwrap_or_else(|error| panic!("repository root: {error}"))
}

fn read_bytes(relative: &str) -> Vec<u8> {
    let path = repo().join(relative);
    std::fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

fn read_text(relative: &str) -> String {
    let bytes = read_bytes(relative);
    String::from_utf8(bytes).unwrap_or_else(|error| panic!("{relative} is not UTF-8: {error}"))
}

fn pin() -> String {
    read_text("validation/clingo-version")
}

#[test]
fn the_pin_file_has_no_trailing_whitespace() {
    let bytes = read_bytes("validation/clingo-version");
    assert!(
        bytes.last().is_none_or(|byte| !byte.is_ascii_whitespace()),
        "validation/clingo-version has trailing whitespace"
    );
}

#[test]
fn the_pin_file_is_a_numeric_release() {
    let text = pin();
    let mut parts = text.split('.');
    let numeric = |part: Option<&str>| {
        part.is_some_and(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()))
    };
    assert!(
        numeric(parts.next())
            && numeric(parts.next())
            && numeric(parts.next())
            && parts.next().is_none(),
        "validation/clingo-version must be a numeric x.y.z release"
    );
}

#[test]
fn the_support_version_is_the_pin_file() {
    let pin = pin();
    assert_eq!(VERSION, format!("clingo version {pin}"));
}

#[test]
fn contributing_names_the_pinned_clingo_release() {
    let pin = pin();
    let text = read_text("CONTRIBUTING.md");
    let sentence = format!("clingo {pin} on `PATH`");
    assert!(
        text.contains(&sentence),
        "CONTRIBUTING.md does not name clingo {pin}"
    );
}

#[test]
fn the_validation_guide_names_the_pinned_clingo_release() {
    let pin = pin();
    let text = read_text("docs/book/reference/validation.md");
    let sentence = format!("Oracle checks require clingo {pin}.");
    assert!(
        text.contains(&sentence),
        "validation.md does not name clingo {pin}"
    );
}

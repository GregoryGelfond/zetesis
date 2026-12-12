//! The clingo release pin has one source, `validation/clingo-version`.
//!
//! Each test reads that file first. Until the file exists, the suite fails
//! because the pin is missing, not because a later site still has its own copy.

use std::path::PathBuf;
use std::process::Command;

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
    let source = read_text("crates/zetesis-clingo-support/src/lib.rs");
    assert!(
        source.contains("validation/clingo-version"),
        "VERSION does not read the pin file"
    );
    assert!(
        source.contains("include_str!"),
        "VERSION does not include the pin file"
    );
    assert!(
        !source.contains(&format!("\"clingo version {pin}\"")),
        "VERSION hardcodes the pinned release line"
    );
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

#[test]
fn the_oracle_gate_requires_the_pinned_release() {
    let pin = pin();
    let script = read_text("scripts/check.sh");
    assert!(
        script.contains("validation/clingo-version"),
        "the oracle gate does not read the pin file"
    );
    assert!(
        script.contains("clingo version $pinned_clingo"),
        "the oracle comparison does not use the pin file"
    );
    assert!(
        script.contains("require clingo %s"),
        "the oracle message does not use the pin file"
    );
    assert!(
        !script.contains(&format!("clingo version {pin}")),
        "the oracle gate hardcodes the pinned release line"
    );
    assert!(
        !script.contains(&format!("require clingo {pin}")),
        "the oracle message hardcodes the pinned release"
    );
    refuse_a_different_clingo(&pin);
}

#[test]
fn the_scalability_gate_reads_the_pinned_release() {
    let pin = pin();
    let source = read_text("crates/zetesis-validation/src/performance/scalability.rs");
    assert!(
        source.contains("validation/clingo-version"),
        "scalability.rs does not read the pin file"
    );
    assert!(
        source.contains("include_str!"),
        "scalability.rs does not include the pin file"
    );
    assert!(
        !source.contains(&format!("\"clingo version {pin}\"")),
        "scalability.rs hardcodes the pinned release line"
    );
}

/// A clingo that is not the pin is refused, and the refusal names the pin.
fn refuse_a_different_clingo(pin: &str) {
    let directory = tempfile::tempdir().expect("a temporary directory");
    let clingo = directory.path().join("clingo");
    zetesis_test_support::scripts::executable(&clingo, "printf '%s\\n' 'clingo version 0.0.0'");
    let mut paths = vec![directory.path().to_path_buf()];
    if let Some(path) = std::env::var_os("PATH") {
        paths.extend(std::env::split_paths(&path));
    }
    let output = Command::new("/bin/sh")
        .arg(repo().join("scripts/check.sh"))
        .arg("oracle")
        .current_dir(repo())
        .env("CLINGO", &clingo)
        .env(
            "PATH",
            std::env::join_paths(&paths).expect("a PATH for the oracle gate"),
        )
        .output()
        .expect("the oracle gate runs");
    let stderr = String::from_utf8(output.stderr).expect("oracle gate stderr is UTF-8");
    assert_eq!(
        output.status.code(),
        Some(2),
        "oracle gate stderr:\n{stderr}"
    );
    let expected = format!("Oracle checks require clingo {pin}; found clingo version 0.0.0\n");
    assert!(stderr.contains(&expected), "oracle gate stderr:\n{stderr}");
    // The version refusal stops before any campaign directory is created for
    // this run. A pre-existing directory from another command is not this run.
    assert!(
        !stderr.contains("Oracle campaign"),
        "a refused clingo started a campaign:\n{stderr}"
    );
}

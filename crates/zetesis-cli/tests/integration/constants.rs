//! `--const` gives program constants their values, as clingo's `-c` does.

use crate::support::bundles::process;
use zetesis_reference_support::BundleFixture;

fn answers(entry: &str, arguments: &[&str]) -> (bool, String, String) {
    let fixture = BundleFixture::new();
    fixture.write("entry.lp", entry);
    let output = process(&fixture, arguments);
    (
        output.status.success(),
        String::from_utf8(output.stdout).unwrap(),
        String::from_utf8(output.stderr).unwrap(),
    )
}

#[test]
fn the_long_flag_replaces_the_program_value() {
    let (success, stdout, _) = answers(
        "#const n = 2. p(1..n).",
        &["--const", "n=3", "--color", "never"],
    );
    assert!(success);
    assert!(stdout.contains("p(1) p(2) p(3)\n"), "{stdout}");
}

#[test]
fn the_short_flag_defines_a_missing_constant() {
    let (success, stdout, _) = answers("p(1..n).", &["-c", "n=2", "--color", "never"]);
    assert!(success);
    assert!(stdout.contains("p(1) p(2)\n"), "{stdout}");
}

#[test]
fn a_constant_in_an_included_file_is_replaced() {
    let fixture = BundleFixture::new();
    fixture.write("size.lp", "#const n = 1.");
    fixture.write("entry.lp", "#include \"size.lp\". p(1..n).");
    let output = process(&fixture, &["-c", "n=2", "--color", "never"]);
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(output.status.success());
    assert!(stdout.contains("p(1) p(2)\n"), "{stdout}");
}

#[test]
fn a_value_with_a_variable_is_refused_before_loading() {
    let (success, _, stderr) = answers("p.", &["--const", "n=X"]);
    assert!(!success);
    assert!(stderr.contains("one ground term"), "{stderr}");
}

#[test]
fn a_name_given_twice_is_refused() {
    let (success, _, stderr) = answers("p.", &["-c", "n=1", "-c", "n=2"]);
    assert!(!success);
    assert!(stderr.contains("`n` is defined more than once"), "{stderr}");
}

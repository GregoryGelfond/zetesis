//! `--const` gives program constants their values, as clingo's `-c` does.

use std::process::{Command, Stdio};

use crate::support::bundles::process;
use crate::support::options::enumerating as options;
use zetesis_algebra::Cancellation;
use zetesis_cli::{RunError, run_bundle_with_diagnostics};
use zetesis_reference_support::BundleFixture;
use zetesis_themelios::ConstantBindings;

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
fn the_identity_binding_leaves_a_plain_symbol() {
    // As clingo: `-c n=n` drops the program value and defines nothing.
    let (success, stdout, _) = answers("#const n = 5. p(n).", &["-c", "n=n", "--color", "never"]);
    assert!(success);
    assert!(stdout.contains("p(n)\n"), "{stdout}");
}

fn missing_input(arguments: &[&str]) -> (bool, String) {
    // The input does not exist, so a refusal that names the constant was
    // made before any input was read.
    let output = Command::new(env!("CARGO_BIN_EXE_zetesis"))
        .args(arguments)
        .arg("no-such-input.lp")
        .stdin(Stdio::null())
        .output()
        .unwrap();
    (
        output.status.success(),
        String::from_utf8(output.stderr).unwrap(),
    )
}

#[test]
fn a_value_with_a_variable_is_refused_before_loading() {
    let (success, stderr) = missing_input(&["--const", "n=X"]);
    assert!(!success);
    assert!(stderr.contains("exactly one term"), "{stderr}");
    assert!(!stderr.contains("no-such-input"), "{stderr}");
}

#[test]
fn a_name_given_twice_is_refused_before_loading() {
    let (success, stderr) = missing_input(&["-c", "n=1", "-c", "n=2"]);
    assert!(!success);
    assert!(stderr.contains("`n` is defined more than once"), "{stderr}");
    assert!(!stderr.contains("no-such-input"), "{stderr}");
}

fn bound_bundle(fixture: &BundleFixture) -> zetesis_themelios::SourceBundle {
    fixture.write("entry.lp", "p(1..n).");
    let bindings =
        ConstantBindings::parse(["n=3"], zetesis_themelios::AdmissionOptions::default()).unwrap();
    fixture.bundle().with_constants(bindings)
}

#[test]
fn the_runner_keeps_constants_bound_on_a_bundle() {
    let fixture = BundleFixture::new();
    let mut answers = Vec::new();
    run_bundle_with_diagnostics(
        bound_bundle(&fixture),
        &options(&["--backend", "cpu", "--color", "never"]),
        &mut answers,
        &mut Vec::new(),
        &Cancellation::default(),
    )
    .unwrap();
    let answers = String::from_utf8(answers).unwrap();
    assert!(answers.contains("p(1) p(2) p(3)\n"), "{answers}");
}

#[test]
fn a_name_bound_on_the_bundle_and_by_the_option_is_refused() {
    let fixture = BundleFixture::new();
    let error = run_bundle_with_diagnostics(
        bound_bundle(&fixture),
        &options(&["--backend", "cpu", "-c", "n=4"]),
        &mut Vec::new(),
        &mut Vec::new(),
        &Cancellation::default(),
    )
    .unwrap_err();
    assert!(matches!(error, RunError::Constants(_)), "{error}");
}

#[test]
fn an_error_in_a_bound_value_does_not_name_the_input() {
    // The value came from the command line; `entry.lp` does not hold it.
    let (success, _, stderr) = answers("p(n).", &["-c", "n=1/0"]);
    assert!(!success);
    assert!(stderr.contains("undefined operation"), "{stderr}");
    assert!(!stderr.contains("entry.lp"), "{stderr}");
}

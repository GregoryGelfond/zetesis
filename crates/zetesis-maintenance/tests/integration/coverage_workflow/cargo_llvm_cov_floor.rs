//! The coverage gate's floor for cargo-llvm-cov:
//! `validation/cargo-llvm-cov-version` names the earliest release the gate
//! admits, and it admits only releases of that floor's major version. The
//! rule's cases are the policy tests'; these check that the gate reads the
//! file and refuses before it instruments anything.
use super::Fixture;
use super::subprocess::Output;
use serde_json::Value;
use std::fs;

/// The floor file, as the gate names it.
const FLOOR_FILE: &str = "validation/cargo-llvm-cov-version";

/// Run the coverage gate with `floor` in the floor file and cargo-llvm-cov
/// reporting `banner`; the other stand-ins report admitted tools.
fn gate(floor: &str, banner: &str) -> (Fixture, Output) {
    let fixture = Fixture::new();
    fixture.write(FLOOR_FILE, floor.as_bytes());
    let result = fixture.coverage("gate", None, &[("COVERAGE_TEST_CARGO_VERSION", banner)]);
    (fixture, result)
}

/// The gate under `floor` ran both profiles with cargo-llvm-cov `release`.
fn admitted(floor: &str, release: &str) -> Fixture {
    let (fixture, result) = gate(floor, &format!("cargo-llvm-cov {release}"));
    assert_eq!(
        result.status.code(),
        Some(0),
        "floor {floor:?}, release {release}: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    fixture.assert_complete_schedule("gate", None, "91");
    fixture
}

/// The gate refused with `refusal`, before it instrumented anything.
fn assert_refused(fixture: &Fixture, result: &Output, refusal: &str) {
    assert_eq!(result.status.code(), Some(1), "{refusal}");
    assert_eq!(String::from_utf8_lossy(&result.stderr), refusal);
    fixture.assert_preflight_failure(result);
}

/// The gate under `floor` refused cargo-llvm-cov `release`, naming both.
fn assert_release_refused(floor: &str, release: &str) {
    let (fixture, result) = gate(floor, &format!("cargo-llvm-cov {release}"));
    assert_refused(&fixture, &result, &release_refusal(floor, release));
}

/// The gate's refusal under `floor` of cargo-llvm-cov reporting `release`:
/// it shows what the tool printed, the newline that ends the line included.
fn release_refusal(floor: &str, release: &str) -> String {
    let major = floor.split('.').next().unwrap();
    format!(
        "Maintenance: FAIL: coverage requires cargo-llvm-cov {floor} or a later \
         {major}.x release; found \"cargo-llvm-cov {release}\\n\"\n"
    )
}

#[test]
fn the_coverage_gate_admits_a_cargo_llvm_cov_after_its_floor() {
    admitted("0.8.7", "0.9.3");
}

/// The floor admits more than one release, so the run's metadata must name
/// the cargo-llvm-cov that measured it.
#[test]
fn a_coverage_run_records_the_cargo_llvm_cov_it_ran() {
    let fixture = admitted("0.8.7", "0.9.3");
    let metadata: Value =
        serde_json::from_str(&fixture.read("target/coverage/toolchain.json")).unwrap();
    assert_eq!(metadata["cargo_llvm_cov"], "0.9.3");
    assert_eq!(
        metadata["cargo_llvm_cov_observation"],
        "cargo-llvm-cov 0.9.3"
    );
}

#[test]
fn the_coverage_gate_refuses_a_cargo_llvm_cov_before_its_floor() {
    assert_release_refused("0.8.7", "0.8.6");
}

/// A command substitution would drop both newlines, and with them the sign
/// that the tool printed more than its one line.
#[test]
fn the_coverage_gate_refuses_a_banner_ending_in_two_newlines() {
    // The stand-in, like cargo-llvm-cov, ends what it prints with a newline.
    let (fixture, result) = gate("0.8.7", "cargo-llvm-cov 0.8.7\n");
    let refusal = "Maintenance: FAIL: coverage requires cargo-llvm-cov 0.8.7 or a \
                   later 0.x release; found \"cargo-llvm-cov 0.8.7\\n\\n\"\n";
    assert_refused(&fixture, &result, refusal);
}

/// A gate that kept a release of its own would admit the floor of the
/// committed file here.
#[test]
fn the_coverage_gate_reads_its_floor_from_the_floor_file() {
    assert_release_refused("0.8.8", "0.8.7");
}

/// The policy tests read the floor file by the same rule.
#[test]
fn the_coverage_gate_admits_a_floor_file_ending_in_one_newline() {
    admitted("0.8.7\n", "0.8.7");
}

/// A floor file that names no release is the repository's defect. The quotes
/// show the white space.
#[test]
fn the_coverage_gate_refuses_a_floor_file_that_holds_no_release() {
    for floor in [
        "",
        "0.8",
        "0.8.7.0",
        "0.8.7 ",
        " 0.8.7",
        "0.8.7\n\n",
        "0.8.7\r\n",
    ] {
        let (fixture, result) = gate(floor, "cargo-llvm-cov 0.8.7");
        let refusal = format!(
            "Maintenance: FAIL: {FLOOR_FILE}: not a release MAJOR.MINOR.PATCH of \
             numbers of at most 18 decimal digits; found {floor:?}\n"
        );
        assert_refused(&fixture, &result, &refusal);
    }
}

#[test]
fn the_coverage_gate_refuses_a_missing_floor_file() {
    let fixture = Fixture::new();
    fs::remove_file(fixture.root().join(FLOOR_FILE)).unwrap();
    let result = fixture.coverage("gate", None, &[]);
    assert_eq!(result.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert!(stderr.contains(FLOOR_FILE), "{stderr}");
    fixture.assert_preflight_failure(&result);
}

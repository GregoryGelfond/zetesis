//! The oracle gate's floor for elenctic: `validation/elenctic-version` names
//! the earliest release the gate admits, and it admits only releases of that
//! floor's major version.
use super::Fixture;
use super::subprocess::Output;
use std::fs;

/// The pinned clingo release, which elenctic must embed.
const CLINGO: &str = include_str!("../../../../../validation/clingo-version");

/// Run the oracle gate with `floor` in the floor file and the environment
/// `changes`; stand-ins pass the campaigns and the check of their runs.
fn gate(floor: &str, changes: &[(&str, &str)]) -> (Fixture, Output) {
    let fixture = Fixture::new();
    fixture.write("validation/elenctic-version", floor.as_bytes());
    fixture.tool("bin/maintenance", "maintenance");
    let mut command = fixture.command("scripts/check.sh");
    command
        .arg("oracle")
        .env("CHECK_TEST_TRACE", fixture.root().join("trace"))
        .env(
            "ZETESIS_MAINTENANCE",
            fixture.root().join("bin/maintenance"),
        );
    for &(key, value) in changes {
        command.env(key, value);
    }
    let result = command.bounded_output();
    (fixture, result)
}

/// The gate's refusal under `floor` of elenctic reporting `release` over
/// `embedded`, the clingo it embeds.
fn refusal(floor: &str, release: &str, embedded: &str) -> String {
    let major = floor.split('.').next().unwrap();
    format!(
        "Oracle checks require elenctic {floor} or a later {major}.x release, \
         with clingo {CLINGO}; found elenctic {release} | MIT\n\
         clingo {embedded} | clingcon 5.2.2\n"
    )
}

/// The gate refused before it started a campaign.
fn assert_no_campaign(fixture: &Fixture) {
    let trace = fs::read_to_string(fixture.root().join("trace")).unwrap_or_default();
    assert!(!trace.contains("cargo test "), "{trace}");
    assert!(!fixture.root().join("target/oracle-checks").exists());
}

/// The gate under `floor` ran its campaigns with elenctic `release`.
fn assert_admitted(floor: &str, release: &str) {
    let (fixture, result) = gate(floor, &[("CHECK_TEST_ELENCTIC_VERSION", release)]);
    assert_eq!(
        result.status.code(),
        Some(0),
        "floor {floor}, release {release}: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(
        fixture.read("trace").contains("cargo test "),
        "floor {floor}, release {release}"
    );
}

/// The gate under `floor` refused elenctic `release`, naming both.
fn assert_refused(floor: &str, release: &str) {
    let (fixture, result) = gate(floor, &[("CHECK_TEST_ELENCTIC_VERSION", release)]);
    assert_eq!(
        result.status.code(),
        Some(2),
        "floor {floor}, release {release}"
    );
    assert_eq!(
        String::from_utf8_lossy(&result.stderr),
        refusal(floor, release, CLINGO)
    );
    assert_no_campaign(&fixture);
}

/// A gate that ignored the floor file, or checked no release at all, would
/// run its campaigns here.
#[test]
fn the_oracle_gate_refuses_an_elenctic_before_its_floor() {
    for (floor, release) in [("1.1.1", "1.1.0"), ("1.1.0", "1.0.9"), ("1.1.0", "0.9.0")] {
        assert_refused(floor, release);
    }
}

/// The floor itself, a later patch and a later minor release are admitted;
/// a later minor release decides the order whatever its patch number.
#[test]
fn the_oracle_gate_admits_an_elenctic_at_or_after_its_floor() {
    for (floor, release) in [
        ("1.1.0", "1.1.0"),
        ("1.1.0", "1.1.1"),
        ("1.1.0", "1.2.0"),
        ("1.1.1", "1.2.0"),
    ] {
        assert_admitted(floor, release);
    }
}

/// The floor admits more than one release, so the run's records must name
/// the elenctic that judged its contracts.
#[test]
fn an_oracle_run_records_the_elenctic_version_report() {
    let (fixture, result) = gate("1.1.0", &[("CHECK_TEST_ELENCTIC_VERSION", "1.2.0")]);
    assert_eq!(
        result.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let records: Vec<_> = fs::read_dir(fixture.root().join("target/oracle-checks"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    assert_eq!(records.len(), 1);
    assert_eq!(
        fs::read_to_string(records[0].join("elenctic-version.txt")).unwrap(),
        format!("elenctic 1.2.0 | MIT\nclingo {CLINGO} | clingcon 5.2.2\n")
    );
}

/// Compared as text, 1.10.0 would come before 1.2.0, and 1.9.0 after 1.10.0.
#[test]
fn the_oracle_gate_orders_elenctic_releases_by_number() {
    assert_admitted("1.2.0", "1.10.0");
    assert_refused("1.10.0", "1.9.0");
}

/// A later major release may change what a contract means.
#[test]
fn the_oracle_gate_refuses_a_later_major_release_of_elenctic() {
    for release in ["2.0.0", "2.1.0"] {
        assert_refused("1.1.0", release);
    }
}

/// Each is refused, never read as some nearby release.
#[test]
fn the_oracle_gate_refuses_an_elenctic_release_that_is_not_three_numbers() {
    for release in [
        "", "1.2", "1.2.0.1", "1..0", ".1.0", "1.2.", "1.2.0rc1", "v1.2.0", "+1.2.0",
    ] {
        assert_refused("1.1.0", release);
    }
}

/// The shell's signed 64-bit integers hold every number of 18 digits but not
/// every one of 19. Leading zeros count; without the bound, each release here
/// would be admitted.
#[test]
fn the_oracle_gate_refuses_an_elenctic_number_of_more_than_18_digits() {
    for release in [
        "0000000000000000001.1.0",
        "1.0000000000000000002.0",
        "1.2.1000000000000000000",
    ] {
        assert_refused("1.1.0", release);
    }
}

#[test]
fn the_oracle_gate_admits_an_elenctic_number_of_18_digits() {
    for release in [
        "000000000000000001.1.0",
        "1.999999999999999999.0",
        "1.1.999999999999999999",
    ] {
        assert_admitted("1.1.0", release);
    }
}

/// The gate refused the floor file holding `floor`, quoting `shown`: the
/// text less the one newline it may end in.
fn assert_floor_refused(floor: &str, shown: &str) {
    let (fixture, result) = gate(floor, &[]);
    assert_eq!(result.status.code(), Some(2), "floor {floor:?}");
    assert_eq!(
        String::from_utf8_lossy(&result.stderr),
        format!(
            "Oracle checks require a release MAJOR.MINOR.PATCH in \
             validation/elenctic-version; found '{shown}'\n"
        )
    );
    assert_no_campaign(&fixture);
}

/// A floor file that names no release is the repository's defect.
#[test]
fn the_oracle_gate_refuses_a_floor_that_is_not_a_release() {
    for floor in ["", "1.1", "1.1.0.0", "1.1.x", "1.1.0000000000000000000"] {
        assert_floor_refused(floor, floor);
    }
}

/// The contract test reads the floor file by the same rule; its tests use
/// the same texts.
#[test]
fn the_oracle_gate_admits_a_floor_file_ending_in_one_newline() {
    for floor in ["1.1.0", "1.1.0\n"] {
        assert_admitted(floor, "1.1.0");
    }
}

/// The contract test reads the floor file by the same rule; its tests use
/// the same texts. The quotes show the white space.
#[test]
fn the_oracle_gate_refuses_a_floor_file_with_other_white_space() {
    for (floor, shown) in [
        ("1.1.0 ", "1.1.0 "),
        (" 1.1.0", " 1.1.0"),
        ("1.1.0\t", "1.1.0\t"),
        ("1.1.0 \n", "1.1.0 "),
        ("1.1.0\n\n", "1.1.0\n"),
        ("\n1.1.0", "\n1.1.0"),
        ("1.1.0\r\n", "1.1.0\r"),
    ] {
        assert_floor_refused(floor, shown);
    }
}

/// An admitted release still has to report the pinned clingo; the pin
/// followed by another digit names another release.
#[test]
fn the_oracle_gate_refuses_an_elenctic_over_another_clingo() {
    for embedded in ["0.0.0".to_owned(), format!("{CLINGO}0")] {
        let (fixture, result) = gate(
            "1.1.0",
            &[
                ("CHECK_TEST_ELENCTIC_VERSION", "1.1.0"),
                ("CHECK_TEST_ELENCTIC_CLINGO_VERSION", &embedded),
            ],
        );
        assert_eq!(result.status.code(), Some(2), "{embedded}");
        assert_eq!(
            String::from_utf8_lossy(&result.stderr),
            refusal("1.1.0", "1.1.0", &embedded)
        );
        assert_no_campaign(&fixture);
    }
}

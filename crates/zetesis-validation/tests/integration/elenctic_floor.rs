//! The floor by which the opt-in contract test admits elenctic: a release of
//! the floor's major version, at or after the floor, over the pinned clingo.

use crate::support::elenctic::reported_release;
use zetesis_validation::release::{Release, parse_floor_file};

/// The release `text` names.
fn release(text: &str) -> Release {
    text.parse()
        .unwrap_or_else(|error| panic!("{text:?}: {error}"))
}

/// elenctic's version report, shortened, of `release` over `clingo`.
fn version_report(release: &str, clingo: &str) -> String {
    format!("elenctic {release} | MIT\nclingo {clingo} | clingcon 5.2.2\n")
}

#[test]
fn a_floor_refuses_an_earlier_release() {
    for (floor, found) in [("1.1.1", "1.1.0"), ("1.1.0", "1.0.9"), ("1.1.0", "0.9.0")] {
        assert!(
            !release(floor).admits(release(found)),
            "floor {floor}, found {found}"
        );
    }
}

/// The floor itself, a later patch and a later minor release are admitted;
/// a later minor release decides the order whatever its patch number.
#[test]
fn a_floor_admits_a_release_at_or_after_it() {
    for (floor, found) in [
        ("1.1.0", "1.1.0"),
        ("1.1.0", "1.1.1"),
        ("1.1.0", "1.2.0"),
        ("1.1.1", "1.2.0"),
    ] {
        assert!(
            release(floor).admits(release(found)),
            "floor {floor}, found {found}"
        );
    }
}

/// Compared as text, 1.10.0 would come before 1.2.0, and 1.9.0 after 1.10.0.
#[test]
fn releases_are_ordered_by_number() {
    assert!(release("1.2.0").admits(release("1.10.0")));
    assert!(!release("1.10.0").admits(release("1.9.0")));
}

/// A later major release may change what a contract means.
#[test]
fn a_floor_refuses_a_later_major_release() {
    for later in ["2.0.0", "2.1.0"] {
        assert!(!release("1.1.0").admits(release(later)), "{later}");
    }
}

#[test]
fn text_other_than_three_decimal_numerals_is_not_a_release() {
    for text in [
        "", "1.2", "1.2.0.1", "1..0", ".1.0", "1.2.", "1.2.0rc1", "v1.2.0", "+1.2.0", " 1.2.0",
    ] {
        assert!(text.parse::<Release>().is_err(), "{text:?}");
    }
}

/// The gate's shell compares signed 64-bit integers, which hold every number
/// of 18 digits but not every one of 19. Leading zeros count.
#[test]
fn a_number_of_more_than_18_digits_is_not_a_release() {
    for text in [
        "0000000000000000001.1.0",
        "1.0000000000000000002.0",
        "1.2.1000000000000000000",
    ] {
        assert!(text.parse::<Release>().is_err(), "{text:?}");
    }
}

#[test]
fn a_number_of_18_digits_is_a_release() {
    for text in [
        "000000000000000001.1.0",
        "1.999999999999999999.0",
        "1.1.999999999999999999",
    ] {
        assert!(text.parse::<Release>().is_ok(), "{text:?}");
    }
}

#[test]
fn the_parse_error_names_the_form_of_a_release() {
    let error = "1.2".parse::<Release>().unwrap_err();
    assert!(error.to_string().contains("MAJOR.MINOR.PATCH"), "{error}");
}

#[test]
fn the_major_version_is_the_first_number() {
    assert_eq!(release("12.3.4").major(), 12);
}

#[test]
fn elenctic_reports_its_release_after_its_name() {
    assert_eq!(
        reported_release(&version_report("1.2.0", "5.8.3"), "5.8.3"),
        Some(release("1.2.0"))
    );
}

/// elenctic judges contracts with the clingo it embeds; 5.8.30 is not 5.8.3.
#[test]
fn a_report_over_another_clingo_names_no_release() {
    for embedded in ["0.0.0", "5.8.30"] {
        assert_eq!(
            reported_release(&version_report("1.2.0", embedded), "5.8.3"),
            None,
            "{embedded}"
        );
    }
}

#[test]
fn a_report_without_its_clingo_names_no_release() {
    assert_eq!(reported_release("elenctic 1.2.0\n", "5.8.3"), None);
}

#[test]
fn a_report_by_another_program_names_no_release() {
    let report = "clingo 1.2.0 | MIT\nclingo 5.8.3 | clingcon 5.2.2\n";
    assert_eq!(reported_release(report, "5.8.3"), None);
}

#[test]
fn a_report_of_an_unparsed_release_names_no_release() {
    assert_eq!(
        reported_release(&version_report("1.2", "5.8.3"), "5.8.3"),
        None
    );
}

#[test]
fn a_release_displays_as_its_three_numbers() {
    assert_eq!(release("1.10.0").to_string(), "1.10.0");
}

/// The oracle gate reads the floor file by the same rule; its fixture tests
/// use the same texts.
#[test]
fn a_floor_file_may_end_in_one_newline() {
    for text in ["1.1.0", "1.1.0\n"] {
        assert_eq!(
            parse_floor_file(text).ok(),
            Some(release("1.1.0")),
            "{text:?}"
        );
    }
}

/// The oracle gate reads the floor file by the same rule; its fixture tests
/// use the same texts.
#[test]
fn a_floor_file_with_other_white_space_holds_no_floor() {
    for text in [
        "1.1.0 ",
        " 1.1.0",
        "1.1.0\t",
        "1.1.0 \n",
        "1.1.0\n\n",
        "\n1.1.0",
        "1.1.0\r\n",
    ] {
        assert!(parse_floor_file(text).is_err(), "{text:?}");
    }
}

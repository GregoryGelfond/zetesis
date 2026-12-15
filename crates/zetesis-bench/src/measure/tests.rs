use super::*;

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
fn the_sealed_output_counts_its_bytes() {
    assert_eq!(seal(b"abc").bytes, 3);
}

#[test]
fn the_sealed_output_keeps_its_digest() {
    // SHA-256 of "abc", FIPS 180-2 appendix B.1.
    assert_eq!(
        seal(b"abc").sha256,
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

#[test]
fn the_tool_names_itself() {
    assert_eq!(tool().unwrap().name, "zetesis-bench");
}

#[test]
fn the_tool_seals_the_running_executable() {
    let tool = tool().unwrap();
    assert_eq!(tool.sha256, file_sha256(&tool.executable).unwrap());
}

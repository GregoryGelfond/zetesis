use super::*;

const CPUINFO: &str = "processor\t: 0\nmodel name\t: Example CPU 9000\n\n\
                       processor\t: 1\nmodel name\t: Example CPU 9000\n";

#[test]
fn the_first_line_is_trimmed() {
    assert_eq!(first_line(b"  5.8.3 \nmore\n").as_deref(), Some("5.8.3"));
}

#[test]
fn an_empty_first_line_is_absent() {
    assert_eq!(first_line(b"\nlater\n"), None);
}

#[test]
fn a_first_line_that_is_not_utf8_is_absent() {
    assert_eq!(first_line(&[0xff, b'\n']), None);
}

#[test]
fn an_os_release_value_loses_its_quotes() {
    let text = "NAME=\"Fedora Linux\"\nVERSION_ID=45\n";
    assert_eq!(os_release(text, "NAME").as_deref(), Some("Fedora Linux"));
}

#[test]
fn an_os_release_key_matches_whole() {
    // VERSION is a prefix of VERSION_ID; the reader must not confuse them.
    let text = "VERSION=\"45 (Workstation)\"\nVERSION_ID=45\n";
    assert_eq!(os_release(text, "VERSION_ID").as_deref(), Some("45"));
}

#[test]
fn a_missing_os_release_key_is_absent() {
    assert_eq!(os_release("NAME=x\n", "VERSION_ID"), None);
}

#[test]
fn an_empty_os_release_value_is_absent() {
    assert_eq!(os_release("NAME=\"\"\n", "NAME"), None);
}

#[test]
fn the_processor_name_is_the_first_model_name() {
    assert_eq!(processor_name(CPUINFO).as_deref(), Some("Example CPU 9000"));
}

#[test]
fn an_empty_processor_name_is_absent() {
    assert_eq!(processor_name("model name\t:\n"), None);
}

#[test]
fn the_logical_processors_are_counted() {
    assert_eq!(processors(CPUINFO), Some(2));
}

#[test]
fn no_listed_processor_is_absent() {
    assert_eq!(processors("model name : x\n"), None);
}

#[test]
fn the_memory_total_is_in_bytes() {
    let text = "MemTotal:       16384 kB\nMemFree: 1 kB\n";
    assert_eq!(memory_total(text), Some(16384 * 1024));
}

#[test]
fn a_memory_total_without_its_unit_is_absent() {
    assert_eq!(memory_total("MemTotal: 16384\n"), None);
}

#[test]
fn a_memory_total_that_overflows_is_absent() {
    let text = format!("MemTotal: {} kB\n", u64::MAX);
    assert_eq!(memory_total(&text), None);
}

#[test]
fn a_probe_reads_the_first_line_of_a_system_tool() {
    // `uname` exists on every host the bench supports.
    assert!(probe("uname", &[]).is_some());
}

#[test]
fn a_probe_of_a_missing_tool_is_absent() {
    assert_eq!(probe("zetesis-bench-no-such-tool", &[]), None);
}

#[test]
fn a_probe_that_fails_is_absent() {
    // `uname` refuses an option it does not have.
    assert_eq!(probe("uname", &["--zetesis-bench-no-such-option"]), None);
}

#[test]
fn the_host_names_its_kernel_release() {
    assert!(Host::read().kernel_release.is_some());
}

#[test]
fn the_host_names_its_memory() {
    assert!(Host::read().memory_bytes.is_some_and(|bytes| bytes > 0));
}

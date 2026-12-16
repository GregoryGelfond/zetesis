//! A host's identity is read from what its own tools and files say. The
//! reading is checked on fixtures of known and missing outputs, so that it
//! does not depend on the machine the tests run on.

use std::sync::atomic::AtomicBool;

use zetesis_bench::host::{self, Host, LinuxProbes, MacosProbes};
use zetesis_test_support::scripts;

use crate::support::measure::{OUTLIVES_THE_TEST, escaping, kill};
use crate::support::table::assert_rows;

/// A directory of fake probes, each of which appends its name to the
/// directory's `log` when it runs: `uname`, which then runs `uname`, and
/// `sw_vers` and `sysctl`, which print a line.
struct Probes {
    directory: tempfile::TempDir,
}

impl Probes {
    fn new(uname: &str) -> Self {
        let directory = tempfile::tempdir().unwrap();
        let log = scripts::quote(&directory.path().join("log"));
        for (name, then) in [
            ("uname", uname),
            ("sw_vers", "echo 1"),
            ("sysctl", "echo 1"),
        ] {
            let body = format!("echo {name} >> {log}\n{then}");
            scripts::executable(&directory.path().join(name), &body);
        }
        Self { directory }
    }

    /// The host these probes identify, read with `cancelled` set or not.
    fn read(&self, cancelled: bool) -> Result<Host, host::Error> {
        Host::probed(
            self.directory.path().as_os_str(),
            &AtomicBool::new(cancelled),
        )
    }

    /// The names of the probes that ran, in order.
    fn log(&self) -> String {
        std::fs::read_to_string(self.directory.path().join("log")).unwrap_or_default()
    }
}

#[test]
fn a_cancelled_reading_starts_no_probe() {
    let probes = Probes::new("echo 1");
    let _ = probes.read(true);
    assert_eq!(probes.log(), "");
}

#[test]
fn a_cancelled_reading_is_refused_as_cancelled() {
    let probes = Probes::new("echo 1");
    assert_eq!(probes.read(true), Err(host::Error::Cancelled));
}

// A probe that left its process group outlives its deadline and both
// cleanup intervals; its process is named so that it is not lost.
#[test]
fn a_probe_that_cannot_be_reaped_refuses_the_reading_with_its_process() {
    let probes = Probes::new(&escaping(OUTLIVES_THE_TEST));
    let read = probes.read(false);
    if let Err(host::Error::Unreaped { child, .. }) = &read {
        kill(*child);
    }
    assert!(
        matches!(&read, Err(host::Error::Unreaped { program, .. }) if program == "uname"),
        "{read:?}"
    );
}

#[test]
fn a_probe_that_is_not_found_leaves_its_field_absent() {
    let empty = tempfile::tempdir().unwrap();
    let read = Host::probed(empty.path().as_os_str(), &AtomicBool::new(false));
    assert_eq!(read.map(|host| host.kernel_release), Ok(None));
}

/// What a Mac's tools print, each line with its newline.
fn mac() -> MacosProbes {
    MacosProbes {
        uname_release: Some("25.2.0\n".into()),
        product_name: Some("macOS\n".into()),
        product_version: Some("26.2\n".into()),
        hw_model: Some("Mac16,8\n".into()),
        cpu_brand_string: Some("Apple M4 Pro\n".into()),
        hw_logicalcpu: Some("14\n".into()),
        hw_memsize: Some("51539607552\n".into()),
    }
}

/// The host that [`mac`]'s outputs identify.
fn mac_host() -> Host {
    Host {
        operating_system: Some("macOS".into()),
        operating_system_version: Some("26.2".into()),
        kernel_release: Some("25.2.0".into()),
        machine_model: Some("Mac16,8".into()),
        processor: Some("Apple M4 Pro".into()),
        logical_cores: Some(14),
        memory_bytes: Some(51_539_607_552),
    }
}

/// What a Linux host's files and `uname -r` say: two processors whose
/// `/proc/cpuinfo` names them, and an `os-release` with quoted values.
fn linux() -> LinuxProbes {
    LinuxProbes {
        uname_release: Some("6.12.48-1-amd64\n".into()),
        os_release: Some(
            "PRETTY_NAME=\"Debian GNU/Linux 13 (trixie)\"\n\
             NAME=\"Debian GNU/Linux\"\nVERSION_ID=\"13\"\nID=debian\n"
                .into(),
        ),
        dmi_product_name: Some("Example Model 1\n".into()),
        cpuinfo: Some(
            "processor\t: 0\nmodel name\t: Example CPU @ 3.00GHz\n\n\
             processor\t: 1\nmodel name\t: Example CPU @ 3.00GHz\n"
                .into(),
        ),
        meminfo: Some("MemTotal:       32507112 kB\nMemFree:         1048576 kB\n".into()),
    }
}

/// The host that [`linux`]'s outputs identify.
fn linux_host() -> Host {
    Host {
        operating_system: Some("Debian GNU/Linux".into()),
        operating_system_version: Some("13".into()),
        kernel_release: Some("6.12.48-1-amd64".into()),
        machine_model: Some("Example Model 1".into()),
        processor: Some("Example CPU @ 3.00GHz".into()),
        logical_cores: Some(2),
        memory_bytes: Some(32_507_112 * 1024),
    }
}

/// `fixture` once `change` is made to it.
fn with<Fixture>(mut fixture: Fixture, change: impl FnOnce(&mut Fixture)) -> Fixture {
    change(&mut fixture);
    fixture
}

#[test]
fn a_mac_is_identified_by_what_its_tools_print() {
    assert_eq!(mac().host(), mac_host());
}

// A tool that could not be run, or whose first line is empty or not the
// number expected, leaves its field absent and no other.
#[test]
fn each_mac_output_that_cannot_be_read_is_absent_as_tabled() {
    let rows = [
        (
            "no uname -r",
            with(mac(), |p| p.uname_release = None),
            with(mac_host(), |h| h.kernel_release = None),
        ),
        (
            "no product name",
            with(mac(), |p| p.product_name = None),
            with(mac_host(), |h| h.operating_system = None),
        ),
        (
            "a blank product name",
            with(mac(), |p| p.product_name = Some("\n".into())),
            with(mac_host(), |h| h.operating_system = None),
        ),
        (
            "no product version",
            with(mac(), |p| p.product_version = None),
            with(mac_host(), |h| h.operating_system_version = None),
        ),
        (
            "no hw.model",
            with(mac(), |p| p.hw_model = None),
            with(mac_host(), |h| h.machine_model = None),
        ),
        (
            "no brand string",
            with(mac(), |p| p.cpu_brand_string = None),
            with(mac_host(), |h| h.processor = None),
        ),
        (
            "no hw.logicalcpu",
            with(mac(), |p| p.hw_logicalcpu = None),
            with(mac_host(), |h| h.logical_cores = None),
        ),
        (
            "a count that is not a number",
            with(mac(), |p| p.hw_logicalcpu = Some("fourteen\n".into())),
            with(mac_host(), |h| h.logical_cores = None),
        ),
        (
            "no hw.memsize",
            with(mac(), |p| p.hw_memsize = None),
            with(mac_host(), |h| h.memory_bytes = None),
        ),
        (
            "an empty hw.memsize",
            with(mac(), |p| p.hw_memsize = Some(String::new())),
            with(mac_host(), |h| h.memory_bytes = None),
        ),
    ];
    assert_rows(rows.map(|(row, probes, expected)| (row, probes.host(), expected)));
}

/// The system's name that an `os-release` of the one line `NAME=` and
/// `written` gives.
fn system_named(written: &str) -> Option<String> {
    let probes = LinuxProbes {
        os_release: Some(format!("NAME={written}\n")),
        ..LinuxProbes::default()
    };
    probes.host().operating_system
}

// os-release(5): a value is written as a shell word: in single quotes as
// written, in double quotes with `$`, `"`, `\` and `` ` `` escaped by a
// backslash, or bare with any character so escaped.
#[test]
fn each_way_an_os_release_value_is_written_is_read_as_tabled() {
    let named = |name: &str| Some(name.to_owned());
    assert_rows([
        ("double quotes", system_named("\"A B\""), named("A B")),
        ("single quotes", system_named("'A B'"), named("A B")),
        (
            "escapes in double quotes",
            system_named(r#""\"A\" \$B \\C \`D\`""#),
            named(r#""A" $B \C `D`"#),
        ),
        (
            "a backslash before another character in double quotes",
            system_named(r#""A\nB""#),
            named(r"A\nB"),
        ),
        (
            "a backslash in single quotes",
            system_named(r"'A\B'"),
            named(r"A\B"),
        ),
        ("bare", system_named("A"), named("A")),
        ("a bare escape", system_named(r"A\ B"), named("A B")),
        ("a quote left open", system_named("\"A B"), None),
        ("empty single quotes", system_named("''"), None),
    ]);
}

#[test]
fn a_linux_host_is_identified_by_what_its_files_say() {
    assert_eq!(linux().host(), linux_host());
}

// A file that could not be read, or that lacks the value or holds one that
// cannot be read, leaves absent the fields read from it and no other.
#[test]
fn each_linux_output_that_cannot_be_read_is_absent_as_tabled() {
    let unnamed_system = "NAME=\"\"\nID=debian\n";
    let unnamed_processor = "processor\t: 0\nBogoMIPS\t: 50.00\n";
    let uncounted_processor = "model name\t: Example CPU @ 3.00GHz\n";
    let overflowing_total = format!("MemTotal: {} kB\n", u64::MAX);
    let no_system = |h: &mut Host| (h.operating_system, h.operating_system_version) = (None, None);
    let no_processor = |h: &mut Host| (h.processor, h.logical_cores) = (None, None);
    let one_unnamed = |h: &mut Host| (h.processor, h.logical_cores) = (None, Some(1));
    let rows = [
        (
            "no uname -r",
            with(linux(), |p| p.uname_release = None),
            with(linux_host(), |h| h.kernel_release = None),
        ),
        (
            "no os-release",
            with(linux(), |p| p.os_release = None),
            with(linux_host(), no_system),
        ),
        (
            "an os-release with an empty name and no version",
            with(linux(), |p| p.os_release = Some(unnamed_system.into())),
            with(linux_host(), no_system),
        ),
        (
            "no product name",
            with(linux(), |p| p.dmi_product_name = None),
            with(linux_host(), |h| h.machine_model = None),
        ),
        (
            "a blank product name",
            with(linux(), |p| p.dmi_product_name = Some(" \n".into())),
            with(linux_host(), |h| h.machine_model = None),
        ),
        (
            "no cpuinfo",
            with(linux(), |p| p.cpuinfo = None),
            with(linux_host(), no_processor),
        ),
        (
            "a cpuinfo that names no processor model",
            with(linux(), |p| p.cpuinfo = Some(unnamed_processor.into())),
            with(linux_host(), one_unnamed),
        ),
        (
            "a cpuinfo that lists no processor",
            with(linux(), |p| p.cpuinfo = Some(uncounted_processor.into())),
            with(linux_host(), |h| h.logical_cores = None),
        ),
        (
            "no meminfo",
            with(linux(), |p| p.meminfo = None),
            with(linux_host(), |h| h.memory_bytes = None),
        ),
        (
            "a total without its unit",
            with(linux(), |p| p.meminfo = Some("MemTotal: 32507112\n".into())),
            with(linux_host(), |h| h.memory_bytes = None),
        ),
        (
            "a total whose bytes are not a u64",
            with(linux(), |p| p.meminfo = Some(overflowing_total)),
            with(linux_host(), |h| h.memory_bytes = None),
        ),
    ];
    assert_rows(rows.map(|(row, probes, expected)| (row, probes.host(), expected)));
}

// A host error says what stopped the reading; an unreaped probe is named
// with its process.
#[test]
fn each_host_error_s_message_is_as_tabled() {
    let unreaped = host::Error::Unreaped {
        program: "uname".into(),
        child: 7,
    };
    assert_rows(
        [
            (
                "cancelled",
                host::Error::Cancelled.to_string(),
                "cancelled while the host was read",
            ),
            (
                "unreaped",
                unreaped.to_string(),
                "the host probe uname: its process 7 could not be reaped",
            ),
        ]
        .map(|(row, found, expected)| (row, found, expected.to_owned())),
    );
}

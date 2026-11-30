//! The default memory allowance and the host readings behind it.

use super::{allowance, available_memory, memory_total};
use std::collections::HashMap;
use std::path::Path;

/// A reader over the given files and nothing else, shared with the cgroup
/// tests.
pub(super) fn files<'a>(entries: &'a [(&str, &str)]) -> impl Fn(&Path) -> Option<String> + 'a {
    let map: HashMap<&Path, &str> = entries
        .iter()
        .map(|&(path, text)| (Path::new(path), text))
        .collect();
    move |path| map.get(path).map(|text| (*text).to_owned())
}

const MEMINFO: (&str, &str) = ("/proc/meminfo", "MemTotal:        4194304 kB\n");
const IN_GROUP: (&str, &str) = ("/proc/self/cgroup", "0::/app\n");

#[test]
fn the_default_allowance_is_half_of_the_available_memory() {
    assert_eq!(allowance(Some(48 << 30)), 24 << 30);
}

#[test]
fn a_small_reading_is_halved_without_a_floor() {
    // A fixed two-gibibyte floor would give a one-gibibyte container more than
    // its limit; the container's limit reaches the reading by the tests below.
    assert_eq!(allowance(Some(1 << 30)), 1 << 29);
}

#[test]
fn without_a_reading_the_default_is_the_reference() {
    assert_eq!(allowance(None), crate::SolveConfig::REFERENCE_MEMORY);
}

#[test]
fn meminfo_reports_its_total_in_bytes() {
    let meminfo = "MemTotal:       16314508 kB\nMemFree:          123456 kB\n";
    assert_eq!(memory_total(meminfo), Some(16_314_508 * 1024));
}

#[cfg(target_os = "macos")]
#[test]
fn the_kernel_reading_matches_the_system_sysctl() {
    // The system tool reads the same kernel value through its own call.
    let output = std::process::Command::new("/usr/sbin/sysctl")
        .args(["-n", "hw.memsize"])
        .output()
        .unwrap();
    let reported: u64 = std::str::from_utf8(&output.stdout)
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    assert_eq!(super::read_host_memory(), Some(reported));
}

#[test]
fn a_group_limit_below_physical_memory_binds() {
    let read = files(&[
        MEMINFO,
        IN_GROUP,
        ("/sys/fs/cgroup/app/memory.max", "1073741824\n"),
    ]);
    assert_eq!(available_memory(read), Some(1 << 30));
}

#[test]
fn a_version1_unlimited_value_leaves_physical_memory() {
    let read = files(&[
        MEMINFO,
        ("/proc/self/cgroup", "4:memory:/\n"),
        (
            "/sys/fs/cgroup/memory/memory.limit_in_bytes",
            "9223372036854771712\n",
        ),
    ]);
    assert_eq!(available_memory(read), Some(4 << 30));
}

#[test]
fn without_a_group_file_the_reading_is_physical_memory() {
    assert_eq!(available_memory(files(&[MEMINFO])), Some(4 << 30));
}

#[test]
fn without_meminfo_a_group_limit_is_no_reading() {
    let read = files(&[IN_GROUP, ("/sys/fs/cgroup/app/memory.max", "1073741824\n")]);
    assert_eq!(available_memory(read), None);
}

#[test]
fn hidden_measurement_flags_disable_the_named_learning_policies() {
    use clap::Parser;
    use zetesis_ferraris::ConflictCore;
    use zetesis_solve::LearningSwitch;

    let ordinary = crate::Options::try_parse_from(["zetesis"]).unwrap();
    let config = crate::SolveConfig::from(&ordinary);
    assert!(config.learning);
    assert_eq!(config.conflict_learning, LearningSwitch::Enabled);
    assert_eq!(config.bound_learning, LearningSwitch::Enabled);
    assert_eq!(config.scale_learning_attempts, LearningSwitch::Enabled);
    assert_eq!(config.conflict_core, ConflictCore::Full);

    let isolated = crate::Options::try_parse_from([
        "zetesis",
        "--disable-conflict-learning",
        "--disable-bound-learning",
        "--no-learning-attempt-scaling",
        "--learning-conflict-core=minimized",
    ])
    .unwrap();
    let config = crate::SolveConfig::from(&isolated);
    assert!(config.learning);
    assert_eq!(config.conflict_learning, LearningSwitch::Disabled);
    assert_eq!(config.bound_learning, LearningSwitch::Disabled);
    assert_eq!(config.scale_learning_attempts, LearningSwitch::Disabled);
    assert_eq!(config.conflict_core, ConflictCore::Minimized);

    let off = crate::Options::try_parse_from(["zetesis", "--disable-learning"]).unwrap();
    assert!(!crate::SolveConfig::from(&off).learning);
}

#[test]
fn used_cores_require_an_explicit_event_allowance() {
    use clap::Parser;
    let error = crate::Options::try_parse_from(["zetesis", "--learning-conflict-core", "used"])
        .unwrap_err();
    assert_eq!(
        error.kind(),
        clap::error::ErrorKind::MissingRequiredArgument
    );
}

#[test]
fn used_core_bytes_reach_the_typed_solve_policy() {
    use clap::Parser;
    for bytes in ["0", "65536"] {
        let options = crate::Options::try_parse_from([
            "zetesis",
            "--learning-conflict-core",
            "used",
            "--learning-conflict-event-bytes",
            bytes,
        ])
        .unwrap();
        let config = crate::SolveConfig::from(&options);
        assert_eq!(config.conflict_core, zetesis_ferraris::ConflictCore::Used);
        assert_eq!(config.conflict_event_bytes, bytes.parse::<u64>().unwrap());
    }
}

#[test]
fn core_off_keeps_other_learning_enabled() {
    use clap::Parser;
    let options =
        crate::Options::try_parse_from(["zetesis", "--learning-conflict-core", "off"]).unwrap();
    let config = crate::SolveConfig::from(&options);
    assert_eq!(config.conflict_core, zetesis_ferraris::ConflictCore::Off);
    assert!(config.learning);
}

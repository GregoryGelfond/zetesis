//! The identity of the host a run measured on.
//!
//! Each field is read through `std` or a short, bounded child process
//! (`sw_vers`, `sysctl -n` and `uname` on macOS; `/proc`, `/sys`,
//! `/etc/os-release` and `uname` on Linux) and is `None` when it cannot be
//! read. No field is guessed, and no unsafe call is made. The child
//! processes are looked up on the fixed [`SYSTEM_PATH`], not on `PATH`, so a
//! user's own program of the same name is not asked.
//!
//! The record lets a reader judge two reports' hosts; it controls nothing:
//! the bench pins no processor and sets no frequency.

use std::ffi::OsStr;
use std::path::Path;
use std::time::Duration;

use serde::Serialize;
use zetesis_validation::process::{self, Capture, Invocation, Stop};

/// Where the host's own tools are looked up.
pub const SYSTEM_PATH: &str = "/usr/bin:/bin:/usr/sbin:/sbin";

/// Bounds of one probe: a system tool answers at once, in a line.
const PROBE_LIMITS: process::Limits = process::Limits {
    timeout: Duration::from_secs(5),
    max_output_bytes: 64 * 1024,
    cleanup_timeout: Duration::from_secs(1),
};

/// The host's identity; each field absent when it could not be read.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Host {
    /// The operating system's name, such as `macOS` or `Fedora Linux`.
    pub operating_system: Option<String>,
    /// The operating system's version, such as `27.2` or `45`.
    pub operating_system_version: Option<String>,
    /// The kernel's release (`uname -r`).
    pub kernel_release: Option<String>,
    /// The machine's model, such as `Mac16,8`.
    pub machine_model: Option<String>,
    /// The processor's name.
    pub processor: Option<String>,
    /// Logical processors of the host, not those available to the bench.
    pub logical_cores: Option<u64>,
    /// Physical memory, in bytes.
    pub memory_bytes: Option<u64>,
}

impl Host {
    /// Read the identity of the host this process runs on.
    ///
    /// Costs a few short child processes on macOS and a few small file
    /// reads on Linux; on any other system every field is absent.
    #[must_use]
    pub fn read() -> Self {
        let kernel_release = probe("uname", &["-r"]);
        match std::env::consts::OS {
            "macos" => Self {
                kernel_release,
                ..macos()
            },
            "linux" => Self {
                kernel_release,
                ..linux()
            },
            _ => Self::default(),
        }
    }
}

fn macos() -> Host {
    let sysctl = |name: &str| probe("sysctl", &["-n", name]);
    Host {
        operating_system: probe("sw_vers", &["-productName"]),
        operating_system_version: probe("sw_vers", &["-productVersion"]),
        kernel_release: None,
        machine_model: sysctl("hw.model"),
        processor: sysctl("machdep.cpu.brand_string"),
        logical_cores: sysctl("hw.logicalcpu").and_then(|text| text.parse().ok()),
        memory_bytes: sysctl("hw.memsize").and_then(|text| text.parse().ok()),
    }
}

fn linux() -> Host {
    let read = |path: &str| std::fs::read_to_string(path).ok();
    let release = read("/etc/os-release");
    let cpuinfo = read("/proc/cpuinfo");
    Host {
        operating_system: release.as_deref().and_then(|text| os_release(text, "NAME")),
        operating_system_version: release
            .as_deref()
            .and_then(|text| os_release(text, "VERSION_ID")),
        kernel_release: None,
        machine_model: read("/sys/devices/virtual/dmi/id/product_name")
            .and_then(|text| first_line(text.as_bytes())),
        processor: cpuinfo.as_deref().and_then(processor_name),
        logical_cores: cpuinfo.as_deref().and_then(processors),
        memory_bytes: read("/proc/meminfo").as_deref().and_then(memory_total),
    }
}

/// The first line of `program arguments`, when it ends normally with exit 0
/// and prints one.
fn probe(program: &str, arguments: &[&str]) -> Option<String> {
    let executable =
        process::resolve_executable(Path::new(program), Some(OsStr::new(SYSTEM_PATH))).ok()?;
    let arguments: Vec<_> = arguments.iter().map(Into::into).collect();
    let outcome = process::invoke(
        Invocation {
            executable: &executable,
            arguments: &arguments,
            directory: Path::new("/"),
        },
        PROBE_LIMITS,
    )
    .ok()?;
    let (capture, pending) = outcome.into_parts();
    if let Some(child) = pending {
        // A probe that outlives its interval is not waited for: its
        // field is absent and the child is left to the operating system.
        if let Some(child) = child.retry(PROBE_LIMITS.cleanup_timeout).pending {
            let _ = child.abandon();
        }
        return None;
    }
    exited_zero(&capture)
        .then(|| first_line(capture.stdout()))
        .flatten()
}

/// Whether a bounded command ran to its end with exit status 0.
pub(crate) fn exited_zero(capture: &Capture) -> bool {
    capture.stop() == Stop::Completed && capture.exit().is_some_and(|exit| exit.code == Some(0))
}

/// The first line of `bytes`, trimmed, when it is UTF-8 and not empty.
fn first_line(bytes: &[u8]) -> Option<String> {
    let text = std::str::from_utf8(bytes).ok()?;
    let line = text.lines().next()?.trim();
    (!line.is_empty()).then(|| line.to_owned())
}

/// The value of `key` in an `os-release` file, its quotes removed.
fn os_release(text: &str, key: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let value = line.strip_prefix(key)?.strip_prefix('=')?;
        let value = value.trim().trim_matches('"');
        (!value.is_empty()).then(|| value.to_owned())
    })
}

/// The value of the first `name : value` line of `/proc/cpuinfo` whose
/// name is `name`.
fn cpuinfo_values<'text>(text: &'text str, name: &str) -> impl Iterator<Item = &'text str> {
    let name = name.to_owned();
    text.lines().filter_map(move |line| {
        let (key, value) = line.split_once(':')?;
        (key.trim() == name).then(|| value.trim())
    })
}

/// The processor's name in `/proc/cpuinfo`.
fn processor_name(text: &str) -> Option<String> {
    cpuinfo_values(text, "model name")
        .next()
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
}

/// The logical processors `/proc/cpuinfo` lists.
fn processors(text: &str) -> Option<u64> {
    let count = cpuinfo_values(text, "processor").count();
    u64::try_from(count).ok().filter(|&count| count > 0)
}

/// `MemTotal` of `/proc/meminfo`, in bytes.
fn memory_total(text: &str) -> Option<u64> {
    let line = text
        .lines()
        .find_map(|line| line.strip_prefix("MemTotal:"))?;
    let kibibytes: u64 = line.trim().strip_suffix("kB")?.trim().parse().ok()?;
    kibibytes.checked_mul(1024)
}

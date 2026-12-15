//! The identity of the host a run measured on.
//!
//! Each field is read through `std` or a short, bounded child process
//! (`sw_vers`, `sysctl -n` and `uname` on macOS; `/proc`, `/sys`,
//! `/etc/os-release` and `uname` on Linux) and is `None` when it cannot be
//! read. No field is guessed, and no unsafe call is made. The child
//! processes are looked up on the fixed [`SYSTEM_PATH`], not on `PATH`, so a
//! user's own program of the same name is not asked.
//!
//! Probing and reading are apart: [`MacosProbes`] and [`LinuxProbes`] hold
//! what the probes said, and their `host` reads it without effects, so the
//! reading can be checked on any machine.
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
    /// Read the identity of the host this process runs on: run its probes
    /// ([`MacosProbes`] or [`LinuxProbes`]) and read what they say.
    ///
    /// Costs a few short child processes on macOS, and one with a few
    /// small file reads on Linux; on any other system every field is
    /// absent.
    #[must_use]
    pub fn read() -> Self {
        match std::env::consts::OS {
            "macos" => MacosProbes::run().host(),
            "linux" => LinuxProbes::run().host(),
            _ => Self::default(),
        }
    }
}

/// What a Mac's own tools printed: each the whole output of a probe that
/// ended with exit 0 and printed UTF-8, `None` otherwise.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MacosProbes {
    /// `uname -r`.
    pub uname_release: Option<String>,
    /// `sw_vers -productName`.
    pub product_name: Option<String>,
    /// `sw_vers -productVersion`.
    pub product_version: Option<String>,
    /// `sysctl -n hw.model`.
    pub hw_model: Option<String>,
    /// `sysctl -n machdep.cpu.brand_string`.
    pub cpu_brand_string: Option<String>,
    /// `sysctl -n hw.logicalcpu`.
    pub hw_logicalcpu: Option<String>,
    /// `sysctl -n hw.memsize`.
    pub hw_memsize: Option<String>,
}

impl MacosProbes {
    fn run() -> Self {
        let sysctl = |name: &str| probe("sysctl", &["-n", name]);
        Self {
            uname_release: probe("uname", &["-r"]),
            product_name: probe("sw_vers", &["-productName"]),
            product_version: probe("sw_vers", &["-productVersion"]),
            hw_model: sysctl("hw.model"),
            cpu_brand_string: sysctl("machdep.cpu.brand_string"),
            hw_logicalcpu: sysctl("hw.logicalcpu"),
            hw_memsize: sysctl("hw.memsize"),
        }
    }

    /// The host these outputs identify. Each field is its output's first
    /// line, trimmed, or for a count that line read as a number; it is
    /// absent when the output is, or when that line is empty or not a
    /// number.
    #[must_use]
    pub fn host(&self) -> Host {
        let line = |output: Option<&str>| output.and_then(first_line);
        let number = |output| line(output).and_then(|line| line.parse().ok());
        Host {
            operating_system: line(self.product_name.as_deref()),
            operating_system_version: line(self.product_version.as_deref()),
            kernel_release: line(self.uname_release.as_deref()),
            machine_model: line(self.hw_model.as_deref()),
            processor: line(self.cpu_brand_string.as_deref()),
            logical_cores: number(self.hw_logicalcpu.as_deref()),
            memory_bytes: number(self.hw_memsize.as_deref()),
        }
    }
}

/// What a Linux host's files and `uname -r` said: each the whole text of a
/// file read as UTF-8, or of a probe that ended with exit 0, `None`
/// otherwise.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LinuxProbes {
    /// `uname -r`.
    pub uname_release: Option<String>,
    /// `/etc/os-release`.
    pub os_release: Option<String>,
    /// `/sys/devices/virtual/dmi/id/product_name`.
    pub dmi_product_name: Option<String>,
    /// `/proc/cpuinfo`.
    pub cpuinfo: Option<String>,
    /// `/proc/meminfo`.
    pub meminfo: Option<String>,
}

impl LinuxProbes {
    fn run() -> Self {
        let read = |path: &str| std::fs::read_to_string(path).ok();
        Self {
            uname_release: probe("uname", &["-r"]),
            os_release: read("/etc/os-release"),
            dmi_product_name: read("/sys/devices/virtual/dmi/id/product_name"),
            cpuinfo: read("/proc/cpuinfo"),
            meminfo: read("/proc/meminfo"),
        }
    }

    /// The host these outputs identify: the system's `NAME` and
    /// `VERSION_ID` in `os-release`; the first line of `uname -r` and of
    /// the DMI product name; the first `model name` and the number of
    /// `processor` entries in `cpuinfo`; and `MemTotal` in `meminfo`. A
    /// field is absent when its output is, or lacks the value, or holds
    /// one that cannot be read.
    #[must_use]
    pub fn host(&self) -> Host {
        let release = self.os_release.as_deref();
        let cpuinfo = self.cpuinfo.as_deref();
        Host {
            operating_system: release.and_then(|text| os_release(text, "NAME")),
            operating_system_version: release.and_then(|text| os_release(text, "VERSION_ID")),
            kernel_release: self.uname_release.as_deref().and_then(first_line),
            machine_model: self.dmi_product_name.as_deref().and_then(first_line),
            processor: cpuinfo.and_then(processor_name),
            logical_cores: cpuinfo.and_then(processors),
            memory_bytes: self.meminfo.as_deref().and_then(memory_total),
        }
    }
}

/// What `program arguments` printed, when it ends normally with exit 0 and
/// prints UTF-8.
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
        .then(|| {
            std::str::from_utf8(capture.stdout())
                .ok()
                .map(str::to_owned)
        })
        .flatten()
}

/// Whether a bounded command ran to its end with exit status 0.
pub(crate) fn exited_zero(capture: &Capture) -> bool {
    capture.stop() == Stop::Completed && capture.exit().is_some_and(|exit| exit.code == Some(0))
}

/// The first line of `text`, trimmed, when it is not empty.
fn first_line(text: &str) -> Option<String> {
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

//! The identity of the host a run measured on.
//!
//! Each field is read through `std` or a short, bounded child process
//! (`sw_vers`, `sysctl -n` and `uname` on macOS; `/proc`, `/sys`,
//! `/etc/os-release` and `uname` on Linux) and is `None` when it cannot be
//! read. A cancellation, or a probe whose process cannot be reaped, ends
//! the reading with an [`Error`] instead. No field is guessed, and no
//! unsafe call is made. The child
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
use std::fmt;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use serde::Serialize;
use zetesis_validation::process::{self, Capture, Invocation, StartError, Stop};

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
    /// ([`MacosProbes`] or [`LinuxProbes`]), looked up on [`SYSTEM_PATH`],
    /// and read what they say. Cancellation stops a probe that runs and
    /// starts no other.
    ///
    /// Costs a few short child processes on macOS, and one with a few
    /// small file reads on Linux; on any other system every field is
    /// absent.
    ///
    /// # Errors
    /// [`Error::Cancelled`] once `cancelled` is set, and
    /// [`Error::Unreaped`] for a probe whose process could not be reaped.
    pub fn read(cancelled: &AtomicBool) -> Result<Self, Error> {
        Self::probed(OsStr::new(SYSTEM_PATH), cancelled)
    }

    /// [`Host::read`], its probes looked up on `search_path`.
    ///
    /// # Errors
    /// As [`Host::read`].
    pub fn probed(search_path: &OsStr, cancelled: &AtomicBool) -> Result<Self, Error> {
        let prober = Prober {
            search_path,
            cancelled,
        };
        Ok(match std::env::consts::OS {
            "macos" => MacosProbes::run(&prober)?.host(),
            "linux" => LinuxProbes::run(&prober)?.host(),
            _ => Self::default(),
        })
    }
}

/// Why the host's identity could not be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// The run was cancelled; no further probe was started.
    Cancelled,
    /// A probe could not be reaped within its cleanup interval and one
    /// more; its process was given up, still running.
    Unreaped {
        /// The probe's program.
        program: String,
        /// The process id of the probe left unreaped.
        child: u32,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Cancelled => formatter.write_str("cancelled while the host was read"),
            Self::Unreaped { program, child } => write!(
                formatter,
                "the host probe {program}: its process {child} could not be reaped"
            ),
        }
    }
}

impl std::error::Error for Error {}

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
    /// Run each probe in turn; the first error stops the others.
    fn run(prober: &Prober<'_>) -> Result<Self, Error> {
        let sysctl = |name: &str| prober.output("sysctl", &["-n", name]);
        Ok(Self {
            uname_release: prober.output("uname", &["-r"])?,
            product_name: prober.output("sw_vers", &["-productName"])?,
            product_version: prober.output("sw_vers", &["-productVersion"])?,
            hw_model: sysctl("hw.model")?,
            cpu_brand_string: sysctl("machdep.cpu.brand_string")?,
            hw_logicalcpu: sysctl("hw.logicalcpu")?,
            hw_memsize: sysctl("hw.memsize")?,
        })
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
    /// Run the probe, then read the files.
    fn run(prober: &Prober<'_>) -> Result<Self, Error> {
        let read = |path: &str| std::fs::read_to_string(path).ok();
        Ok(Self {
            uname_release: prober.output("uname", &["-r"])?,
            os_release: read("/etc/os-release"),
            dmi_product_name: read("/sys/devices/virtual/dmi/id/product_name"),
            cpuinfo: read("/proc/cpuinfo"),
            meminfo: read("/proc/meminfo"),
        })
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

/// Where the probes are looked up, and the run's cancellation.
struct Prober<'run> {
    search_path: &'run OsStr,
    cancelled: &'run AtomicBool,
}

impl Prober<'_> {
    /// What `program arguments` printed, when it is found, ends normally
    /// with exit 0 and prints UTF-8; `None` otherwise.
    ///
    /// # Errors
    /// [`Error::Cancelled`] when the run is cancelled before or while it
    /// runs, and [`Error::Unreaped`] when its process could not be reaped.
    fn output(&self, program: &str, arguments: &[&str]) -> Result<Option<String>, Error> {
        let Ok(executable) =
            process::resolve_executable(Path::new(program), Some(self.search_path))
        else {
            return Ok(None);
        };
        let arguments: Vec<_> = arguments.iter().map(Into::into).collect();
        let invocation = Invocation {
            executable: &executable,
            arguments: &arguments,
            directory: Path::new("/"),
        };
        let outcome =
            match process::invoke_with_cancellation(invocation, PROBE_LIMITS, self.cancelled) {
                Ok(outcome) => outcome,
                Err(StartError::Cancelled) => return Err(Error::Cancelled),
                Err(_) => return Ok(None),
            };
        let (capture, pending) = outcome.into_parts();
        if let Some(child) =
            pending.and_then(|child| child.retry(PROBE_LIMITS.cleanup_timeout).pending)
        {
            return Err(Error::Unreaped {
                program: program.to_owned(),
                child: child.abandon(),
            });
        }
        if capture.stop() == Stop::Cancelled {
            return Err(Error::Cancelled);
        }
        Ok(exited_zero(&capture)
            .then(|| {
                std::str::from_utf8(capture.stdout())
                    .ok()
                    .map(str::to_owned)
            })
            .flatten())
    }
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

/// The value of `key` in an `os-release` file, read as the shell word
/// os-release(5) writes; absent when it is empty or not such a word.
fn os_release(text: &str, key: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let value = line.strip_prefix(key)?.strip_prefix('=')?;
        shell_word(value.trim()).filter(|value| !value.is_empty())
    })
}

/// The text of one shell word, as os-release(5) admits it: between single
/// quotes, as written; between double quotes, with the backslash taken off
/// before `$`, `"`, `\` and `` ` ``; bare, with the backslash taken off
/// before any character. A word that opens a quote it does not close is
/// none.
fn shell_word(written: &str) -> Option<String> {
    let between = |quote| written.strip_prefix(quote)?.strip_suffix(quote);
    if let Some(text) = between('\'') {
        Some(text.to_owned())
    } else if let Some(text) = between('"') {
        Some(unescaped(text, |next| {
            matches!(next, '$' | '"' | '\\' | '`')
        }))
    } else if written.starts_with(['\'', '"']) {
        None
    } else {
        Some(unescaped(written, |_| true))
    }
}

/// `text` with the backslash taken off before each character `escaped`
/// admits.
fn unescaped(text: &str, escaped: impl Fn(char) -> bool) -> String {
    let mut decoded = String::with_capacity(text.len());
    let mut characters = text.chars().peekable();
    while let Some(character) = characters.next() {
        match characters.peek() {
            Some(&next) if character == '\\' && escaped(next) => {
                decoded.push(next);
                characters.next();
            }
            _ => decoded.push(character),
        }
    }
    decoded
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

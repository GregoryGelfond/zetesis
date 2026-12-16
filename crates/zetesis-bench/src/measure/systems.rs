//! Each system's executable, resolved and sealed once, and its version
//! checked, before a run measures anything.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use zetesis_validation::process::{self, Capture, Invocation, PendingChild, StartError, Stop};
use zetesis_validation::selected::{self, FileSeal, MAX_EXECUTABLE_BYTES};

use super::Error;
use crate::config::{Configuration, System, VersionCheck};
use crate::host::exited_zero;
use crate::report::VersionRecord;

/// Bounds of a version command: it answers at once, in a few lines.
const VERSION_LIMITS: process::Limits = process::Limits {
    timeout: Duration::from_secs(10),
    max_output_bytes: 64 * 1024,
    cleanup_timeout: Duration::from_secs(1),
};

/// Whether a version line reports `expected`: one of its words, split at
/// white space, is `expected` exactly. `clingo version 5.8.3` reports
/// `5.8.3`, and so does `zetesis 5.8.3`; `5.8.30` does not.
#[must_use]
pub fn reports_version(line: &str, expected: &str) -> bool {
    line.split_whitespace().any(|word| word == expected)
}

/// What a run establishes about a system before it measures anything.
pub(super) struct Launched {
    /// The executable its command resolved to, sealed: a regular file of
    /// at most [`MAX_EXECUTABLE_BYTES`], whose paths are UTF-8.
    pub(super) executable: FileSeal,
    /// What its version command printed, when the run file asks for one.
    pub(super) version: Option<VersionRecord>,
}

/// What a run establishes about each system of `configuration`, in its
/// order. Cancellation stops a version command that runs and starts no
/// other.
pub(super) fn identify(
    configuration: &Configuration,
    search_path: Option<&OsStr>,
    cancelled: &AtomicBool,
) -> Result<Vec<Launched>, Error> {
    configuration
        .systems()
        .iter()
        .map(|system| identity(system, search_path, cancelled))
        .collect()
}

fn identity(
    system: &System,
    search_path: Option<&OsStr>,
    cancelled: &AtomicBool,
) -> Result<Launched, Error> {
    let path = resolve(system, system.command().executable(), search_path)?;
    let executable = seal(system, &path)?;
    let version = system
        .version()
        .map(|check| version(system, check, &executable, search_path, cancelled))
        .transpose()?;
    Ok(Launched {
        executable,
        version,
    })
}

/// The executable of `system` at `path`, sealed.
fn seal(system: &System, path: &Path) -> Result<FileSeal, Error> {
    selected::seal(path, MAX_EXECUTABLE_BYTES).map_err(|error| Error::Executable {
        system: system.name().to_owned(),
        error,
    })
}

/// Refuse a version command of `system` whose executable at `path` is not
/// the file `sealed` seals, as sealed: it would report another executable's
/// version.
fn sealed_executable(system: &System, path: &Path, sealed: &FileSeal) -> Result<(), Error> {
    let version = seal(system, path)?;
    if version.canonical() == sealed.canonical() && version.sha256() == sealed.sha256() {
        Ok(())
    } else {
        Err(Error::VersionExecutable {
            system: system.name().to_owned(),
            version: version.canonical().to_owned(),
            sealed: sealed.canonical().to_owned(),
        })
    }
}

fn resolve(
    system: &System,
    executable: &str,
    search_path: Option<&OsStr>,
) -> Result<PathBuf, Error> {
    process::resolve_executable(Path::new(executable), search_path).map_err(|source| {
        Error::Executable {
            system: system.name().to_owned(),
            error: selected::Error::Io {
                path: PathBuf::from(executable),
                source,
            },
        }
    })
}

/// Run a version command of the executable `sealed` and check the first
/// line it prints.
fn version(
    system: &System,
    check: &VersionCheck,
    sealed: &FileSeal,
    search_path: Option<&OsStr>,
    cancelled: &AtomicBool,
) -> Result<VersionRecord, Error> {
    let capture = version_output(system, check, sealed, search_path, cancelled)?;
    let reported = std::str::from_utf8(capture.stdout())
        .ok()
        .and_then(|text| text.lines().next())
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .ok_or_else(|| refused(system, "the command printed no line".to_owned()))?
        .to_owned();
    if let Some(expected) = check.expected()
        && !reports_version(&reported, expected)
    {
        return Err(Error::VersionMismatch {
            system: system.name().to_owned(),
            expected: expected.to_owned(),
            reported,
        });
    }
    Ok(VersionRecord {
        command: check.command().to_vec(),
        reported,
        expected: check.expected().map(str::to_owned),
    })
}

/// A version check of `system` refused for `detail`.
fn refused(system: &System, detail: String) -> Error {
    Error::Version {
        system: system.name().to_owned(),
        detail,
    }
}

/// What a system's version command printed, run in a private directory,
/// when its executable is the one `sealed` seals, it ended with exit status
/// 0 and its process was reaped. A cancelled run does not start it, and
/// stops it when it runs.
fn version_output(
    system: &System,
    check: &VersionCheck,
    sealed: &FileSeal,
    search_path: Option<&OsStr>,
    cancelled: &AtomicBool,
) -> Result<Capture, Error> {
    let refuse = |detail: String| refused(system, detail);
    let (executable, arguments) = check
        .command()
        .split_first()
        .expect("a version command is never empty: the configuration checks it");
    let executable = resolve(system, executable, search_path)?;
    sealed_executable(system, &executable, sealed)?;
    let arguments: Vec<OsString> = arguments.iter().map(OsString::from).collect();
    let directory = super::workspace::private().map_err(|error| refuse(error.to_string()))?;
    let invocation = Invocation {
        executable: &executable,
        arguments: &arguments,
        directory: directory.path(),
    };
    let (capture, pending) =
        process::invoke_with_cancellation(invocation, VERSION_LIMITS, cancelled)
            .map_err(|error| match error {
                StartError::Cancelled => Error::Cancelled,
                error => refuse(error.to_string()),
            })?
            .into_parts();
    settled(system, capture, pending)
}

/// The capture of `system`'s version command, its process given one more
/// cleanup interval when it was left `pending`, when it ended with exit
/// status 0.
///
/// # Errors
/// A refusal for a process that could not be reaped or did not end with
/// exit status 0, and [`Error::Cancelled`] for one the run's cancellation
/// stopped.
fn settled(
    system: &System,
    capture: Capture,
    pending: Option<PendingChild>,
) -> Result<Capture, Error> {
    if let Some(child) =
        pending.and_then(|child| child.retry(VERSION_LIMITS.cleanup_timeout).pending)
    {
        return Err(refused(
            system,
            format!("its process {} could not be reaped", child.abandon()),
        ));
    }
    if capture.stop() == Stop::Cancelled {
        return Err(Error::Cancelled);
    }
    if !exited_zero(&capture) {
        return Err(refused(
            system,
            "the command did not end with exit status 0".to_owned(),
        ));
    }
    Ok(capture)
}

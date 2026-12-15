//! Each system's executable, resolved and sealed once, and its version
//! checked, before a run measures anything.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::time::Duration;

use zetesis_validation::process::{self, Invocation, Stop};

use super::{Error, file_sha256};
use crate::config::{Configuration, System, VersionCheck};
use crate::report::{Executable, SystemIdentity, VersionRecord};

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

/// The identity of every system of `configuration`, in its order.
pub(super) fn identify(
    configuration: &Configuration,
    search_path: Option<&OsStr>,
) -> Result<Vec<SystemIdentity>, Error> {
    configuration
        .systems()
        .iter()
        .map(|system| identity(system, search_path))
        .collect()
}

fn identity(system: &System, search_path: Option<&OsStr>) -> Result<SystemIdentity, Error> {
    let path = resolve(system, system.command().executable(), search_path)?;
    let sha256 = file_sha256(&path).map_err(|error| Error::Executable {
        system: system.name().to_owned(),
        error,
    })?;
    let version = system
        .version()
        .map(|check| version(system, check, search_path))
        .transpose()?;
    Ok(SystemIdentity {
        name: system.name().to_owned(),
        command: system.command().words().to_vec(),
        reads: system.reads(),
        executable: Executable { path, sha256 },
        version,
    })
}

fn resolve(
    system: &System,
    executable: &str,
    search_path: Option<&OsStr>,
) -> Result<PathBuf, Error> {
    process::resolve_executable(Path::new(executable), search_path).map_err(|error| {
        Error::Executable {
            system: system.name().to_owned(),
            error,
        }
    })
}

/// Run a version command and check the line it reports.
fn version(
    system: &System,
    check: &VersionCheck,
    search_path: Option<&OsStr>,
) -> Result<VersionRecord, Error> {
    let refused = |detail: String| Error::Version {
        system: system.name().to_owned(),
        detail,
    };
    let (executable, arguments) = check
        .command()
        .split_first()
        .expect("a version command is never empty: the configuration checks it");
    let executable = resolve(system, executable, search_path)?;
    let arguments: Vec<OsString> = arguments.iter().map(OsString::from).collect();
    let directory = tempfile::tempdir().map_err(|error| refused(error.to_string()))?;
    let invocation = Invocation {
        executable: &executable,
        arguments: &arguments,
        directory: directory.path(),
    };
    let (capture, pending) = process::invoke(invocation, VERSION_LIMITS)
        .map_err(|error| refused(error.to_string()))?
        .into_parts();
    if let Some(child) =
        pending.and_then(|child| child.retry(VERSION_LIMITS.cleanup_timeout).pending)
    {
        return Err(refused(format!(
            "its process {} could not be reaped",
            child.abandon()
        )));
    }
    let ended = capture.stop() == Stop::Completed
        && capture.exit().is_some_and(|exit| exit.code == Some(0));
    if !ended {
        return Err(refused(
            "the command did not end with exit status 0".to_owned(),
        ));
    }
    let reported = std::str::from_utf8(capture.stdout())
        .ok()
        .and_then(|text| text.lines().next())
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .ok_or_else(|| refused("the command printed no line".to_owned()))?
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

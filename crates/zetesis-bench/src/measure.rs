//! The run: every process of a run file, measured and read, into one
//! [`Report`] (`docs/0.10.0/bench.md`, sections 3, 4 and 6).
//!
//! [`measure`] loads the run file's batch, resolves each system's executable
//! once and seals it by its SHA-256, runs each version command and refuses
//! the run, before any process is measured, when a system does not report
//! the version the file expects. It then runs the processes of its [`Plan`]
//! one at a time. For each, the case's closure (the program and every file it
//! includes, relative paths kept) is written into a fresh private directory,
//! and the system's command runs there with `{program}` replaced by the
//! program's relative path, under the batch profile's deadline and the run
//! file's capture allowance. The child is reaped before its output is read,
//! so reading is outside the measured time.
//!
//! Cancellation (the caller's flag, which SIGINT and SIGTERM set in the
//! command line tool) stops the process in flight and starts no other; the
//! report still holds every process run and says the run was cancelled.

mod plan;
mod systems;
mod workspace;

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fmt;
use std::io;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use sha2::{Digest as _, Sha256};
use zetesis_validation::examples::{self, Case, Corpus, Source};
use zetesis_validation::process::{self, Capture, Invocation, PendingChild, StartError};

use crate::config::Configuration;
use crate::host::Host;
use crate::reader::{self, Ending, ReadLimits};
use crate::report::{
    BatchIdentity, CaseIdentity, FileIdentity, Identities, Limits, Observation, Output, PeakMemory,
    Report, RunStatus, StopReason, SystemIdentity, Tool, Verdict,
};

pub use plan::{Plan, Planned};
pub use systems::reports_version;

/// The interval given to a stopped child's process group to end and be
/// reaped, the process layer's default.
const CLEANUP_TIMEOUT: Duration = Duration::from_secs(1);

/// What a run takes from its environment beside the run file.
#[derive(Clone, Debug)]
pub struct Environment {
    /// The repository root the batch is read under.
    pub root: std::path::PathBuf,
    /// Where a command's bare executable name is looked up, as `PATH`.
    pub search_path: Option<OsString>,
    /// The tool that runs.
    pub tool: Tool,
    /// The host it runs on.
    pub host: Host,
}

/// A run that could not be made. A run that was made, whatever its
/// processes did, is a [`Report`].
#[derive(Debug)]
pub enum Error {
    /// The batch could not be loaded.
    Corpus(examples::Error),
    /// A system's executable could not be resolved or read.
    Executable {
        /// The system.
        system: String,
        /// The error.
        error: io::Error,
    },
    /// A system's version command did not report a version.
    Version {
        /// The system.
        system: String,
        /// What went wrong.
        detail: String,
    },
    /// A system reported another version than the run file expects.
    VersionMismatch {
        /// The system.
        system: String,
        /// The version the run file expects.
        expected: String,
        /// The line the system reported.
        reported: String,
    },
    /// The run's number of processes, `(warmups + rounds) × cases ×
    /// systems`, is not a `usize`.
    TooManyProcesses,
    /// A case's private directory could not be written.
    Workspace(io::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Corpus(error) => write!(formatter, "the batch: {error}"),
            Self::Executable { system, error } => {
                write!(formatter, "system {system}: its executable: {error}")
            }
            Self::Version { system, detail } => {
                write!(formatter, "system {system}: its version: {detail}")
            }
            Self::VersionMismatch {
                system,
                expected,
                reported,
            } => write!(
                formatter,
                "system {system}: expected version {expected}, reported {reported:?}"
            ),
            Self::TooManyProcesses => formatter
                .write_str("(warmups + rounds) × cases × systems processes are too many to count"),
            Self::Workspace(error) => write!(formatter, "a case's private directory: {error}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Corpus(error) => Some(error),
            Self::Executable { error, .. } | Self::Workspace(error) => Some(error),
            Self::Version { .. } | Self::VersionMismatch { .. } | Self::TooManyProcesses => None,
        }
    }
}

/// Run `configuration` and return its report.
///
/// The cost is the plan's processes, each up to the batch profile's
/// deadline, plus one version command for each system that asks for one.
/// Captured output, up to the capture allowance, is held until its process
/// is read.
///
/// # Errors
/// Refuses, before any process is measured, a batch that cannot be loaded,
/// a plan whose number of processes cannot be counted, an executable that
/// cannot be resolved or read, and a version check that fails. Fails during
/// the run only when a case's private directory cannot be written.
pub fn measure(
    configuration: &Configuration,
    environment: Environment,
    cancelled: &AtomicBool,
) -> Result<Report, Error> {
    let corpus = examples::load_sources(
        &environment.root,
        configuration.batch(),
        examples::Limits::default(),
    )
    .map_err(Error::Corpus)?;
    let plan = Plan::new(
        configuration.warmups(),
        configuration.rounds(),
        corpus.cases().len(),
        configuration.systems().len(),
    )
    .ok_or(Error::TooManyProcesses)?;
    let planned_processes = plan.len();
    let systems = systems::identify(configuration, environment.search_path.as_deref())?;
    let limits = Limits {
        deadline_seconds: corpus.profile().deadline_seconds,
        answer_bytes: corpus.profile().answer_bytes,
        capture_bytes: configuration.capture_bytes(),
    };
    let run = Run {
        configuration,
        corpus: &corpus,
        systems: &systems,
        sources: corpus
            .files()
            .iter()
            .map(|source| (source.path(), source))
            .collect(),
        limits,
        cancelled,
    };
    let (status, observations) = run.all(plan)?;
    let identities = Identities {
        tool: environment.tool,
        host: environment.host,
        configuration: configuration.file().clone(),
        batch: BatchIdentity {
            name: corpus.batch().to_owned(),
            sha256: corpus.batch_sha256().to_owned(),
            index_sha256: corpus.index_sha256().to_owned(),
        },
        limits,
        rounds: configuration.rounds().get(),
        warmups: configuration.warmups(),
        reference: configuration
            .reference()
            .map(|system| system.name().to_owned()),
        cases: corpus
            .cases()
            .iter()
            .map(|case| case_identity(&corpus, case))
            .collect(),
        systems,
    };
    Ok(Report::new(
        identities,
        status,
        planned_processes,
        observations,
    ))
}

/// The tool that runs: this executable, sealed by its SHA-256.
///
/// # Errors
/// The error of finding or reading the running executable.
pub fn tool() -> io::Result<Tool> {
    let executable = std::env::current_exe()?;
    Ok(Tool {
        name: env!("CARGO_PKG_NAME").to_owned(),
        version: env!("CARGO_PKG_VERSION").to_owned(),
        sha256: file_sha256(&executable)?,
        executable,
    })
}

/// SHA-256 of a file's bytes, read in a stream.
fn file_sha256(path: &Path) -> io::Result<String> {
    let mut hasher = Sha256::new();
    io::copy(&mut std::fs::File::open(path)?, &mut hasher)?;
    Ok(format!("{:x}", hasher.finalize()))
}

fn case_identity(corpus: &Corpus<()>, case: &Case<()>) -> CaseIdentity {
    let files = case
        .transitive_source_paths()
        .iter()
        .filter_map(|path| corpus.files().iter().find(|file| file.path() == path))
        .map(|file| FileIdentity {
            path: file.path().to_owned(),
            sha256: file.source_sha256().to_owned(),
        })
        .collect();
    CaseIdentity {
        id: case.id().to_owned(),
        program: case.path().to_owned(),
        files,
    }
}

/// A run in progress: what every process needs.
struct Run<'run> {
    configuration: &'run Configuration,
    corpus: &'run Corpus<()>,
    systems: &'run [SystemIdentity],
    sources: BTreeMap<&'run str, &'run Source>,
    limits: Limits,
    cancelled: &'run AtomicBool,
}

/// What one process left behind.
enum Ran {
    /// It ran, and its child was reaped.
    Observed(Observation),
    /// It ran, and its child could not be reaped.
    Unreaped(Observation, PendingChild),
    /// The run was cancelled before it started.
    NotStarted,
}

impl Run<'_> {
    /// Run `plan`'s processes in order; the observations grow as they run.
    fn all(&self, plan: Plan) -> Result<(RunStatus, Vec<Observation>), Error> {
        let mut observations = Vec::new();
        for process in plan {
            if self.cancelled.load(Ordering::Relaxed) {
                return Ok((RunStatus::Cancelled, observations));
            }
            match self.one(process)? {
                Ran::Observed(observation) => observations.push(observation),
                Ran::Unreaped(observation, child) => {
                    observations.push(observation);
                    return Ok((settle(child), observations));
                }
                Ran::NotStarted => return Ok((RunStatus::Cancelled, observations)),
            }
        }
        let status = if self.cancelled.load(Ordering::Relaxed) {
            RunStatus::Cancelled
        } else {
            RunStatus::Complete
        };
        Ok((status, observations))
    }

    fn one(&self, process: Planned) -> Result<Ran, Error> {
        let case = &self.corpus.cases()[process.case];
        let system = &self.configuration.systems()[process.system];
        let directory = workspace::write(case, &self.sources).map_err(Error::Workspace)?;
        let arguments = system.command().arguments(case.path());
        let invocation = Invocation {
            executable: &self.systems[process.system].executable.path,
            arguments: &arguments,
            directory: directory.path(),
        };
        let limits = process::Limits {
            timeout: Duration::from_secs(self.limits.deadline_seconds),
            max_output_bytes: self.limits.capture_bytes,
            cleanup_timeout: CLEANUP_TIMEOUT,
        };
        let observe = |wall, exit, stop, output, verdict| Observation {
            case: case.id().to_owned(),
            system: system.name().to_owned(),
            round: process.round,
            role: process.role,
            wall,
            peak_memory: PeakMemory::NotMeasured,
            exit,
            stop,
            output,
            verdict,
        };
        let outcome = match process::invoke_with_cancellation(invocation, limits, self.cancelled) {
            Ok(outcome) => outcome,
            Err(StartError::Cancelled) => return Ok(Ran::NotStarted),
            Err(error) => {
                let reason = StopReason::FailedStart {
                    detail: error.to_string(),
                };
                let verdict = Verdict::Stopped { reason };
                return Ok(Ran::Observed(observe(
                    Duration::ZERO,
                    None,
                    None,
                    seal(b""),
                    verdict,
                )));
            }
        };
        let (capture, pending) = outcome.into_parts();
        let verdict = self.read(system.reads(), &capture);
        let observation = observe(
            capture.elapsed(),
            capture.exit(),
            Some(capture.stop()),
            seal(capture.stdout()),
            verdict,
        );
        Ok(
            match pending.and_then(|child| child.retry(CLEANUP_TIMEOUT).pending) {
                None => Ran::Observed(observation),
                Some(child) => Ran::Unreaped(observation, child),
            },
        )
    }

    fn read(&self, reads: crate::config::Reads, capture: &Capture) -> Verdict {
        let failure = capture.failure().map(ToString::to_string);
        let ending = Ending {
            stop: capture.stop(),
            exit: capture.exit(),
            failure: failure.as_deref(),
            stdout: capture.stdout(),
        };
        let limits = ReadLimits {
            capture_bytes: self.limits.capture_bytes,
            answer_bytes: self.limits.answer_bytes,
        };
        reader::verdict(reads, &ending, limits)
    }
}

/// The status of a run whose child could not be reaped; ownership of the
/// child is given up, and its id is recorded.
fn settle(child: PendingChild) -> RunStatus {
    RunStatus::ChildNotReaped {
        child: child.abandon(),
    }
}

fn seal(stdout: &[u8]) -> Output {
    Output {
        bytes: stdout.len(),
        sha256: format!("{:x}", Sha256::digest(stdout)),
    }
}

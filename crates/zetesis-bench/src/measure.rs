//! The run: every process of a run file, measured and read, into one
//! [`Report`] (`docs/0.10.0/bench.md`, sections 3, 4 and 6).
//!
//! [`measure`] loads the run file's batch, resolves each system's executable
//! once and seals it by its SHA-256, runs each version command and refuses
//! the run, before any process is measured, when a version command does not
//! run the sealed executable or a system does not report the version the
//! file expects. It then runs the processes of its [`Plan`]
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
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use sha2::{Digest as _, Sha256};
use zetesis_validation::examples::{self, Case, Corpus, Source};
use zetesis_validation::process::{self, Capture, Exit, Invocation, PendingChild, StartError};
use zetesis_validation::selected::{self, FileSeal, MAX_EXECUTABLE_BYTES};

use crate::config::{Configuration, Reads};
use crate::host::Host;
use crate::reader::{self, Ending, ReadLimits};
use crate::report::{
    self, BatchIdentity, CaseIdentity, FileIdentity, Identities, Limits, Observation, Output,
    PeakMemory, Report, RunStatus, Sealed, Solver, StopReason, SystemIdentity, Tool, Verdict,
};
use systems::Launched;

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
    /// A system's executable could not be resolved or sealed: it is not
    /// found, not a regular file, longer than [`MAX_EXECUTABLE_BYTES`], or
    /// its path is not UTF-8, which the report could not record.
    Executable {
        /// The system.
        system: String,
        /// The error.
        error: selected::Error,
    },
    /// The tool's own executable could not be found or sealed.
    Tool(selected::Error),
    /// A system's version command did not report a version.
    Version {
        /// The system.
        system: String,
        /// What went wrong.
        detail: String,
    },
    /// A system's version command resolved to another file than the
    /// executable its command resolved to and sealed, or to that file
    /// changed since it was sealed: what it reports is not that
    /// executable's version.
    VersionExecutable {
        /// The system.
        system: String,
        /// The canonical path of the version command's executable.
        version: PathBuf,
        /// The canonical path of the sealed executable.
        sealed: PathBuf,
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
    /// The run was cancelled before its first process: while the host was
    /// read, while a version command ran or before one started; nothing
    /// was measured.
    Cancelled,
    /// A case's private directory could not be written.
    Workspace(io::Error),
    /// The run's observations do not fit its status and plan: a fault of
    /// this tool, not of the systems it measured.
    Report(report::Mismatch),
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Corpus(error) => write!(formatter, "the batch: {error}"),
            Self::Executable { system, error } => {
                write!(formatter, "system {system}: its executable: {error}")
            }
            Self::Tool(error) => write!(formatter, "the tool's executable: {error}"),
            Self::Version { system, detail } => {
                write!(formatter, "system {system}: its version: {detail}")
            }
            Self::VersionExecutable {
                system,
                version,
                sealed,
            } => write!(
                formatter,
                "system {system}: its version command runs {}, not the executable sealed as {}",
                version.display(),
                sealed.display()
            ),
            Self::VersionMismatch {
                system,
                expected,
                reported,
            } => write!(
                formatter,
                "system {system}: expected version {expected}, reported {reported:?}"
            ),
            Self::Cancelled => formatter.write_str("cancelled before the first process"),
            Self::TooManyProcesses => formatter
                .write_str("(warmups + rounds) × cases × systems processes are too many to count"),
            Self::Workspace(error) => write!(formatter, "a case's private directory: {error}"),
            Self::Report(error) => write!(formatter, "the run's report: {error}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Corpus(error) => Some(error),
            Self::Executable { error, .. } | Self::Tool(error) => Some(error),
            Self::Workspace(error) => Some(error),
            Self::Report(error) => Some(error),
            Self::Version { .. }
            | Self::VersionExecutable { .. }
            | Self::VersionMismatch { .. }
            | Self::TooManyProcesses
            | Self::Cancelled => None,
        }
    }
}

/// Run `configuration` and return its report.
///
/// The cost is the plan's processes, each up to the batch profile's
/// deadline, plus one version command for each system that asks for one,
/// whose executable is read and hashed once more. Captured output, up to
/// the capture allowance, is held until its process is read.
///
/// # Errors
/// Refuses, before any process is measured, a batch that cannot be loaded,
/// a plan whose number of processes cannot be counted, an executable that
/// cannot be resolved or sealed, a version check that fails, and a run
/// cancelled while its version commands run. Fails during the run only
/// when a case's private directory cannot be written.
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
    let launched = systems::identify(configuration, environment.search_path.as_deref(), cancelled)?;
    let limits = Limits {
        deadline_seconds: corpus.profile().deadline_seconds,
        answer_bytes: corpus.profile().answer_bytes,
        capture_bytes: configuration.capture_bytes(),
    };
    let mut run = Run {
        configuration,
        corpus: &corpus,
        launched: &launched,
        sources: corpus
            .files()
            .iter()
            .map(|source| (source.path(), source))
            .collect(),
        limits,
        cancelled,
        solvers: vec![Vec::new(); launched.len()],
    };
    let (status, observations) = run.all(plan)?;
    let cases = corpus
        .cases()
        .iter()
        .map(|case| case_identity(&run.sources, case))
        .collect();
    let named = run.solvers;
    let systems = configuration
        .systems()
        .iter()
        .zip(launched)
        .zip(named)
        .map(|((system, launched), named)| SystemIdentity {
            name: system.name().to_owned(),
            command: system.command().words().to_vec(),
            reads: system.reads(),
            executable: closing(launched.executable),
            solvers: named.into_iter().map(closing).collect(),
            version: launched.version,
        })
        .collect();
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
        cases,
        systems,
    };
    Report::new(identities, status, planned_processes, observations).map_err(Error::Report)
}

/// The tool that runs: this executable, sealed as a system's is.
///
/// # Errors
/// [`Error::Tool`] when the running executable cannot be found or sealed.
pub fn tool() -> Result<Tool, Error> {
    let name = env!("CARGO_PKG_NAME");
    let executable = std::env::current_exe().map_err(|source| {
        Error::Tool(selected::Error::Io {
            path: PathBuf::from(name),
            source,
        })
    })?;
    Ok(Tool {
        name: name.to_owned(),
        version: env!("CARGO_PKG_VERSION").to_owned(),
        executable: selected::seal(&executable, MAX_EXECUTABLE_BYTES).map_err(Error::Tool)?,
    })
}

/// `seal`, and its file sealed again now, as the run ends.
fn closing(seal: FileSeal) -> Sealed {
    Sealed {
        after: selected::recheck(&seal),
        seal,
    }
}

/// The identity of `case`: its program and each file it reads, as
/// `sources` holds them by path.
fn case_identity(sources: &BTreeMap<&str, &Source>, case: &Case<()>) -> CaseIdentity {
    let files = case
        .transitive_source_paths()
        .iter()
        .filter_map(|path| sources.get(path.as_str()))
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
    launched: &'run [Launched],
    sources: BTreeMap<&'run str, &'run Source>,
    limits: Limits,
    cancelled: &'run AtomicBool,
    /// For each system, the other executables its outputs named as the
    /// ones that solved, each sealed when first named.
    solvers: Vec<Vec<FileSeal>>,
}

/// A process's child once its cleanup is settled: its exit when it was
/// reaped, each cleanup failure in order, and the child still owned when
/// one more cleanup interval did not reap it either.
struct Settled {
    exit: Option<Exit>,
    cleanup_failures: Vec<String>,
    pending: Option<PendingChild>,
}

impl Settled {
    /// A process that could not be started: there is no child.
    const fn unstarted() -> Self {
        Self {
            exit: None,
            cleanup_failures: Vec::new(),
            pending: None,
        }
    }

    /// The child that `capture` left `pending`, given one more cleanup
    /// interval, which the process layer leaves to its caller.
    fn after(capture: &Capture, pending: Option<PendingChild>) -> Self {
        let mut cleanup_failures: Vec<String> = capture
            .cleanup_failure()
            .map(ToString::to_string)
            .into_iter()
            .collect();
        let Some(child) = pending else {
            return Self {
                exit: capture.exit(),
                cleanup_failures,
                pending: None,
            };
        };
        let cleanup = child.retry(CLEANUP_TIMEOUT);
        cleanup_failures.extend(cleanup.failure.map(|failure| failure.to_string()));
        Self {
            exit: cleanup.exit.or(capture.exit()),
            cleanup_failures,
            pending: cleanup.pending,
        }
    }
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
    fn all(&mut self, plan: Plan) -> Result<(RunStatus, Vec<Observation>), Error> {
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

    fn one(&mut self, process: Planned) -> Result<Ran, Error> {
        let (corpus, configuration) = (self.corpus, self.configuration);
        let case = &corpus.cases()[process.case];
        let system = &configuration.systems()[process.system];
        let directory = workspace::write(case, &self.sources).map_err(Error::Workspace)?;
        let arguments = system.command().arguments(case.path());
        let invocation = Invocation {
            executable: self.launched[process.system].executable.requested(),
            arguments: &arguments,
            directory: directory.path(),
        };
        let limits = process::Limits {
            timeout: Duration::from_secs(self.limits.deadline_seconds),
            max_output_bytes: self.limits.capture_bytes,
            cleanup_timeout: CLEANUP_TIMEOUT,
        };
        let observe = |wall, settled: Settled, stop, output, solver, verdict| {
            let observation = Observation {
                case: case.id().to_owned(),
                system: system.name().to_owned(),
                round: process.round,
                role: process.role,
                wall,
                peak_memory: PeakMemory::NotMeasured,
                exit: settled.exit,
                cleanup_failures: settled.cleanup_failures,
                stop,
                output,
                solver,
                verdict,
            };
            match settled.pending {
                None => Ran::Observed(observation),
                Some(child) => Ran::Unreaped(observation, child),
            }
        };
        let outcome = match process::invoke_with_cancellation(invocation, limits, self.cancelled) {
            Ok(outcome) => outcome,
            Err(StartError::Cancelled) => return Ok(Ran::NotStarted),
            Err(error) => {
                let reason = StopReason::FailedStart {
                    detail: error.to_string(),
                };
                let verdict = Verdict::Stopped { reason };
                return Ok(observe(
                    Duration::ZERO,
                    Settled::unstarted(),
                    None,
                    seal(b""),
                    Solver::Unknown,
                    verdict,
                ));
            }
        };
        let (capture, pending) = outcome.into_parts();
        let settled = Settled::after(&capture, pending);
        let verdict = self.read(system.reads(), &capture, settled.exit);
        let solver = self.solver(process.system, system.reads(), capture.stdout());
        Ok(observe(
            capture.elapsed(),
            settled,
            Some(capture.stop()),
            seal(capture.stdout()),
            solver,
            verdict,
        ))
    }

    fn read(&self, reads: crate::config::Reads, capture: &Capture, exit: Option<Exit>) -> Verdict {
        let failure = capture.failure().map(ToString::to_string);
        let ending = Ending {
            stop: capture.stop(),
            exit,
            failure: failure.as_deref(),
            stdout: capture.stdout(),
        };
        let limits = ReadLimits {
            capture_bytes: self.limits.capture_bytes,
            answer_bytes: self.limits.answer_bytes,
        };
        reader::verdict(reads, &ending, limits)
    }

    /// The executable a process's output names as the one that solved.
    fn solver(&mut self, system: usize, reads: Reads, stdout: &[u8]) -> Solver {
        let Some(named) = reader::named_executable(reads, stdout) else {
            return Solver::Unknown;
        };
        match self.sealed_solver(system, &named) {
            Ok(canonical) => Solver::Named {
                path: canonical.to_string_lossy().into_owned(),
            },
            Err(error) => Solver::Unsealed {
                path: named.to_string_lossy().into_owned(),
                detail: error.to_string(),
            },
        }
    }

    /// The canonical path of the executable `named`, which is the one
    /// `system` launched or is sealed for it when first named. Every path
    /// sealed is UTF-8, so its text is lossless.
    fn sealed_solver(&mut self, system: usize, named: &Path) -> Result<PathBuf, selected::Error> {
        let canonical = std::fs::canonicalize(named).map_err(|source| selected::Error::Io {
            path: named.to_owned(),
            source,
        })?;
        let launched = self.launched[system].executable.canonical();
        let sealed = &mut self.solvers[system];
        if canonical != launched && !sealed.iter().any(|seal| seal.canonical() == canonical) {
            sealed.push(selected::seal(named, MAX_EXECUTABLE_BYTES)?);
        }
        Ok(canonical)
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

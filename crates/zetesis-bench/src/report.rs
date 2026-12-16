//! The model of a run: every process it ran and the identity of everything
//! it measured (`docs/0.10.0/bench.md`, sections 3 and 6).
//!
//! A [`Report`] holds observations, never figures derived from them: medians,
//! ratios and counts are computed by the views, each by one library function
//! (see [`crate::summary`]), so two views of one report cannot disagree. Raw
//! output is not kept; its byte count and SHA-256 are.
//!
//! The report serializes as one JSON document whose `schema` is
//! [`SCHEMA`] and whose `version` is [`VERSION`].

use std::collections::BTreeSet;
use std::fmt;
use std::time::Duration;

use serde::{Serialize, Serializer};
use zetesis_validation::process::{Exit, Stop};
use zetesis_validation::selected::{Change, FileSeal};

use crate::config::{Reads, RunFile};
use crate::host::Host;

/// The `schema` field of every report.
pub const SCHEMA: &str = "zetesis-bench-report";

/// The `version` field of reports of this form.
pub const VERSION: u32 = 1;

/// Whether the run went through every process it planned.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum RunStatus {
    /// Every planned process was started, or could not be started and is
    /// recorded so; see [`Report::processes_run`].
    Complete,
    /// SIGINT or SIGTERM ended the run; later processes did not run.
    Cancelled,
    /// A process could not be reaped within its cleanup interval and one
    /// more; the run stopped there rather than start another beside it.
    ChildNotReaped {
        /// The process id of the child left unreaped.
        child: u32,
    },
}

/// The executable that produced a report.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Tool {
    /// `zetesis-bench`.
    pub name: String,
    /// The tool's package version.
    pub version: String,
    /// The executable, sealed when the run started.
    pub executable: FileSeal,
}

/// An executable sealed before a run relied on it, and sealed again when
/// the run ended.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Sealed {
    /// Its seal: before the run for the executable a command resolved to,
    /// when an output first named it for one that solved.
    pub seal: FileSeal,
    /// The same file sealed again when the run ended.
    pub after: Change,
}

impl Sealed {
    /// Whether the file is as it was sealed when the run ended.
    #[must_use]
    pub const fn held(&self) -> bool {
        self.after.unchanged()
    }
}

/// What a system's version command printed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct VersionRecord {
    /// The version command, executable first.
    pub command: Vec<String>,
    /// The first line it printed on standard output.
    pub reported: String,
    /// The version the run file expected, when it states one; the run
    /// refuses to start when the reported line does not hold it.
    pub expected: Option<String>,
}

/// A system of the run, the executable its command resolved to and the
/// executables its outputs named as the ones that solved.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SystemIdentity {
    /// The system's name.
    pub name: String,
    /// Its command as the run file writes it.
    pub command: Vec<String>,
    /// How its output is read.
    pub reads: Reads,
    /// The executable its command resolved to: the one launched.
    pub executable: Sealed,
    /// Every other executable its outputs named as the one that solved
    /// (see [`Solver`]), in the order first named.
    pub solvers: Vec<Sealed>,
    /// What its version command printed, when the run file asks for one.
    pub version: Option<VersionRecord>,
}

impl SystemIdentity {
    /// Whether every executable of the system was as sealed when the run
    /// ended. When one was not, the system's measurements are unavailable:
    /// which bytes ran is not known.
    #[must_use]
    pub fn held(&self) -> bool {
        self.executable.held() && self.solvers.iter().all(Sealed::held)
    }
}

/// Why a system's measurements are unavailable: which bytes ran for it is
/// not known.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unavailable {
    /// One of its executables changed during the run
    /// ([`SystemIdentity::held`]).
    Changed,
    /// An output of its named, as the executable that solved, one that
    /// could not be sealed ([`Solver::Unsealed`]).
    Unsealed,
}

/// The executable that solved, as a process's output names it. zetesis's
/// front can hand a solve to a sibling executable, so the one launched need
/// not be the one that solved.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Solver {
    /// The output names none: its reader reads no executable's name, or
    /// the document gives none (zetesis's names it only with `--stats`).
    Unknown,
    /// The executable the output names, by its canonical path: the one
    /// launched, or one of the system's [`SystemIdentity::solvers`].
    Named {
        /// Its canonical path.
        path: String,
    },
    /// The output names an executable that could not be sealed.
    Unsealed {
        /// The path the output gives.
        path: String,
        /// Why it could not be sealed.
        detail: String,
    },
}

/// A file a case reads, with the SHA-256 of its bytes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FileIdentity {
    /// Path relative to the repository root.
    pub path: String,
    /// SHA-256 of its bytes as read.
    pub sha256: String,
}

/// A case of the batch and every file it reads.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CaseIdentity {
    /// The corpus id.
    pub id: String,
    /// The program, relative to the repository root; `{program}` in a
    /// command is this path, relative to the process's private directory.
    pub program: String,
    /// The program and every file it includes, the program first.
    pub files: Vec<FileIdentity>,
}

/// The batch a run measured.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct BatchIdentity {
    /// The batch's name.
    pub name: String,
    /// SHA-256 of the batch file.
    pub sha256: String,
    /// SHA-256 of the corpus index it was read through.
    pub index_sha256: String,
}

/// The limits in force for every process of a run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Limits {
    /// The batch profile's wall-clock deadline of one process, in seconds.
    pub deadline_seconds: u64,
    /// The batch profile's bytes of displays one process may print, each
    /// answer set charged its display's text (see [`crate::reader`]).
    pub answer_bytes: u64,
    /// Raw bytes one process may write, stdout and stderr together.
    pub capture_bytes: usize,
}

/// Whether a process is a warmup or a measured round.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// Run before the measured rounds; enters no median.
    Warmup,
    /// A measured round.
    Measured,
}

/// A process's peak resident memory.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PeakMemory {
    /// This version of the bench does not measure it.
    NotMeasured,
}

/// The standard output of a process, sealed: not kept, but counted and
/// hashed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Output {
    /// Bytes captured on standard output.
    pub bytes: usize,
    /// SHA-256 of those bytes.
    pub sha256: String,
}

/// Why a process gave no answers to read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum StopReason {
    /// The batch profile's deadline, enforced by the bench.
    BenchDeadline,
    /// A deadline the solver reported reaching itself.
    SolverDeadline,
    /// The process wrote more than the capture allowance.
    CaptureAllowance,
    /// The process was ended by this signal.
    Signal {
        /// The POSIX signal number.
        signal: i32,
    },
    /// The process could not be started.
    FailedStart {
        /// The operating system's reason.
        detail: String,
    },
    /// The run was cancelled while the process ran.
    Cancelled,
    /// Capturing the process's output or exit failed.
    CaptureFailure {
        /// The failed operation and its error.
        detail: String,
    },
}

impl StopReason {
    /// A short label of the reason.
    #[must_use]
    pub const fn label(&self) -> &'static str {
        match self {
            Self::BenchDeadline => "deadline",
            Self::SolverDeadline => "solver deadline",
            Self::CaptureAllowance => "capture allowance",
            Self::Signal { .. } => "signal",
            Self::FailedStart { .. } => "failed start",
            Self::Cancelled => "cancelled",
            Self::CaptureFailure { .. } => "capture failure",
        }
    }
}

/// Why a reader refused a document.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DocumentIssue {
    /// The output is not UTF-8.
    Utf8,
    /// The output is not JSON.
    Json,
    /// A value or an atom of the document is malformed, or a name cannot
    /// be spelled as an ASP identifier.
    Value,
    /// The document exceeds a reading limit, or storage for it could not be
    /// reserved.
    Limit,
    /// A required field is absent.
    MissingField,
    /// A field has an unsupported shape.
    MalformedField,
    /// The enumeration or the optimization was not reported complete.
    Incomplete,
    /// The document's status, answers, costs or counts disagree.
    Contradiction,
    /// A count cannot be represented.
    CountOverflow,
}

/// Why a process's output was not read as a family of answer sets.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Unread {
    /// The exit status is not one the reader accepts.
    ExitStatus {
        /// The exit code.
        code: i32,
    },
    /// The exit status contradicts the document.
    ExitContradicts {
        /// The exit code.
        code: i32,
        /// What the document says instead.
        detail: String,
    },
    /// The solver reports that it stopped before its enumeration ended, for
    /// a reason other than its deadline.
    Interrupted {
        /// The solver's code for the reason.
        code: String,
    },
    /// The reader refused the document.
    Document {
        /// The refusal's class.
        issue: DocumentIssue,
        /// The reader's message.
        detail: String,
    },
}

/// Whether the route a zetesis document reports was checked against the
/// command.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Route {
    /// The reader has no route to check: the system is not zetesis.
    NotApplicable,
    /// zetesis's document does not yet print its backend and workers, so
    /// the route was not checked.
    NotVerified,
}

/// A family of answer sets as read: sealed by its canonical SHA-256 and
/// counted.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Family {
    /// SHA-256 of the family's canonical form (see [`crate::reader`]).
    pub sha256: String,
    /// Answer sets printed, each occurrence counted.
    pub answer_sets: u64,
    /// Distinct displays among them.
    pub distinct_displays: u64,
    /// Whether the route was checked.
    pub route: Route,
}

/// What a process's run established, in the order of
/// `docs/0.10.0/bench.md`, section 5: the first that applies.
///
/// Later versions add the contract and pair verdicts as new kinds; the kinds
/// below keep their meaning.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Verdict {
    /// The process gave no answers to read.
    Stopped {
        /// Why.
        reason: StopReason,
    },
    /// The reader refused the output.
    Unread {
        /// Why.
        reason: Unread,
    },
    /// The displays exceed the batch profile's answer bytes: unavailable.
    OverAnswerBytes {
        /// The answer bytes in force.
        answer_bytes: u64,
    },
    /// The family was read and reported complete. Its contract is not
    /// judged in this version.
    Read {
        /// The family.
        family: Family,
    },
    /// The system's output is not read (`reads = "none"`): its time is
    /// unchecked and supports no claim.
    Unchecked,
}

impl Verdict {
    /// A short label of the verdict's kind, and for a stop its reason.
    #[must_use]
    pub const fn label(&self) -> &'static str {
        match self {
            Self::Stopped { reason } => reason.label(),
            Self::Unread { .. } => "unread",
            Self::OverAnswerBytes { .. } => "over answer bytes",
            Self::Read { .. } => "read",
            Self::Unchecked => "unchecked",
        }
    }

    /// Whether the verdict gives the process a time: read, or unchecked.
    #[must_use]
    pub const fn timed(&self) -> bool {
        matches!(self, Self::Read { .. } | Self::Unchecked)
    }
}

/// One process of a run.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Observation {
    /// The case's corpus id.
    pub case: String,
    /// The system's name.
    pub system: String,
    /// The round, counted from 1 within its role.
    pub round: u32,
    /// Warmup or measured.
    pub role: Role,
    /// Wall time from before the spawn to the reap; zero for a process that
    /// could not be started.
    #[serde(rename = "wall_seconds", serialize_with = "seconds")]
    pub wall: Duration,
    /// Peak resident memory.
    pub peak_memory: PeakMemory,
    /// The exit, when the process was reaped.
    pub exit: Option<Exit>,
    /// Each failure to end the process's group or to reap it, in order: in
    /// the capture's cleanup interval, then in the one more interval its
    /// child was given; empty when none failed.
    pub cleanup_failures: Vec<String>,
    /// Why capture ended; absent for a process that could not be started.
    pub stop: Option<Stop>,
    /// The sealed standard output.
    pub output: Output,
    /// The executable that solved, as the output names it.
    pub solver: Solver,
    /// What the process established.
    pub verdict: Verdict,
}

impl Observation {
    /// Whether the process was started: every process is, but one whose
    /// verdict is a failed start.
    #[must_use]
    pub const fn started(&self) -> bool {
        !matches!(
            self.verdict,
            Verdict::Stopped {
                reason: StopReason::FailedStart { .. }
            }
        )
    }
}

fn seconds<S: Serializer>(duration: &Duration, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_f64(duration.as_secs_f64())
}

/// The record of one run.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Report {
    schema: &'static str,
    version: u32,
    status: RunStatus,
    tool: Tool,
    host: Host,
    configuration: RunFile,
    batch: BatchIdentity,
    limits: Limits,
    rounds: u32,
    warmups: u32,
    reference: Option<String>,
    systems: Vec<SystemIdentity>,
    cases: Vec<CaseIdentity>,
    planned_processes: usize,
    observations: Vec<Observation>,
}

/// What a run measured, apart from its observations.
#[derive(Clone, Debug, PartialEq)]
pub struct Identities {
    /// The tool.
    pub tool: Tool,
    /// The host.
    pub host: Host,
    /// The run file.
    pub configuration: RunFile,
    /// The batch.
    pub batch: BatchIdentity,
    /// The limits in force.
    pub limits: Limits,
    /// Measured rounds.
    pub rounds: u32,
    /// Warmup rounds.
    pub warmups: u32,
    /// The reference system's name, when the run names one.
    pub reference: Option<String>,
    /// The systems, in the run file's order.
    pub systems: Vec<SystemIdentity>,
    /// The cases, in batch order.
    pub cases: Vec<CaseIdentity>,
}

/// Observations that a run of its status and plan cannot have made: more
/// than the processes planned or, for a complete run, fewer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mismatch {
    /// The run's status.
    pub status: RunStatus,
    /// Processes planned.
    pub planned: usize,
    /// Observations given.
    pub observed: usize,
}

impl fmt::Display for Mismatch {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{} observations do not fit a {:?} run of {} planned processes",
            self.observed, self.status, self.planned
        )
    }
}

impl std::error::Error for Mismatch {}

impl Report {
    /// A report of `identities` and the observations of the processes run,
    /// of `planned_processes` planned.
    ///
    /// # Errors
    /// [`Mismatch`] for observations a run of `status` cannot have made:
    /// more than `planned_processes`, or, for a complete run, fewer.
    pub fn new(
        identities: Identities,
        status: RunStatus,
        planned_processes: usize,
        observations: Vec<Observation>,
    ) -> Result<Self, Mismatch> {
        let observed = observations.len();
        let fits = match status {
            RunStatus::Complete => observed == planned_processes,
            _ => observed <= planned_processes,
        };
        if !fits {
            return Err(Mismatch {
                status,
                planned: planned_processes,
                observed,
            });
        }
        let Identities {
            tool,
            host,
            configuration,
            batch,
            limits,
            rounds,
            warmups,
            reference,
            systems,
            cases,
        } = identities;
        Ok(Self {
            schema: SCHEMA,
            version: VERSION,
            status,
            tool,
            host,
            configuration,
            batch,
            limits,
            rounds,
            warmups,
            reference,
            systems,
            cases,
            planned_processes,
            observations,
        })
    }

    /// Whether the run ran every process it planned.
    #[must_use]
    pub const fn status(&self) -> RunStatus {
        self.status
    }

    /// Processes that ran: every observation but those that could not be
    /// started ([`Observation::started`]).
    #[must_use]
    pub fn processes_run(&self) -> usize {
        self.observations
            .iter()
            .filter(|observation| observation.started())
            .count()
    }

    /// Whether the run passes: it ran every process it planned, each of
    /// them started, and every system's measurements are available
    /// ([`Report::unavailable`]).
    #[must_use]
    pub fn passes(&self) -> bool {
        self.status == RunStatus::Complete
            && self.observations.iter().all(Observation::started)
            && self.unavailable().iter().all(Option::is_none)
    }

    /// Why each system's measurements are unavailable, in the run file's
    /// order; `None` for a system whose measurements are available. A
    /// changed executable is named before an unsealed one. One pass over
    /// the observations.
    #[must_use]
    pub fn unavailable(&self) -> Vec<Option<Unavailable>> {
        let unsealed: BTreeSet<&str> = self
            .observations
            .iter()
            .filter(|observation| matches!(observation.solver, Solver::Unsealed { .. }))
            .map(|observation| observation.system.as_str())
            .collect();
        self.systems
            .iter()
            .map(|system| {
                if !system.held() {
                    Some(Unavailable::Changed)
                } else if unsealed.contains(system.name.as_str()) {
                    Some(Unavailable::Unsealed)
                } else {
                    None
                }
            })
            .collect()
    }

    /// Measured rounds.
    #[must_use]
    pub const fn rounds(&self) -> u32 {
        self.rounds
    }

    /// The systems, in the run file's order.
    #[must_use]
    pub fn systems(&self) -> &[SystemIdentity] {
        &self.systems
    }

    /// The cases, in batch order.
    #[must_use]
    pub fn cases(&self) -> &[CaseIdentity] {
        &self.cases
    }

    /// Processes planned, warmups included.
    #[must_use]
    pub const fn planned_processes(&self) -> usize {
        self.planned_processes
    }

    /// Every process run, in the order run.
    #[must_use]
    pub fn observations(&self) -> &[Observation] {
        &self.observations
    }

    /// The report as one JSON document.
    ///
    /// # Errors
    /// `serde_json`'s error; the report holds no map with non-string keys, so
    /// none is expected.
    pub fn to_json(&self) -> Result<serde_json::Value, serde_json::Error> {
        serde_json::to_value(self)
    }
}

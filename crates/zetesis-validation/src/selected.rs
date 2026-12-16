//! The execution requests, file seals, invocation failures and publication
//! the validation campaigns share. A campaign seals its executables and
//! inputs before and after its runs; seals do not cover dynamic libraries,
//! the inherited environment, hardware or changes that are restored between
//! checks. Solvers must be trusted.

pub(crate) mod identity;
pub(crate) mod publication;
mod invocation;

use std::fmt;
use std::num::NonZeroUsize;
use std::path::PathBuf;

use serde::Serialize;

pub use identity::{Change, FileSeal, Named, named, recheck, seal};

/// The largest executable a campaign seals, in bytes. An executable is
/// hashed whole before it runs; this bounds that read.
pub const MAX_EXECUTABLE_BYTES: usize = 256 * 1024 * 1024;
pub use invocation::{InvocationFailure, InvocationFault};

/// Requested execution backend. Observed execution is retained separately in
/// raw native JSON/statistics and is never inferred from this request; an
/// unavailable or unsupported GPU request must fail, never fall back.
pub use zetesis_backend::Backend;

/// Requested native reduct procedure, without changing the selected source task.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Oracle {
    /// Let the native solver choose an applicable reduct procedure.
    #[default]
    Auto,
    /// Request general reduct countermodel checking explicitly.
    Countermodel,
}
impl Oracle {
    /// Stable spelling, as the command line and records take it.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Countermodel => "countermodel",
        }
    }
}

/// Requested materialization policy, independent of requested hardware.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Grounder {
    /// Request complete eager materialization.
    #[default]
    Eager,
    /// Request lazy source joins; unsupported cases remain failures.
    Lazy,
    /// Request the solver's documented adaptive policy.
    Auto,
}
impl Grounder {
    /// Stable spelling, as the command line and records take it.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Eager => "eager",
            Self::Lazy => "lazy",
            Self::Auto => "auto",
        }
    }
}

/// Execution requests only; no extra source, constants, stdin or output options.
/// The ordinary public resource policy is requested; effective behavior belongs
/// to the sealed executable. Historical executables may retain bounded defaults.
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(tag = "resource_policy", rename = "ordinary")]
pub struct NativeExecution {
    /// Requested execution hardware.
    pub backend: Backend,
    /// Requested reduct procedure.
    pub oracle: Oracle,
    /// Requested materialization policy.
    pub grounder: Grounder,
    /// Optional eager-formula join strategy. Omission preserves the sealed
    /// executable's default and permits comparison with versions before this flag.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub formula_joins: Option<FormulaJoins>,
    /// Explicit core-capture request. Omission preserves the executable's
    /// default and emits no flag for historical executables.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conflict_core: Option<ConflictCore>,
    /// Requested worker threads.
    pub threads: NonZeroUsize,
    /// Explicit named-memory allowance in bytes. Omission requests the sealed
    /// executable's ordinary default; neither form is a process RSS limit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memory_bytes: Option<u64>,
    /// Cooperative deadline passed as `--time-limit`, in whole seconds. Absent
    /// means no deadline. A deadline can stop an otherwise completed run, so
    /// it is part of the requested profile's identity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_limit_seconds: Option<std::num::NonZeroU64>,
}
impl NativeExecution {
    /// Arguments for the ordinary public policy: algorithm selection, threads,
    /// complete enumeration, then optional joins, deadline and memory.
    /// A campaign appends its output flags and input. No internal work, batch
    /// or completion ceiling is requested.
    pub(crate) fn arguments(&self) -> Vec<std::ffi::OsString> {
        let values = [
            ("--backend", self.backend.label().into()),
            ("--oracle", self.oracle.label().into()),
            ("--grounder", self.grounder.label().into()),
            ("--threads", self.threads.to_string()),
            ("--models", "0".into()),
        ];
        values
            .into_iter()
            .flat_map(|(flag, value)| [flag.into(), value.into()])
            .chain(self.formula_joins.into_iter().flat_map(|joins| {
                [
                    std::ffi::OsString::from("--formula-joins"),
                    std::ffi::OsString::from(joins.label()),
                ]
            }))
            .chain(self.conflict_core.into_iter().flat_map(|core| {
                [
                    std::ffi::OsString::from("--learning-conflict-core"),
                    std::ffi::OsString::from(core.label()),
                ]
            }))
            .chain(
                self.conflict_core
                    .and_then(ConflictCore::event_bytes)
                    .into_iter()
                    .flat_map(|bytes| {
                        [
                            std::ffi::OsString::from("--learning-conflict-event-bytes"),
                            std::ffi::OsString::from(bytes.to_string()),
                        ]
                    }),
            )
            .chain(self.time_limit_seconds.into_iter().flat_map(|seconds| {
                [
                    std::ffi::OsString::from("--time-limit"),
                    std::ffi::OsString::from(seconds.to_string()),
                ]
            }))
            .chain(self.memory_bytes.into_iter().flat_map(|bytes| {
                [
                    std::ffi::OsString::from("--memory"),
                    std::ffi::OsString::from(bytes.to_string()),
                ]
            }))
            .collect()
    }
}

impl Default for NativeExecution {
    fn default() -> Self {
        Self {
            backend: Backend::Cpu,
            oracle: Oracle::Auto,
            grounder: Grounder::Eager,
            formula_joins: None,
            conflict_core: None,
            threads: NonZeroUsize::new(1).expect("one is nonzero"),
            memory_bytes: None,
            time_limit_seconds: None,
        }
    }
}

/// A native executable's requested core-capture mode. This is protocol
/// identity only: the solver's typed learning policy owns admission and meaning.
/// In particular, Used always carries an explicit event allowance.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "mode", rename_all = "snake_case")]
pub enum ConflictCore {
    /// Skip conflict and objective-bound core capture.
    Off,
    /// Retain all decided literals, under the solver's existing width limit.
    Full,
    /// Retain decisions used by a fresh classical original-theory contradiction.
    Used {
        /// Maximum accounted simultaneous event bytes. Zero declines capture.
        event_bytes: u64,
    },
    /// Apply the executable's existing bounded core-minimization procedure.
    Minimized,
}

impl ConflictCore {
    const fn label(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Full => "full",
            Self::Used { .. } => "used",
            Self::Minimized => "minimized",
        }
    }

    const fn event_bytes(self) -> Option<u64> {
        match self {
            Self::Used { event_bytes } => Some(event_bytes),
            Self::Off | Self::Full | Self::Minimized => None,
        }
    }
}

/// Requested source-join strategy, independent of backend and reduct procedure.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FormulaJoins {
    /// Indexed matching over canonical relation columns.
    Indexed,
    /// Prepared table masks for eligible completed-support patterns.
    Table,
}

impl FormulaJoins {
    pub(crate) const fn label(self) -> &'static str {
        match self {
            Self::Indexed => "indexed",
            Self::Table => "table",
        }
    }
}

/// A setup, integrity or report-publication failure, never semantic UNSAT.
#[derive(Debug)]
pub enum Error {
    /// A path or input-closure policy was refused before execution/publication.
    Path {
        /// Relevant requested path.
        path: PathBuf,
        /// Diagnostic policy explanation; not an interchange discriminator.
        detail: &'static str,
    },
    /// A filesystem operation failed.
    Io {
        /// Relevant path.
        path: PathBuf,
        /// Original failure.
        source: std::io::Error,
    },
    /// A bounded file or serialized report exceeded its inclusive byte allowance.
    Bytes {
        /// Named file or report.
        path: PathBuf,
        /// Inclusive byte ceiling.
        limit: usize,
    },
    /// A final report could not be serialized.
    Json(serde_json::Error),
    /// Primary publication failed and scoped temporary-file cleanup also failed.
    Cleanup {
        /// Primary publication failure, retained without replacement.
        primary: Box<Error>,
        /// Secondary cleanup failure.
        cleanup: std::io::Error,
    },
}
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Path { path, detail } => write!(f, "{}: {detail}", path.display()),
            Self::Io { path, source } => write!(f, "{}: {source}", path.display()),
            Self::Bytes { path, limit } => {
                write!(f, "{} exceeds byte ceiling {limit}", path.display())
            }
            Self::Json(error) => write!(f, "report JSON: {error}"),
            Self::Cleanup { primary, cleanup } => {
                write!(f, "{primary}; temporary cleanup: {cleanup}")
            }
        }
    }
}
impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            Self::Json(error) => Some(error),
            Self::Cleanup { primary, .. } => Some(primary.as_ref()),
            _ => None,
        }
    }
}

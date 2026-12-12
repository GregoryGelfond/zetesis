//! Configuration of the fixed non-clingcon corpus comparison.

use super::NativeOracle;
use std::num::NonZeroUsize;
use std::path::PathBuf;
use zetesis_backend::Backend;

/// Native command protocol; the default preserves historical executables.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum NativeInvocation {
    /// File-first command and checked human answer records.
    #[default]
    Legacy,
    /// Explicit `solve` command and checked schema-1/schema-2 JSON records.
    Solve,
}

/// A complete comparison request, without publication or progress destinations.
///
/// The campaign runs the correctness batch of `repo` (ruling 0018).
#[derive(Clone, Debug)]
pub struct Request {
    /// Repository whose `corpus/` holds the correctness batch.
    pub repo: PathBuf,
    /// Independent clingo executable, resolved through PATH if not absolute.
    pub clingo: PathBuf,
    /// Native zetesis executable; never replaced by the reference solver.
    pub zetesis: PathBuf,
    /// Native reduct oracle policy, recorded in the report and invocation.
    pub native_oracle: NativeOracle,
    /// Native hardware policy; explicit GPU policies are passed through unchanged.
    pub native_backend: Backend,
    /// Requested native worker threads.
    pub native_threads: NonZeroUsize,
    /// Explicit named-memory allowance; absent preserves the executable default.
    pub native_memory_bytes: Option<u64>,
    /// Cooperative solver deadline, separate from the harness child timeout.
    pub native_time_limit_seconds: Option<std::num::NonZeroU64>,
    /// Capture native statistics; also enabled for physical formula campaigns.
    pub native_stats: bool,
    /// Run/check the reference only; success does not establish native support.
    pub reference_only: bool,
    /// Maximum elapsed milliseconds per child invocation; none means the
    /// batch profile's.
    pub timeout_ms: Option<u64>,
    /// Maximum combined stdout/stderr bytes retained per child invocation;
    /// none means the batch profile's.
    pub max_output_bytes: Option<usize>,
}

/// The process limits a campaign runs under: the request's, or the batch
/// profile's where the request gives none. The report records them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// Maximum elapsed milliseconds per child invocation.
    pub timeout_ms: u64,
    /// Maximum combined stdout/stderr bytes retained per child invocation.
    pub max_output_bytes: usize,
}

impl Limits {
    /// The limits of `request`, completed from the batch `profile`.
    #[must_use]
    pub fn resolve(request: &Request, profile: crate::examples::Profile) -> Self {
        Self {
            timeout_ms: profile.process_timeout_seconds.saturating_mul(1000),
            max_output_bytes: profile.max_output_bytes,
        }
        .overridden_by(request)
    }

    /// These limits, with each one `request` gives in its place.
    #[must_use]
    pub(crate) fn overridden_by(self, request: &Request) -> Self {
        Self {
            timeout_ms: request.timeout_ms.unwrap_or(self.timeout_ms),
            max_output_bytes: request.max_output_bytes.unwrap_or(self.max_output_bytes),
        }
    }
}

impl Request {
    pub(super) fn physical_formula(&self) -> bool {
        !self.reference_only
            && self.native_backend.is_gpu()
            && self.native_oracle == NativeOracle::Countermodel
    }

    pub(super) fn effective_native_stats(&self) -> bool {
        self.native_stats || self.physical_formula()
    }
}

impl Default for Request {
    fn default() -> Self {
        Self {
            repo: PathBuf::from("."),
            clingo: PathBuf::from("clingo"),
            zetesis: PathBuf::from("zetesis"),
            native_oracle: NativeOracle::Auto,
            native_backend: Backend::Cpu,
            native_threads: NonZeroUsize::MIN,
            native_memory_bytes: None,
            native_time_limit_seconds: None,
            native_stats: false,
            reference_only: false,
            timeout_ms: None,
            max_output_bytes: None,
        }
    }
}

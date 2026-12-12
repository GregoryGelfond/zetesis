//! A producer that could not be started or captured, as campaigns record it.

use serde::Serialize;

use crate::process;

/// Structured producer failure classification, independent of diagnostic prose.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "stage", content = "operation", rename_all = "snake_case")]
pub enum InvocationFault {
    /// The caller cancelled before starting this invocation.
    Cancelled,
    /// The bounded process implementation is unavailable.
    UnsupportedPlatform,
    /// An invocation path was relative.
    RelativePath,
    /// A requested deadline exceeds the platform's representable instant range.
    DeadlineOverflow,
    /// The operating system could not start the requested producer.
    Spawn,
    /// A specific capture or direct-child cleanup operation failed.
    Capture(process::Operation),
}

/// Owned failure evidence retaining its operation and diagnostic spelling.
#[derive(Debug, Serialize)]
pub struct InvocationFailure {
    kind: InvocationFault,
    detail: String,
}
impl InvocationFailure {
    /// Typed start/capture classification.
    #[must_use]
    pub const fn kind(&self) -> InvocationFault {
        self.kind
    }
    /// Original diagnostic rendering; never used to classify a result.
    #[must_use]
    pub fn detail(&self) -> &str {
        &self.detail
    }
    pub(crate) fn capture(failure: &process::Failure) -> Self {
        Self {
            kind: InvocationFault::Capture(failure.operation()),
            detail: failure.to_string(),
        }
    }
    pub(crate) fn start(failure: &process::StartError) -> Self {
        let kind = match failure {
            process::StartError::Cancelled => InvocationFault::Cancelled,
            process::StartError::UnsupportedPlatform => InvocationFault::UnsupportedPlatform,
            process::StartError::RelativePath => InvocationFault::RelativePath,
            process::StartError::DeadlineOverflow => InvocationFault::DeadlineOverflow,
            process::StartError::Spawn(_) => InvocationFault::Spawn,
        };
        Self {
            kind,
            detail: failure.to_string(),
        }
    }
}

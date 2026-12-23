//! Shared execution primitives: cancellation, partial interpretations,
//! searches, packed words, and the relational operators Bind, Filter, Project,
//! Union, Join, and Least.
//!
//! Cancellation, partial interpretations, searches and words carry no program
//! semantics. The relational operators implement the Lean relations of the same
//! names; callers still establish that a concrete grounder or GPU kernel uses
//! them soundly, and decide answer-set membership through the reduct.
#![forbid(unsafe_code)]

mod cancellation;
pub mod family;
pub mod operators;
pub mod reduction;
pub mod partial_interpretation;
pub mod threads;
pub mod search;
pub mod words;

pub use family::{AnswerSets, Counterexamples, Family};

pub use cancellation::{
    Cancellation, CancellationPoll, CancellationRun, CancellationSlot, CancellationSlotError,
    ChargeError, Failure, LocalQuota, Meter, MeterBytes, MeterBytesError, MeterCountError,
    MeterWideCountError, MeterWorkError, Metered, POLL_INTERVAL, PermitLease, PermitSettlement,
    Quota, Refusal, Reservation, Stop, poll_due,
};

pub use operators::{
    Atoms, Bindings, ColumnLayout, Cpu, EnumerationStats, JoinMethod, JoinStats, LayoutError,
    RelationalOps, Schedule, Template, TemplateError, bind, filter, join, least, project, rows,
    union,
};

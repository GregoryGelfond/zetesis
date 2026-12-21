//! Reusable corpus integrity, bounded process capture, and reported-answer checks.
#![forbid(unsafe_code)]

pub mod answers;
pub mod backend_check;
pub mod corpus_index;
mod corpus_files;
mod digest;
mod phase;
mod stage;
pub mod examples;
pub mod files;
pub mod performance;
pub mod process;
pub mod release;
pub mod residual_evidence;
pub mod selected;
pub mod tags;

/// Canonical native atoms and closed values used by structured report views.
pub use zetesis_core as core;

/// Canonical pinned identifier vocabulary used by validated ASP spelling views.
pub use themelios_program;

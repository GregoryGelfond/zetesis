//! The corpus batch a comparison campaign runs (ruling 0018).

mod examples;

use std::path::PathBuf;

use crate::corpus_comparison::{Limits, Request};

/// The batch's identity and programs, as the campaign reports them.
#[derive(Clone, Debug)]
pub(crate) struct Manifest {
    /// The batch's name.
    pub(crate) batch: String,
    /// SHA-256 of the batch file.
    pub(crate) batch_sha256: String,
    /// SHA-256 of the corpus index the batch was read through.
    pub(crate) index_sha256: String,
    /// The programs, in batch order.
    pub(crate) cases: Vec<Case>,
}

/// A program of the batch and the contract its header states.
#[derive(Clone, Debug)]
pub(crate) struct Case {
    pub(crate) path: String,
    pub(crate) sha256: String,
    /// Each file the program includes, transitively, with the SHA-256 of
    /// the bytes read, in the loader's order; the program is not repeated.
    pub(crate) includes: Vec<(String, String)>,
    pub(crate) contract: crate::examples::Contract,
}

/// A loaded batch, the repository root its paths are relative to, and the
/// process limits its runs are judged under.
#[derive(Clone, Debug)]
pub(crate) struct Loaded {
    pub(crate) root: PathBuf,
    pub(crate) manifest: Manifest,
    pub(crate) limits: Limits,
}

/// The correctness batch of the repository `options.repo`, under the
/// request's limits completed from the batch profile.
pub(crate) fn load(options: &Request) -> Result<Loaded, String> {
    examples::load(options)
}

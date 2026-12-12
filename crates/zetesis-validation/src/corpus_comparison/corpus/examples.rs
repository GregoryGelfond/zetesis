//! Adapt the correctness batch to the campaign/report boundary.

use crate::corpus_comparison::{Limits, Request};
use crate::examples;

use super::{Case, Loaded, Manifest};

pub(super) fn load(request: &Request) -> Result<Loaded, String> {
    let corpus = examples::load(
        &request.repo,
        examples::CORRECTNESS,
        examples::Limits::default(),
    )
    .map_err(|error| error.to_string())?;
    let cases = corpus
        .cases()
        .iter()
        .map(|case| Case {
            path: case.path().into(),
            sha256: case.source_sha256().into(),
            contract: case.contract().clone(),
        })
        .collect();
    Ok(Loaded {
        root: corpus.root().into(),
        manifest: Manifest {
            batch: corpus.batch().into(),
            batch_sha256: corpus.batch_sha256().into(),
            index_sha256: corpus.index_sha256().into(),
            cases,
        },
        limits: Limits::resolve(request, corpus.profile()),
    })
}

#[cfg(test)]
mod tests;

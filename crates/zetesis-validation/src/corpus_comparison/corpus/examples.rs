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
    // Every file a case reaches is one of the corpus's files, read once.
    let digests: std::collections::HashMap<&str, &str> = corpus
        .files()
        .iter()
        .map(|file| (file.path(), file.source_sha256()))
        .collect();
    let cases = corpus
        .cases()
        .iter()
        .map(|case| Case {
            path: case.path().into(),
            sha256: case.source_sha256().into(),
            includes: case.transitive_source_paths()[1..]
                .iter()
                .map(|path| (path.clone(), digests[path.as_str()].to_owned()))
                .collect(),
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

//! The repository's correctness corpus, loaded under the default limits.

use zetesis_test_support::repository;
use zetesis_validation::examples;

/// The corpus under corpus, loaded under the default limits.
pub(crate) fn corpus() -> examples::Corpus {
    examples::load(
        &repository::root(),
        examples::CORRECTNESS,
        examples::Limits::default(),
    )
    .unwrap()
}

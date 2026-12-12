//! The campaign's view of the correctness batch.

use zetesis_test_support::repository;

use crate::examples;

fn loaded() -> (super::Loaded, examples::Corpus) {
    let root = repository::root();
    let request = crate::corpus_comparison::Request {
        repo: root.clone(),
        ..crate::corpus_comparison::Request::default()
    };
    let loaded = super::load(&request).unwrap();
    let expected =
        examples::load(&root, examples::CORRECTNESS, examples::Limits::default()).unwrap();
    (loaded, expected)
}

#[test]
fn every_case_keeps_its_path_digest_and_contract() {
    let (loaded, expected) = loaded();
    assert_eq!(loaded.manifest.cases.len(), expected.cases().len());
    assert_eq!(loaded.manifest.batch_sha256, expected.batch_sha256());
    for (actual, source) in loaded.manifest.cases.iter().zip(expected.cases()) {
        assert_eq!(actual.path, source.path());
        assert_eq!(actual.sha256, source.source_sha256());
        assert_eq!(&actual.contract, source.contract());
    }
}

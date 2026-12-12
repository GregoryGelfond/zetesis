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

#[test]
fn every_case_reports_the_digest_of_each_file_it_includes() {
    let (loaded, expected) = loaded();
    let digest = |path: &str| {
        expected
            .files()
            .iter()
            .find(|file| file.path() == path)
            .map(|file| file.source_sha256().to_owned())
            .unwrap()
    };
    let mut included = 0;
    for (actual, source) in loaded.manifest.cases.iter().zip(expected.cases()) {
        let wanted: Vec<_> = source.transitive_source_paths()[1..]
            .iter()
            .map(|path| (path.clone(), digest(path)))
            .collect();
        included += wanted.len();
        assert_eq!(actual.includes, wanted);
    }
    // The batch has domains with instances, so the claim is not vacuous.
    assert!(included > 0);
}

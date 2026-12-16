//! The repository's run files are legal run files.

use zetesis_bench::config::Configuration;
use zetesis_test_support::repository;

#[test]
fn every_run_file_of_the_repository_parses() {
    let directory = repository::root().join("bench");
    let mut files = 0;
    for entry in std::fs::read_dir(&directory).unwrap() {
        let path = entry.unwrap().path();
        if path
            .extension()
            .is_some_and(|extension| extension == "toml")
        {
            let bytes = std::fs::read(&path).unwrap();
            if let Err(error) = Configuration::parse(&bytes) {
                panic!("{}: {error}", path.display());
            }
            files += 1;
        }
    }
    assert!(files > 0, "no run file under {}", directory.display());
}

#[test]
fn the_panel_run_names_clingo_as_its_reference() {
    let bytes = std::fs::read(repository::root().join("bench/panel.toml")).unwrap();
    let configuration = Configuration::parse(&bytes).unwrap();
    assert_eq!(
        configuration
            .reference()
            .map(zetesis_bench::config::System::name),
        Some("clingo")
    );
}

#[test]
fn the_panel_run_supports_a_claim_s_rounds() {
    let bytes = std::fs::read(repository::root().join("bench/panel.toml")).unwrap();
    let configuration = Configuration::parse(&bytes).unwrap();
    assert_eq!(configuration.rounds().get(), 3);
}

//! The correctness batch (ruling 0018) and contracts on reported displays.

use std::fs;

use serde_json::{Value, json};
use zetesis_test_support::repository::root as repo;
use zetesis_validation::answers::{self, ReportedAnswers};
use zetesis_validation::examples::{
    self, Contract, ContractMismatch, Corpus, Error, Family, Limits, Satisfiability,
};

fn verified() -> Corpus {
    examples::load(&repo(), examples::CORRECTNESS, Limits::default()).unwrap()
}

/// A copy of the repository's `corpus/` alone, which a test may change.
fn isolated() -> tempfile::TempDir {
    let directory = tempfile::tempdir().unwrap();
    zetesis_test_support::repository::copy_corpus(directory.path());
    directory
}

fn answer(displays: &[&[&str]], cost: Option<&[i64]>) -> ReportedAnswers {
    let mut witnesses = Vec::new();
    if cost.is_some() {
        witnesses.push(json!({"Value":displays[0],"Costs":cost}));
    }
    witnesses.extend(displays.iter().map(|display| match cost {
        Some(cost) => json!({"Value":display,"Costs":cost}),
        None => json!({"Value":display}),
    }));
    let mut summary = json!({"More":"no","Number":witnesses.len()});
    if let Some(cost) = cost {
        summary["Optimum"] = json!("yes");
        summary["Optimal"] = json!(displays.len());
        summary["Costs"] = json!(cost);
    }
    let report = json!({
        "Result":if displays.is_empty() { "UNSATISFIABLE" } else if cost.is_some() { "OPTIMUM FOUND" } else { "SATISFIABLE" },
        "Models":summary,
        "Call":[{"Witnesses":witnesses}]
    });
    answers::clingo_json(
        &serde_json::to_vec(&report).unwrap(),
        answers::Limits::default(),
    )
    .unwrap()
}
fn contract(mut changes: Value) -> Contract {
    let mut base = json!({"satisfiability":"sat","family":"all","model_count":null,"cost":null,"witnesses":[],"required_symbols":[],"notes":[]});
    for (key, value) in changes.as_object_mut().unwrap() {
        base[key] = value.take();
    }
    serde_json::from_value(base).unwrap()
}

#[test]
fn the_corpus_alone_suffices_to_load_the_batch() {
    let directory = isolated();
    let corpus =
        examples::load(directory.path(), examples::CORRECTNESS, Limits::default()).unwrap();
    assert_eq!(corpus.cases().len(), 94);
    assert_eq!(corpus.files().len(), 108);
}

#[test]
fn the_batch_keeps_the_satisfiability_partition() {
    let corpus = verified();
    let count = |wanted| {
        corpus
            .cases()
            .iter()
            .filter(|case| case.contract().satisfiability() == wanted)
            .count()
    };
    assert_eq!(count(Satisfiability::Sat), 79);
    assert_eq!(count(Satisfiability::Unsat), 15);
}

#[test]
fn the_batch_keeps_the_optimal_family_scope() {
    let corpus = verified();
    assert_eq!(
        corpus
            .cases()
            .iter()
            .filter(|case| case.contract().family() == Family::Optimal)
            .count(),
        72
    );
}

#[test]
fn every_case_is_a_program_of_the_corpus() {
    for case in verified().cases() {
        assert!(
            case.path().starts_with("corpus/instances/")
                || case.path().starts_with("corpus/standalone/")
        );
        assert_eq!(case.transitive_source_paths()[0], case.path());
    }
}

#[test]
fn a_changed_file_is_refused() {
    let directory = isolated();
    let path = verified().files()[0].path().to_owned();
    fs::write(directory.path().join(&path), b"corrupted.\n").unwrap();
    assert!(matches!(
        examples::load(directory.path(), examples::CORRECTNESS, Limits::default()),
        Err(Error::Digest { path: refused, .. }) if refused == path
    ));
}

#[test]
fn a_changed_batch_names_only_live_ids() {
    let directory = isolated();
    let path = directory.path().join("corpus/batches/correctness.json");
    let mut batch: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    batch["ids"][0] = json!("instances/no-such-program");
    fs::write(&path, serde_json::to_vec(&batch).unwrap()).unwrap();
    assert!(matches!(
        examples::load(directory.path(), examples::CORRECTNESS, Limits::default()),
        Err(Error::Contract(detail)) if detail.contains("no-such-program")
    ));
}

#[cfg(unix)]
#[test]
fn a_symlinked_program_is_refused() {
    let directory = isolated();
    let outside = tempfile::NamedTempFile::new().unwrap();
    let path = directory.path().join(verified().files()[0].path());
    fs::remove_file(&path).unwrap();
    std::os::unix::fs::symlink(outside.path(), &path).unwrap();
    assert!(examples::load(directory.path(), examples::CORRECTNESS, Limits::default()).is_err());
}

#[test]
fn count_contracts_retain_equal_display_multiplicity() {
    let expected = contract(json!({"model_count":2}));
    assert!(expected.check(&answer(&[&["a"], &["a"]], None)).is_ok());
    assert_eq!(
        expected.check(&answer(&[&["a"]], None)),
        Err(ContractMismatch::Count {
            expected: 2,
            actual: 1
        })
    );
}

#[test]
fn a_shown_set_count_counts_equal_displays_once() {
    // `{ hidden }. shown. #show shown/0.` has two answer sets and one shown
    // set: elenctic's `@count 1` holds.
    let expected = contract(json!({"shown_set_count":1}));
    assert!(
        expected
            .check(&answer(&[&["shown"], &["shown"]], None))
            .is_ok()
    );
}

#[test]
fn a_shown_set_count_refuses_another_number_of_displays() {
    let expected = contract(json!({"shown_set_count":2}));
    assert_eq!(
        expected.check(&answer(&[&["a"], &["a"]], None)),
        Err(ContractMismatch::Count {
            expected: 2,
            actual: 1
        })
    );
}

#[test]
fn witness_contracts_retain_repeated_printed_symbols() {
    let expected = contract(json!({"witnesses":[["a","a"]]}));
    assert!(expected.check(&answer(&[&["a", "a"]], None)).is_ok());
    assert_eq!(
        expected.check(&answer(&[&["a"]], None)),
        Err(ContractMismatch::Witness { index: 0 })
    );
}

#[test]
fn witness_order_is_canonicalized_by_report_parsing() {
    let expected = contract(json!({"witnesses":[["a","b"]]}));
    assert!(expected.check(&answer(&[&["b", "a"]], None)).is_ok());
}

#[test]
fn required_symbols_cover_every_selected_display() {
    let expected = contract(json!({"required_symbols":["a"]}));
    assert!(
        expected
            .check(&answer(&[&["a"], &["a", "b"]], None))
            .is_ok()
    );
    assert_eq!(
        expected.check(&answer(&[&["a"], &["b"]], None)),
        Err(ContractMismatch::RequiredSymbol { index: 0 })
    );
}

#[test]
fn optimal_contracts_refuse_ordinary_reports() {
    let expected = contract(json!({"family":"optimal","cost":[2]}));
    assert_eq!(
        expected.check(&answer(&[&["a"]], None)),
        Err(ContractMismatch::Family)
    );
}

#[test]
fn ordinary_contracts_refuse_optimal_reports() {
    assert_eq!(
        contract(json!({})).check(&answer(&[&["a"]], Some(&[2]))),
        Err(ContractMismatch::Family)
    );
}

#[test]
fn optimum_costs_keep_priority_order() {
    let expected = contract(json!({"family":"optimal","cost":[2,3]}));
    assert!(expected.check(&answer(&[&["a"]], Some(&[2, 3]))).is_ok());
    assert_eq!(
        expected.check(&answer(&[&["a"]], Some(&[3, 2]))),
        Err(ContractMismatch::Cost)
    );
}

#[test]
fn optimum_counts_exclude_discovery_replay() {
    let expected = contract(json!({"family":"optimal","model_count":2}));
    assert!(
        expected
            .check(&answer(&[&["a"], &["a"]], Some(&[2])))
            .is_ok()
    );
}

#[test]
fn unsatisfiable_contracts_require_no_witness() {
    let expected = contract(json!({"satisfiability":"unsat"}));
    assert!(expected.check(&answer(&[], None)).is_ok());
    assert_eq!(
        expected.check(&answer(&[&[]], None)),
        Err(ContractMismatch::Satisfiability)
    );
}

#[test]
fn contradictory_contracts_are_refused() {
    let expected = contract(json!({"satisfiability":"unsat","witnesses":[[]]}));
    assert_eq!(
        expected.check(&answer(&[], None)),
        Err(ContractMismatch::InvalidContract)
    );
}

#[test]
fn notes_do_not_impose_hidden_assertions() {
    assert!(
        contract(json!({"notes":["an explanatory note"]}))
            .check(&answer(&[&[]], None))
            .is_ok()
    );
}

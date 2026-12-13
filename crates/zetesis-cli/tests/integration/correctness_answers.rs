//! Every correctness case's complete answers, against clingo's recorded ones,
//! without a solver dependency: each display as a multiset of symbols with the
//! number of answer sets that show it, the count, the cost and the status.
//!
//! The fixture is bound to the corpus: it records the batch's members and the
//! SHA-256 of every file each program reads, and the test fails when either
//! differs, so an added case or a changed include forces the fixture to be
//! recorded again from clingo (see the fixture's README).

use std::collections::BTreeMap;
use std::process::Command;

use serde_json::Value;
use zetesis_test_support::repository;
use zetesis_validation::examples;

/// Each display, its symbols sorted with repetitions kept, and the number of
/// answer sets that show it.
type Displays = BTreeMap<Vec<String>, u64>;

/// The fixture's displays of one case.
fn recorded(answer: &Value) -> Displays {
    answer["displays"]
        .as_array()
        .unwrap()
        .iter()
        .map(|display| {
            let symbols = display["symbols"]
                .as_array()
                .unwrap()
                .iter()
                .map(|symbol| symbol.as_str().unwrap().to_owned())
                .collect();
            (symbols, display["occurrences"].as_u64().unwrap())
        })
        .collect()
}

/// What the human output shows: its displays, and each answer's cost line.
fn shown(text: &str) -> (Displays, Vec<Vec<i64>>) {
    let mut displays = Displays::new();
    let mut costs = Vec::new();
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        if line.starts_with("Answer:") {
            // This batch displays only symbolic and numeric terms, without
            // spaces, so a line splits into its symbols.
            let atoms = lines.next().unwrap();
            assert!(!atoms.contains('"'));
            let mut symbols: Vec<String> = atoms.split_whitespace().map(str::to_owned).collect();
            symbols.sort_unstable();
            *displays.entry(symbols).or_default() += 1;
        } else if let Some(cost) = line.strip_prefix("Optimization:") {
            costs.push(
                cost.split_whitespace()
                    .map(|level| level.parse().unwrap())
                    .collect(),
            );
        }
    }
    (displays, costs)
}

#[test]
fn the_fixture_records_the_batch_as_it_is() {
    let fixture: Value =
        serde_json::from_str(include_str!("../fixtures/correctness/complete-models.json")).unwrap();
    let corpus = examples::load_sources(
        &repository::root(),
        examples::CORRECTNESS,
        examples::Limits::default(),
    )
    .unwrap();
    let members: Vec<&str> = corpus.cases().iter().map(examples::Case::id).collect();
    let recorded: Vec<&str> = fixture["cases"]
        .as_array()
        .unwrap()
        .iter()
        .map(|case| case["id"].as_str().unwrap())
        .collect();
    assert_eq!(
        recorded, members,
        "the batch changed: record the fixture again"
    );
    for (case, entry) in corpus
        .cases()
        .iter()
        .zip(fixture["cases"].as_array().unwrap())
    {
        // The answer test runs the entry's path: it must be the case's own.
        assert_eq!(
            entry["path"].as_str(),
            Some(case.path()),
            "{}: the recorded path is not the case's",
            case.id()
        );
        let closure: Vec<(&str, &str)> = case
            .transitive_source_paths()
            .iter()
            .map(|path| {
                let file = corpus
                    .files()
                    .iter()
                    .find(|file| file.path() == path)
                    .unwrap();
                (path.as_str(), file.source_sha256())
            })
            .collect();
        let fixed: Vec<(&str, &str)> = entry["closure"]
            .as_array()
            .unwrap()
            .iter()
            .map(|file| {
                (
                    file["path"].as_str().unwrap(),
                    file["sha256"].as_str().unwrap(),
                )
            })
            .collect();
        assert_eq!(
            fixed,
            closure,
            "{}: its files changed: record the fixture again",
            case.id()
        );
    }
}

#[test]
fn every_case_matches_the_recorded_complete_answers() {
    let fixture: Value =
        serde_json::from_str(include_str!("../fixtures/correctness/complete-models.json")).unwrap();
    let root = repository::root();
    let cases = fixture["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 94);
    for case in cases {
        let path = case["path"].as_str().unwrap();
        let output = Command::new(env!("CARGO_BIN_EXE_zetesis"))
            .args(["--models", "0"])
            .arg(root.join(path))
            .output()
            .unwrap();
        let text = String::from_utf8(output.stdout).unwrap();
        assert!(
            output.status.success(),
            "{path}: {}\n{text}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(crate::support::human::exhausted(&text), "{path}: {text}");
        let expected = &case["answer"];
        let count = expected["model_count"].as_u64().unwrap();
        let expected_cost: Option<Vec<i64>> = expected["cost"]
            .as_array()
            .map(|cost| cost.iter().map(|level| level.as_i64().unwrap()).collect());
        let (displays, costs) = shown(&text);
        assert_eq!(displays, recorded(expected), "{path}");
        assert_eq!(displays.values().sum::<u64>(), count, "{path}");
        match &expected_cost {
            Some(cost) => assert!(
                costs.len() as u64 == count && costs.iter().all(|found| found == cost),
                "{path}: {costs:?}"
            ),
            None => assert!(costs.is_empty(), "{path}"),
        }
        assert!(text.contains(&format!("Models: {count}\n")), "{path}");
        let status = if !expected["satisfiable"].as_bool().unwrap() {
            "UNSATISFIABLE"
        } else if expected_cost.is_some() {
            "OPTIMUM FOUND"
        } else {
            "SATISFIABLE"
        };
        assert_eq!(
            text.lines()
                .filter(|line| matches!(*line, "SATISFIABLE" | "UNSATISFIABLE" | "OPTIMUM FOUND"))
                .collect::<Vec<_>>(),
            [status],
            "{path}"
        );
    }
}

#[test]
fn equal_display_sets_and_total_counts_do_not_hide_different_multiplicities() {
    // clingo shows `a` once and `b` twice; the output below shows `a` twice
    // and `b` once: the same displays and the same total, not the same answers.
    let fixture = serde_json::json!({ "displays": [
        { "symbols": ["a"], "occurrences": 1 },
        { "symbols": ["b"], "occurrences": 2 },
    ]});
    let wrong = shown("Answer: 1\na\nAnswer: 2\na\nAnswer: 3\nb\nSATISFIABLE\n").0;
    assert_ne!(wrong, recorded(&fixture));
    let reordered = shown("Answer: 1\nb\nAnswer: 2\na\nAnswer: 3\nb\nSATISFIABLE\n").0;
    assert_eq!(reordered, recorded(&fixture));
}

#[test]
fn a_symbol_repeated_inside_one_display_is_kept() {
    let fixture = serde_json::json!({ "displays": [
        { "symbols": ["a", "a", "b"], "occurrences": 1 },
    ]});
    assert_eq!(
        shown("Answer: 1\nb a a\nSATISFIABLE\n").0,
        recorded(&fixture)
    );
    assert_ne!(shown("Answer: 1\nb a\nSATISFIABLE\n").0, recorded(&fixture));
}

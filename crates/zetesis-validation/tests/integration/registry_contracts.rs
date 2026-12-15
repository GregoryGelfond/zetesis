//! Opt-in check of every live corpus program's contract by elenctic, which
//! defines what a contract means, as clingo is the oracle for answer sets.

use std::process::Command;

use serde_json::Value;
use zetesis_test_support::repository;
use zetesis_validation::corpus_index;

/// Programs elenctic does not judge here, each with the reason.
const EXCLUDED: &[(&str, &str)] = &[
    (
        "corpus/standalone/pigeonhole/ground-13.lp",
        "refuting 13 pigeons is exponential for clingo's search: elenctic's search is cut at its time limit, leaving `@expect unsat` undecided",
    ),
    (
        "corpus/instances/pigeonhole/variant-01/04-twelve-pigeons-unsat.lp",
        "refuting 12 pigeons is past the time limit for clingo's search, as 13 is; the case's header gives the argument for `@expect unsat`",
    ),
    (
        "corpus/instances/tseitin/variant-01/13-complete-on-9-one-odd-unsat.lp",
        "clingo's search does not refute the parity formula on 9 vertices within the time limit; the case's header gives the argument for `@expect unsat`",
    ),
];

/// Seconds elenctic may spend on one search: the batches' case deadline.
const SECONDS: &str = "60";

/// The pinned release of a tool, as `validation/<tool>-version` records it.
fn pinned(tool: &str) -> String {
    std::fs::read_to_string(repository::root().join(format!("validation/{tool}-version")))
        .unwrap()
        .trim()
        .to_owned()
}

#[test]
// The pins in `validation/` name the releases; the test checks them.
#[ignore = "requires elenctic: every live program's contract holds"]
fn every_live_contract_holds_under_elenctic() {
    let root = repository::root().canonicalize().unwrap();
    let version = Command::new("elenctic").arg("version").output().unwrap();
    let version = String::from_utf8(version.stdout).unwrap();
    assert!(
        version.starts_with(&format!("elenctic {} ", pinned("elenctic")))
            && version.contains(&format!("clingo {} ", pinned("clingo"))),
        "elenctic {} with clingo {} is required; found {version}",
        pinned("elenctic"),
        pinned("clingo"),
    );
    let index =
        corpus_index::parse(&std::fs::read(root.join(corpus_index::INDEX_PATH)).unwrap()).unwrap();
    let programs: Vec<&str> = index
        .entries
        .iter()
        .map(|entry| entry.program.as_str())
        .filter(|program| EXCLUDED.iter().all(|(excluded, _)| excluded != program))
        .collect();
    for (program, reason) in EXCLUDED {
        println!("excluded: {program}: {reason}");
    }
    let output = Command::new("elenctic")
        .args([
            "test",
            "--json",
            "--color",
            "never",
            "--max-answer-sets",
            "all",
        ])
        .args(["--max-seconds", SECONDS, "--root"])
        .arg(&root)
        .args(&programs)
        .current_dir(&root)
        // elenctic is Python: keep its bytecode out of the installed package.
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .output()
        .unwrap();
    let report: Value = serde_json::from_slice(&output.stdout)
        .unwrap_or_else(|error| panic!("{error}: {}", String::from_utf8_lossy(&output.stderr)));
    let entries = report["run"]["entries"].as_array().unwrap();
    let mut judged = Vec::new();
    let mut failures = Vec::new();
    for entry in entries {
        let source = entry["source"].as_str().unwrap();
        let result = &entry["result"];
        let verdict = match result["kind"].as_str() {
            Some("report") => result["verdict"].as_str().unwrap_or("?"),
            Some(kind) => kind,
            None => "?",
        };
        judged.push(source.to_owned());
        if verdict == "pass" {
            println!("pass: {source}");
        } else {
            failures.push(format!("{source}: {verdict}: {result}"));
        }
    }
    judged.sort();
    let mut expected: Vec<&str> = programs.clone();
    expected.sort_unstable();
    assert_eq!(judged, expected, "every live program is judged once");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    assert_eq!(report["exit_code"], 0);
    // The process must agree with its report.
    assert!(
        output.status.success(),
        "elenctic exited {}: {}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
    println!(
        "complete: {} live programs, {} excluded; every contract holds under elenctic",
        programs.len(),
        EXCLUDED.len()
    );
}

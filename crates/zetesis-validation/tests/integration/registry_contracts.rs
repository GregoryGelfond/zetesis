//! Opt-in check of every live corpus program's contract by elenctic, which
//! defines what a contract means, as clingo is the oracle for answer sets.

use std::{fs::File, io::Read as _, process::Command};

use serde_json::Value;
use zetesis_test_support::repository;
use zetesis_validation::{
    corpus_index,
    release::{MAX_FLOOR_FILE_BYTES, parse_floor_file},
};

use crate::support::elenctic::reported_release;

/// Programs whose search elenctic may not finish, each with the reason. Each
/// is still run: it passes, or every claim it leaves undecided was cut at the
/// time limit. A claim that fails, or a program that does not load, fails the
/// gate as for any other program.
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
// `validation/` pins clingo and sets elenctic's floor; the test checks both.
#[ignore = "requires elenctic: every live program's contract holds"]
fn every_live_contract_holds_under_elenctic() {
    let root = repository::root().canonicalize().unwrap();
    let version = Command::new("elenctic")
        .arg("version")
        // elenctic is Python: keep its bytecode out of the installed package.
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .output()
        .unwrap();
    let version = String::from_utf8(version.stdout).unwrap();
    // One byte past the longest floor file is enough to refuse a longer one,
    // and bounds what the refusal shows.
    let mut floor_file = String::new();
    File::open(root.join("validation/elenctic-version"))
        .unwrap()
        .take(u64::try_from(MAX_FLOOR_FILE_BYTES + 1).unwrap())
        .read_to_string(&mut floor_file)
        .unwrap();
    let floor = parse_floor_file(&floor_file).unwrap_or_else(|error| {
        panic!("validation/elenctic-version holds {floor_file:?}: {error}")
    });
    let clingo = pinned("clingo");
    assert!(
        reported_release(&version, &clingo).is_some_and(|found| floor.admits(found)),
        "elenctic {floor} or a later {}.x release, with clingo {clingo}, is required; found {version}",
        floor.major(),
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
        println!("may be cut at the limit: {program}: {reason}");
    }
    let output = elenctic(&root, &programs);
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
    let cut = cut_at_the_limit(&root);
    println!(
        "complete: {} live programs hold under elenctic; of {} more, {} were cut at the time limit and the rest hold",
        programs.len(),
        EXCLUDED.len(),
        cut
    );
}

/// Run elenctic over `programs` with the gate's options and time limit.
fn elenctic(root: &std::path::Path, programs: &[&str]) -> std::process::Output {
    Command::new("elenctic")
        .args([
            "test",
            "--json",
            "--color",
            "never",
            "--max-answer-sets",
            "all",
        ])
        .args(["--max-seconds", SECONDS, "--root"])
        .arg(root)
        .args(programs)
        .current_dir(root)
        // elenctic is Python: keep its bytecode out of the installed package.
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .output()
        .unwrap()
}

/// Judge the excluded programs and return how many were cut at the limit.
///
/// # Panics
///
/// Panics when one of them is not reported, fails a claim, or leaves a claim
/// undecided for another reason than the time limit.
fn cut_at_the_limit(root: &std::path::Path) -> usize {
    let programs: Vec<&str> = EXCLUDED.iter().map(|(program, _)| *program).collect();
    let output = elenctic(root, &programs);
    let report: Value = serde_json::from_slice(&output.stdout)
        .unwrap_or_else(|error| panic!("{error}: {}", String::from_utf8_lossy(&output.stderr)));
    let entries = report["run"]["entries"].as_array().unwrap();
    assert_eq!(
        entries.len(),
        EXCLUDED.len(),
        "every excluded program is judged once"
    );
    let mut cut = 0;
    for entry in entries {
        let source = entry["source"].as_str().unwrap();
        let result = &entry["result"];
        assert_eq!(result["kind"], "report", "{source}: {result}");
        let mut undecided = false;
        for finding in result["findings"].as_array().unwrap() {
            match finding["verdict"].as_str() {
                Some("pass") => {}
                Some("undecided") if finding["detail"]["cut"] == "max_seconds" => undecided = true,
                _ => panic!("{source}: {finding}"),
            }
        }
        cut += usize::from(undecided);
        println!(
            "{}: {source}",
            if undecided {
                "cut at the limit"
            } else {
                "pass"
            }
        );
    }
    cut
}

//! An interrupted optimization publishes the incumbent it has already verified.

use std::io::Write;
use std::process::{Command, Output, Stdio};

const KNAPSACK: &str =
    include_str!("../../../zetesis-solve/tests/fixtures/interrupted-knapsack.lp");

fn solve(json: bool) -> Output {
    let mut source = tempfile::NamedTempFile::new().unwrap();
    write!(source, "{KNAPSACK}").unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_zetesis"));
    command.arg("solve").arg(source.path()).args([
        "--threads",
        "1",
        "--time-limit",
        "1s",
        "--backend",
        "cpu",
        "--color",
        "never",
    ]);
    if json {
        command.arg("--json");
    }
    command.stdin(Stdio::null()).output().unwrap()
}

#[test]
fn interrupted_text_prints_incumbent_and_cost() {
    let result = solve(false);
    let text = String::from_utf8(result.stdout).unwrap();
    let diagnostics = String::from_utf8(result.stderr).unwrap();
    assert_eq!(result.status.code(), Some(3), "{text}\n{diagnostics}");
    assert!(text.contains("Answer: 1\n"), "{text}");
    assert!(text.contains("item("), "{text}");
    assert!(
        text.lines().any(|line| line.starts_with("Optimization: ")),
        "{text}"
    );
    assert!(text.contains("INCOMPLETE"), "{text}");
    assert!(!text.contains("OPTIMUM FOUND"), "{text}");
}

#[test]
fn interrupted_json_publishes_incumbent_and_cost() {
    let result = solve(true);
    let text = String::from_utf8(result.stdout).unwrap();
    let diagnostics = String::from_utf8(result.stderr).unwrap();
    assert_eq!(result.status.code(), Some(3), "{text}\n{diagnostics}");
    let document: serde_json::Value = serde_json::from_str(&text).unwrap();
    let models = document["models"].as_array().unwrap();
    assert_eq!(models.len(), 1, "{text}");
    assert!(text.contains("\"predicate\":\"item\""), "{text}");
    assert_eq!(document["outcome"]["published_models"], 1, "{text}");
    assert_eq!(document["outcome"]["completion"], "interrupted", "{text}");
    assert_eq!(
        document["outcome"]["optimization"]["optimal"], false,
        "{text}"
    );
    assert!(
        document["outcome"]["optimization"]["costs"]
            .as_array()
            .is_some_and(|costs| !costs.is_empty()),
        "{text}"
    );
    assert!(document["outcome"]["publication_stop"].is_null(), "{text}");
    assert_eq!(
        document["outcome"]["interruption"]["code"], "deadline",
        "{text}"
    );
}

//! Record clingo's complete optimal answers for the correctness batch, the
//! fixture `crates/zetesis-cli/tests/fixtures/correctness/complete-models.json`:
//!
//! ```sh
//! cargo run -q -p zetesis-clingo-support --example record-correctness -- . \
//!     > crates/zetesis-cli/tests/fixtures/correctness/complete-models.json
//! ```
//!
//! For each case, in batch order, it records the files the program reads
//! with their SHA-256, and the complete family of optimal answer sets (every
//! answer set when the program has no objective): each distinct display, its
//! symbols sorted with repetitions kept, with the number of answer sets that
//! show it, the family's size and its cost. An optimum is first proved with
//! `--opt-mode=opt`, then its answer sets are enumerated once each with
//! `--opt-mode=enum,COST`, so no improving model is recorded. clingo reads
//! a snapshot of the case's files written from the bytes that were hashed,
//! so the answer recorded is the answer of the digests recorded.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::{Value, json};
use zetesis_clingo_support::{Limits, VERSION, json as report, run_in};
use zetesis_validation::examples;

/// The batch recorded.
const BATCH: &str = "correctness";

fn main() {
    let root = std::env::args_os()
        .nth(1)
        .map_or_else(|| PathBuf::from("."), PathBuf::from);
    let corpus = examples::load_sources(&root, BATCH, examples::Limits::default())
        .unwrap_or_else(|error| panic!("{BATCH}: {error}"));
    let limits = Limits {
        timeout: Duration::from_mins(5),
        max_output_bytes: 256 * 1024 * 1024,
    };
    let cases: Vec<Value> = corpus
        .cases()
        .iter()
        .map(|case| {
            let snapshot = tempfile::tempdir().expect("a snapshot directory");
            let closure: Vec<Value> = case
                .transitive_source_paths()
                .iter()
                .map(|path| {
                    let file = corpus
                        .files()
                        .iter()
                        .find(|file| file.path() == path)
                        .expect("every file of a closure is loaded");
                    let copy = snapshot.path().join(path);
                    std::fs::create_dir_all(copy.parent().expect("a file's directory"))
                        .and_then(|()| std::fs::write(&copy, file.source()))
                        .unwrap_or_else(|error| panic!("{path}: {error}"));
                    json!({ "path": path, "sha256": file.source_sha256() })
                })
                .collect();
            json!({
                "id": case.id(),
                "path": case.path(),
                "closure": closure,
                "answer": answer(snapshot.path(), case.path(), limits),
            })
        })
        .collect();
    let fixture = json!({
        "schema": "zetesis-correctness-answers",
        "version": 2,
        "reference": format!("{VERSION}: --opt-mode=opt, then --opt-mode=enum,COST --models=0"),
        "batch": BATCH,
        "batch_sha256": corpus.batch_sha256(),
        "cases": cases,
    });
    println!("{}", serde_json::to_string_pretty(&fixture).expect("JSON"));
}

/// The complete optimal family of `path`, as the fixture records it.
fn answer(root: &Path, path: &str, limits: Limits) -> Value {
    // Exit codes: 10 satisfiable, 20 unsatisfiable, 30 optimum proved.
    let proof = report(&run_in(
        root,
        [
            "--outf=2",
            "--opt-mode=opt",
            "--models=0",
            "--warn=none",
            path,
        ],
        &[10, 20, 30],
        limits,
    ));
    assert_eq!(proof["Solver"].as_str(), Some(VERSION), "{path}");
    assert_eq!(
        proof["Models"]["More"].as_str(),
        Some("no"),
        "{path}: incomplete"
    );
    let cost = match proof["Result"].as_str() {
        Some("UNSATISFIABLE") => {
            return json!({ "satisfiable": false, "model_count": 0, "cost": null, "displays": [] });
        }
        Some("OPTIMUM FOUND") => Some(proof["Models"]["Costs"].clone()),
        Some("SATISFIABLE") => None,
        other => panic!("{path}: undecided result {other:?}"),
    };
    let mode = cost.as_ref().map_or_else(
        || "--opt-mode=ignore".to_owned(),
        |cost| {
            let levels: Vec<String> = cost
                .as_array()
                .expect("a cost vector")
                .iter()
                .map(ToString::to_string)
                .collect();
            format!("--opt-mode=enum,{}", levels.join(","))
        },
    );
    let family = report(&run_in(
        root,
        ["--outf=2", mode.as_str(), "--models=0", "--warn=none", path],
        &[10, 30],
        limits,
    ));
    assert_eq!(
        family["Models"]["More"].as_str(),
        Some("no"),
        "{path}: incomplete"
    );
    let mut displays: BTreeMap<Vec<String>, u64> = BTreeMap::new();
    let mut count = 0u64;
    for call in family["Call"].as_array().expect("clingo calls") {
        for witness in call["Witnesses"].as_array().into_iter().flatten() {
            if let Some(cost) = &cost {
                assert_eq!(&witness["Costs"], cost, "{path}: a model above the optimum");
            }
            let mut symbols: Vec<String> = witness["Value"]
                .as_array()
                .expect("a witness's symbols")
                .iter()
                .map(|symbol| symbol.as_str().expect("a symbol").to_owned())
                .collect();
            symbols.sort_unstable();
            *displays.entry(symbols).or_default() += 1;
            count += 1;
        }
    }
    assert_eq!(family["Models"]["Number"].as_u64(), Some(count), "{path}");
    json!({
        "satisfiable": true,
        "model_count": count,
        "cost": cost,
        "displays": displays
            .into_iter()
            .map(|(symbols, occurrences)| json!({ "symbols": symbols, "occurrences": occurrences }))
            .collect::<Vec<_>>(),
    })
}

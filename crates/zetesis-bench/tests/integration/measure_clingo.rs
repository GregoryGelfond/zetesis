//! `measure` reads the pinned clingo, run for real, through its reader.

use zetesis_bench::report::{Observation, Verdict};

use crate::support::measure::Repository;

/// A run file of one round whose one system is the clingo that `CLINGO`
/// names, expecting the pinned version.
fn clingo_run() -> String {
    let clingo = std::env::var("CLINGO").expect("CLINGO names the pinned clingo executable");
    let version = std::fs::read_to_string(
        zetesis_test_support::repository::root().join("validation/clingo-version"),
    )
    .unwrap();
    format!(
        "batch = \"b\"\nrounds = 1\n[[system]]\nname = \"clingo\"\n\
         command = ['{clingo}', \"{{program}}\", \"--models=0\", \"--opt-mode=optN\", \"--outf=2\"]\n\
         reads = \"clingo-json\"\nversion = ['{clingo}', \"--version\"]\n\
         expect_version = \"{}\"\n",
        version.trim()
    )
}

/// The number of answer sets an observation read, if it read a family.
fn answer_sets(observation: &Observation) -> Option<u64> {
    match &observation.verdict {
        Verdict::Read { family } => Some(family.answer_sets),
        _ => None,
    }
}

#[test]
#[ignore = "requires clingo: the pinned clingo's output and exit status are read as one family per case"]
fn the_pinned_clingo_is_read_on_every_case() {
    let repository = Repository::standard();
    let report = repository.measure(&clingo_run()).unwrap();
    let answer_sets: Vec<Option<u64>> = report.observations().iter().map(answer_sets).collect();
    // `a.` and the program that includes `f.` each have one answer set.
    assert_eq!(answer_sets, [Some(1), Some(1)]);
}

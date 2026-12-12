//! Opt-in clingo check of the correctness batch against its recorded contracts.

use std::time::Duration;

use zetesis_clingo_support as oracle;
use zetesis_test_support::repository;
use zetesis_validation::examples;

#[test]
#[ignore = "requires clingo: every correctness program satisfies its header contract"]
fn every_correctness_program_satisfies_its_contract_under_clingo() {
    let corpus = examples::load(
        &repository::root().canonicalize().unwrap(),
        examples::CORRECTNESS,
        examples::Limits::default(),
    )
    .unwrap();
    // The batch's profile, not a limit of this test, bounds each run.
    let profile = corpus.profile();
    let limits = oracle::Limits {
        timeout: Duration::from_secs(profile.process_timeout_seconds),
        max_output_bytes: profile.max_output_bytes,
    };
    let mut models = 0_u64;
    for case in corpus.cases() {
        let reported = oracle::answers(&oracle::run_in(
            corpus.root(),
            ["--models=0", "--outf=2", "--opt-mode=optN", case.path()],
            &oracle::DECIDED,
            limits,
        ));
        case.contract()
            .check(&reported)
            .unwrap_or_else(|error| panic!("{}: {error}", case.path()));
        models = models.checked_add(reported.model_count()).unwrap();
        println!(
            "pass: {} selected_models={} cost={:?}",
            case.path(),
            reported.model_count(),
            reported.cost()
        );
    }
    println!(
        "complete: {} cases, {models} selected models; displayed multiplicities, optimum ties, costs and typed contracts hold",
        corpus.cases().len()
    );
}

//! Real authored defaults cross the CLI and complete-display contract boundary.
use clap::Parser;
use zetesis_algebra::Cancellation;
use zetesis_cli::{Completion, Options, run_with_diagnostics};
use zetesis_test_support::repository::root;
use zetesis_validation::{
    answers::native_json,
    performance::{
        bundles,
        matrix::{NativeInvocation, Workload, WorkloadLimits},
        scalability,
    },
};

fn check(workload: &Workload) {
    check_source(&root().join(workload.entry()), workload);
}

/// A contributed workload's default, named by its manifest's directory under
/// `examples/` and solved from the corpus program the manifest names.
fn check_bundle(directory: &str) {
    let manifest = root()
        .join("examples")
        .join(directory)
        .join("manifest.json");
    let mut workloads = bundles::load(&manifest, WorkloadLimits::default()).unwrap();
    assert_eq!(workloads.len(), 1);
    let workload = workloads.pop().unwrap();
    check(&workload);
}

fn check_source(path: &std::path::Path, workload: &Workload) {
    // Exercise ordinary automatic admission with unchanged resource defaults.
    // The scalability profiles intentionally request complete eager grounding.
    let options = Options::try_parse_from([
        "zetesis",
        "--backend",
        "cpu",
        "--models",
        "0",
        "--json",
        "--time-limit",
        "60",
    ])
    .unwrap();
    let source = std::fs::read_to_string(path).unwrap();
    let mut output = Vec::new();
    let report = run_with_diagnostics(
        source,
        &options,
        &mut output,
        &mut Vec::new(),
        &Cancellation::default(),
    )
    .unwrap();
    assert_eq!(
        report.completion,
        Completion::Exhausted,
        "{}: {report:?}",
        workload.entry()
    );
    let answers = native_json::parse(&output, native_json::Limits::default())
        .unwrap()
        .reported_displays(8 * 1024 * 1024)
        .unwrap();
    workload.contract().unwrap().check(&answers).unwrap();
}

#[test]
fn default_scalability_sources_satisfy_complete_contracts() {
    for workload in scalability::defaults(&root(), WorkloadLimits::default()).unwrap() {
        check(&workload);
    }
}

#[test]
fn default_limits_admit_the_unique_einstein_assignment() {
    check(&scalability::einstein(&root(), WorkloadLimits::default()).unwrap());
}

#[test]
fn default_limits_admit_the_complete_sudoku_grid() {
    check(&scalability::sudoku(&root(), WorkloadLimits::default()).unwrap());
}

#[test]
fn two_qbf_default_satisfies_its_complete_contract() {
    // The corpus's first disjunctive program: every membership check runs the
    // proper-subset query over the candidate's frozen reduct.
    check_bundle("scalability/two-qbf");
}

#[test]
fn strategic_companies_default_satisfies_its_complete_contract() {
    // Disjunctive heads with control rules through strategic companies: every
    // candidate runs the proper-subset query over its frozen reduct.
    check_bundle("scalability/strategic-companies");
}

#[test]
fn two_qbf_parity_default_satisfies_its_complete_contract() {
    // One candidate's proper-subset query refutes a parity contradiction.
    check_bundle("scalability/two-qbf-parity");
}

#[test]
fn two_qbf_tseitin_default_satisfies_its_complete_contract() {
    // One candidate's proper-subset query refutes a Tseitin contradiction.
    check_bundle("scalability/two-qbf-tseitin");
}

#[test]
fn two_qbf_pigeonhole_default_satisfies_its_complete_contract() {
    // Every candidate's proper-subset query searches a pigeonhole core.
    check_bundle("scalability/two-qbf-pigeonhole");
}

#[test]
fn parity_tseitin_default_satisfies_its_complete_contract() {
    // Tseitin's parity formula with an odd total charge: no choice of edges
    // satisfies every vertex.
    check_bundle("scalability/parity-tseitin");
}

#[test]
fn parity_chain_default_satisfies_its_complete_contract() {
    // Two parity chains over the same inputs cannot have differing results.
    check_bundle("scalability/parity-chain");
}

#[test]
fn pigeonhole_clauses_default_satisfies_its_complete_contract() {
    // Five pigeons cannot occupy four holes alone, stated as clauses.
    check_bundle("scalability/pigeonhole-clauses");
}

#[test]
fn parity_mixed_default_satisfies_its_complete_contract() {
    // Random clauses cut the even subgraphs down to the complete family.
    check_bundle("scalability/parity-mixed");
}

#[test]
fn memory_override_reaches_the_explicit_solve_options() {
    use zetesis_cli::Invocation;
    let profile = scalability::profiles(Some(300_000_000))[0];
    let invocation = Invocation::try_parse_from(
        std::iter::once("zetesis".into())
            .chain(NativeInvocation::Solve.arguments(&profile))
            .chain(["-".into()]),
    )
    .unwrap();
    let Invocation::Solve(options) = invocation else {
        panic!("expected solve")
    };
    // Parsing the maintained invocation establishes that the optional profile
    // flag is accepted by the actual command, rather than only by a mock runner.
    assert_eq!(options.memory, 300_000_000);
}

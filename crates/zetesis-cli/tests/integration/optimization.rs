//! Objective ranking is subordinate to complete stable-model verification.

use clap::Parser;
use zetesis_algebra::Cancellation;
use zetesis_cli::{Completion, Options, Report, run_with_diagnostics};
use zetesis_validation::answers::{Limits, native_json};

fn solve(source: &str, arguments: &[&str]) -> (Report, String) {
    let options =
        Options::try_parse_from(["zetesis"].into_iter().chain(arguments.iter().copied())).unwrap();
    let mut output = Vec::new();
    let report = run_with_diagnostics(
        source.into(),
        &options,
        &mut output,
        &mut Vec::new(),
        &Cancellation::default(),
    )
    .unwrap();
    (report, String::from_utf8(output).unwrap())
}

fn bounded(
    source: &str,
    arguments: &[&str],
    change: impl FnOnce(&mut zetesis_cli::SolveConfig),
) -> (Report, String) {
    let options =
        Options::try_parse_from(["zetesis"].into_iter().chain(arguments.iter().copied())).unwrap();
    let mut config = zetesis_cli::PublicationConfig::from(&options);
    change(&mut config.solve);
    let mut output = Vec::new();
    let report = crate::support::prepared::human(
        source,
        &config,
        &mut output,
        &mut Vec::new(),
        &Cancellation::default(),
    )
    .unwrap();
    (report, String::from_utf8(output).unwrap())
}

#[test]
fn default_request_proves_optimum_before_returning_one_model() {
    let (report, text) = solve("1 {a;b} 1. #minimize { 5,a:a; 2,b:b }.", &[]);
    assert_eq!(report.completion, Completion::Exhausted);
    assert_eq!(report.models, 1);
    let optimum = report.optimization.unwrap();
    assert_eq!(optimum.score.costs(), &[(0, 2)]);
    assert_eq!(optimum.tied_models, 1);
    assert!(text.contains("Answer: 1\nb\nOptimization: 2\n"), "{text}");
    assert!(text.contains("OPTIMUM FOUND\nModels:"));
    // One worker reaches b first and the bound then prunes a; several
    // workers may decide both leaves before the bound reaches them.
    let (pruned, _) = solve(
        "1 {a;b} 1. #minimize { 5,a:a; 2,b:b }.",
        &["--workers", "1"],
    );
    let pruned_optimum = pruned.optimization.unwrap();
    assert_eq!(pruned_optimum.score.costs(), &[(0, 2)]);
    assert_eq!(pruned_optimum.scored_models, 1);
    assert_eq!(
        pruned
            .countermodel_statistics
            .unwrap()
            .candidate_restrictions,
        1
    );
    let (unpruned, _) = bounded("1 {a;b} 1. #minimize { 5,a:a; 2,b:b }.", &[], |config| {
        config.max_objective_bound_work = 0;
    });
    assert_eq!(unpruned.optimization.unwrap().scored_models, 2);
}

/// Four stable models, which `#show.` displays alike; two tie at the optimum.
const HIDDEN_TIES: &str = "{hidden}. {a}. #show. #minimize { -1@2,a:a; 0@7,z:hidden }.";

#[test]
fn all_optimal_hidden_models_retain_multiplicity_and_fixed_priorities() {
    // The bound keeps every tie, and a tie is known only once it is scored,
    // so these hold for any schedule of the workers; how many dominated
    // models are scored does not.
    let (all, text) = solve(HIDDEN_TIES, &["--models", "0"]);
    assert_eq!(all.completion, Completion::Exhausted);
    assert_eq!(all.models, 2);
    let best = all.optimization.unwrap();
    assert_eq!(best.score.costs(), &[(7, 0), (2, -1)]);
    assert_eq!(best.tied_models, 2);
    assert!(best.scored_models >= best.tied_models);
    assert_eq!(text.matches("Optimization: 0 -1\n").count(), 2);
}

#[test]
fn one_requested_answer_proves_the_optimum_without_counting_its_ties() {
    // The default bounds one requested answer strictly: a tie of the proved
    // optimum is pruned, so the number of ties is not established.
    let (one, text) = solve(HIDDEN_TIES, &[]);
    assert_eq!(one.completion, Completion::Exhausted);
    assert_eq!(one.models, 1);
    let best = one.optimization.unwrap();
    assert_eq!(best.score.costs(), &[(7, 0), (2, -1)]);
    assert!(best.ties_pruned);
    assert!(text.contains("OPTIMUM FOUND\nModels: 1\n"), "{text}");
}

#[test]
fn the_inclusive_schedule_counts_every_tie_of_one_requested_answer() {
    let (one, _) = bounded(HIDDEN_TIES, &[], |config| {
        config.optimum_search = zetesis_cli::OptimumSearch::Inclusive;
    });
    assert_eq!(one.models, 1);
    let best = one.optimization.unwrap();
    assert_eq!(best.tied_models, 2);
    assert!(!best.ties_pruned);
}

#[test]
fn every_hidden_model_is_scored_without_bound_pruning() {
    // With pruning, a dominated model goes unscored when another worker's
    // incumbent bound reaches it first. Without it, every stable model is
    // scored exactly once, identical displays included.
    let (all, _) = bounded(HIDDEN_TIES, &["--models", "0"], |config| {
        config.max_objective_bound_work = 0;
    });
    assert_eq!(all.optimization.unwrap().scored_models, 4);
}

#[test]
fn objective_keys_deduplicate_globally_and_constraints_never_supply_support() {
    let (report, _) = solve(
        "a. #minimize { 3,k:a; 3,k:a; 4,k:a; 3,j:a }. #minimize { 3,k:a }.",
        &[],
    );
    assert_eq!(report.optimization.unwrap().score.costs(), &[(0, 10)]);
    let (report, text) = solve("1 {a:a} 1. #minimize { -10,k:a }.", &[]);
    assert_eq!(report.completion, Completion::Exhausted);
    assert_eq!(report.models, 0);
    assert!(report.optimization.is_none());
    assert!(text.contains("UNSATISFIABLE"));
    assert!(!text.contains("OPTIMUM FOUND"));
}

#[test]
fn absent_objectives_and_present_zero_cost_remain_distinct() {
    let (absent, text) = solve("a :- a. #minimize { 3,k:a }.", &["--models", "0"]);
    assert!(absent.optimization.is_none());
    assert!(!text.contains("Optimization:"));
    assert!(text.contains("SATISFIABLE\nModels:"));
    let (present, text) = solve("a. #minimize { 0,k:a }.", &[]);
    assert_eq!(present.optimization.unwrap().score.costs(), &[(0, 0)]);
    assert!(text.contains("Optimization: 0\n"));
}

#[test]
fn every_objective_and_incumbent_bound_is_incomplete_never_optimal() {
    let source = "{a}. #minimize { 0,k:a }.";
    let limits: [fn(&mut zetesis_cli::SolveConfig); 8] = [
        |config| config.max_objective_work = 0,
        |config| config.max_objective_bindings = 0,
        |config| config.max_objective_keys = 0,
        |config| config.max_objective_key_bytes = 0,
        |config| config.max_optimal_models = 0,
        |config| config.max_optimal_atoms = 0,
        |config| config.max_optimal_bytes = 0,
        |config| config.max_candidates = 1,
    ];
    for (index, limit) in limits.into_iter().enumerate() {
        let (report, text) = bounded(source, &["--models", "0"], limit);
        assert_eq!(
            report.completion,
            Completion::Interrupted,
            "limit {index}: {text}"
        );
        assert!(text.contains("INCOMPLETE:"));
        assert!(!text.contains("OPTIMUM FOUND"));
        assert!(!text.contains("UNSATISFIABLE"));
    }
}

#[test]
fn incumbent_bounds_preserve_all_optimal_models_and_lexicographic_costs() {
    for source in [
        "{a;b;c}. #minimize { 2@9,k:a; -3@1,j:b; 1@1,c:c }.",
        "{a;b;hidden}. #minimize { -2@1,k:a; -2@1,k:b }. #show.",
        "{a;b;c}. #minimize { 2,k:a; 2,k:b; -1,j:c }. #minimize { 2,k:c }.",
        "d(1..3). {a(X):d(X)}. #minimize { X,k:a(X); 0@7,z:d(1) }.",
        "{a;b}. r :- a. r :- b. #minimize { 1,k:r }.",
        "{a;b}. #minimize { 0,k:a; 0,j:b }.",
    ] {
        let (pruned, output) = solve(source, &["--models", "0"]);
        let (unpruned, baseline) = bounded(source, &["--models", "0"], |config| {
            config.max_objective_bound_work = 0;
        });
        assert_eq!(
            pruned.completion,
            Completion::Exhausted,
            "{source}: {output}"
        );
        assert_eq!(unpruned.completion, Completion::Exhausted);
        assert_eq!(
            answer_records(&output),
            answer_records(&baseline),
            "{source}"
        );
        let best = pruned.optimization.unwrap();
        let expected = unpruned.optimization.unwrap();
        assert_eq!(best.score, expected.score, "{source}");
        assert_eq!(best.tied_models, expected.tied_models, "{source}");
        // Pruning skips dominated models but scores every tie.
        assert!(best.scored_models <= expected.scored_models, "{source}");
        assert!(best.scored_models >= best.tied_models, "{source}");
        assert!(
            pruned
                .countermodel_statistics
                .unwrap()
                .candidate_restrictions
                > 0
        );
    }
}

#[test]
fn refused_optional_bound_preserves_exact_unpruned_completion() {
    let source = "1 {a;b} 1. #minimize { 5,a:a; 2,b:b }.";
    let (report, output) = bounded(source, &["--models", "0"], |config| {
        config.max_objective_bound_work = 1;
    });
    let (baseline, expected) = bounded(source, &["--models", "0"], |config| {
        config.max_objective_bound_work = 0;
    });
    assert_eq!(report.completion, Completion::Exhausted);
    assert_eq!(answer_records(&output), answer_records(&expected));
    assert_eq!(
        report.optimization.unwrap().score,
        baseline.optimization.unwrap().score
    );
    assert_eq!(
        report
            .countermodel_statistics
            .unwrap()
            .candidate_restrictions,
        0
    );
}

fn answer_records(text: &str) -> Vec<(&str, &str)> {
    let mut records = Vec::new();
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        if line.starts_with("Answer:") {
            let atoms = lines.next().unwrap();
            let cost = lines.next().unwrap();
            assert!(cost.starts_with("Optimization:"));
            records.push((atoms, cost));
        }
    }
    records.sort_unstable();
    records
}

/// Three of the six pairs tie at the optimum, cost two; the others cost three.
const PAIRS: &str = "2 { p(1..4) } 2. w(1,1). w(2,1). w(3,1). w(4,2).
#minimize { W,X : p(X), w(X,W) }.";

/// One CPU worker, whose candidate order is fixed, so that a candidate limit
/// falls in a chosen pass.
const SERIAL: [&str; 4] = ["--backend", "cpu", "--workers", "1"];

/// The candidates a strict search for one answer checks, all in its one pass.
fn strict_candidates() -> u64 {
    let (one, _) = bounded(PAIRS, &SERIAL, |config| {
        config.optimum_search = zetesis_cli::OptimumSearch::StrictForOneAnswer;
    });
    assert_eq!(one.completion, Completion::Exhausted);
    one.checked
}

/// Every optimal answer under the tie-pass schedule, within a candidate limit
/// that the strict pass fits and the tie pass exceeds.
fn tie_pass_cut_short(config: &mut zetesis_cli::SolveConfig, strict: u64) {
    config.optimum_search = zetesis_cli::OptimumSearch::StrictWithTiePass;
    config.models = 0;
    config.max_candidates = strict + 1;
}

#[test]
fn a_stopped_tie_pass_reports_its_proved_optimum_to_people() {
    let strict = strict_candidates();
    let (report, text) = bounded(PAIRS, &SERIAL, |config| {
        tie_pass_cut_short(config, strict);
    });
    assert_eq!(report.completion, Completion::Interrupted);
    assert!(report.optimum_proved);
    assert!(text.contains("INCOMPLETE: "), "{text}");
    assert!(
        text.contains("Optimum proved; optimal family incomplete\n"),
        "{text}"
    );
    assert!(!text.contains("OPTIMUM FOUND"), "{text}");
}

/// The JSON document of a run whose strict pass proved the optimum and
/// whose tie pass a candidate limit then stopped.
fn stopped_tie_pass_document() -> Vec<u8> {
    let strict = strict_candidates();
    let options = Options::try_parse_from(["zetesis"].into_iter().chain(SERIAL)).unwrap();
    let mut config = zetesis_cli::PublicationConfig::from(&options);
    tie_pass_cut_short(&mut config.solve, strict);
    crate::support::prepared::json(PAIRS, &options, &config)
}

#[test]
fn a_stopped_tie_pass_reports_its_proved_optimum_in_json() {
    let document: serde_json::Value = serde_json::from_slice(&stopped_tie_pass_document()).unwrap();
    let outcome = &document["outcome"];
    assert_eq!(outcome["status"], "incomplete");
    assert_eq!(outcome["coverage"], "partial");
    assert_eq!(outcome["optimization"]["optimal"], true);
    assert!(outcome["interruption"].is_object(), "{outcome}");
}

// The bench reads the document of a stopped run through this reader.
#[test]
fn a_stopped_tie_pass_document_is_read_as_its_stop() {
    let stop = native_json::stopped(&stopped_tie_pass_document(), Limits::default());
    assert_eq!(
        stop.unwrap(),
        native_json::Stopped::Interrupted {
            code: "candidate_limit".into()
        }
    );
}

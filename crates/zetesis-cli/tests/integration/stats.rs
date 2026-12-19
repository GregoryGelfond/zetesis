//! Opt-in stderr statistics preserve answer records and truthful completion.

use std::io;
use std::path::PathBuf;

use crate::support::human::before_timing;
use crate::support::options::serial;
use clap::Parser;
use zetesis_algebra::Cancellation;
use zetesis_cli::{
    Completion, Options, Report, RunError, run_bundle_with_diagnostics, run_with_diagnostics,
};
use zetesis_test_support::io::BoundedWriter;
use zetesis_themelios::{BundleLimits, SourceBundle};

fn options(arguments: &[&str]) -> Options {
    let mut options = serial(arguments);
    options.statistics_view = zetesis_cli::StatisticsView::Records;
    options
}

fn solve(source: &str, options: &Options) -> (Report, Vec<u8>, String) {
    let mut output = Vec::new();
    let mut diagnostics = Vec::new();
    let report = run_with_diagnostics(
        source.into(),
        options,
        &mut output,
        &mut diagnostics,
        &Cancellation::default(),
    )
    .unwrap();
    (report, output, String::from_utf8(diagnostics).unwrap())
}

#[test]
fn statistics_report_memory_derived_storage() {
    for memory in [64 * 1024 * 1024, 128 * 1024 * 1024] {
        let mut configured = options(&["--stats", "--oracle", "countermodel"]);
        configured.memory = memory;
        let resources = zetesis_solve::Resources::new(memory, configured.workers);
        let formula = resources.formula_limits();
        let (_, _, diagnostics) = solve("a.", &configured);
        assert!(
            diagnostics.contains("no cumulative operation budget"),
            "{diagnostics}"
        );
        assert!(
            diagnostics.contains(&format!(
                "support bytes={}; formula nodes={}; formula operands={}",
                formula.max_support_bytes, formula.theory.max_nodes, formula.theory.max_operands,
            )),
            "{diagnostics}"
        );
        assert!(!diagnostics.contains("formula profile ceilings:"));
    }
}

fn regions_statistics() -> String {
    let (_, _, text) = solve("a | b.", &options(&["--stats", "--oracle", "countermodel"]));
    text
}

#[test]
fn statistics_report_the_regions_the_search_visited() {
    let text = regions_statistics();
    assert!(
        text.contains("  requested: backend=cpu; oracle=countermodel; grounder=auto\n"),
        "{text}"
    );
    assert!(text.contains("candidate regions: visited="), "{text}");
    assert!(text.contains("; leaves=2; propagations="), "{text}");
}

#[test]
fn statistics_report_the_parallel_walks_workers_under_its_regions() {
    let mut configured = options(&["--stats", "--oracle", "countermodel"]);
    // Three threads: the coordinator and two walkers.
    configured.workers = std::num::NonZeroUsize::new(3).unwrap();
    let (report, _, text) = solve("a | b.", &configured);
    let regions = report.countermodel_statistics.unwrap().regions.unwrap();
    assert_eq!(
        regions.counts.leaves, 2,
        "both candidate leaves were visited"
    );
    let workers = regions.workers.unwrap();
    let threshold = workers.engagement_work.unwrap();
    // So small a walk ends below the default threshold, on the calling thread.
    let zetesis_stable::RegionWalkEngagement::Unengaged {
        elapsed,
        walking,
        work,
    } = workers.engagement
    else {
        panic!("so small a walk engaged: {:?}", workers.engagement);
    };
    let line = format!(
        "    workers: configured=2; engagement_work={threshold}; engagement=unengaged; elapsed_ns={}; walking_ns={}; coordinator_work={work}\n",
        elapsed.as_nanos(),
        walking.as_nanos()
    );
    let division = workers.query_division;
    let line = format!(
        "{line}    query division: division=when idle; published={}; served={}; stolen={}; servers={}; peak served={}\n",
        division.published,
        division.served,
        division.stolen,
        division.servers,
        division.peak_served,
    );
    let generator = regions.generator_order;
    let generator_line = format!(
        "  candidate generator order: status={}; preparation work={}; peak bytes={}; retained bytes={} (work included in reading work)\n",
        generator.status.label(),
        generator.work,
        generator.peak_bytes,
        generator.retained_bytes,
    );
    assert!(
        text.contains(&format!(
            "(included in search work)\n{generator_line}{line}"
        )),
        "{text}"
    );
}

#[test]
fn statistics_report_the_coordinators_work_when_the_walk_engages() {
    let mut configured = options(&["--stats", "--oracle", "countermodel"]);
    configured.workers = std::num::NonZeroUsize::new(3).unwrap();
    // Ten independent choices: the coordinator passes the default threshold.
    let (report, _, text) = solve("{a;b;c;d;e;f;g;h;i;j}.", &configured);
    let regions = report.countermodel_statistics.unwrap().regions.unwrap();
    let workers = regions.workers.unwrap();
    let threshold = workers.engagement_work.unwrap();
    let zetesis_stable::RegionWalkEngagement::Engaged {
        after,
        walking,
        work,
        launched,
        spawn,
    } = workers.engagement
    else {
        panic!(
            "the walk ended below its threshold: {:?}",
            workers.engagement
        );
    };
    let line = format!(
        "    workers: configured=2; engagement_work={threshold}; engagement=engaged; engaged_after_ns={}; walking_ns={}; coordinator_work={work}; launched={launched}; spawn_ns={}\n",
        after.as_nanos(),
        walking.as_nanos(),
        spawn.as_nanos()
    );
    assert!(text.contains(&line), "{text}");
}

#[test]
fn statistics_report_the_support_cut_in_place_of_the_disjunctive_certificate() {
    let text = regions_statistics();
    assert!(
        text.contains("support cut=applied; reading work="),
        "{text}"
    );
    assert!(!text.contains("necessary disjunctive support:"), "{text}");
}

#[test]
fn requested_statistics_use_accepted_policy_spelling() {
    for backend in ["cpu"] {
        for oracle in ["auto", "countermodel"] {
            let mut configured = Options::try_parse_from([
                "zetesis",
                "--stats",
                "--workers",
                "1",
                "--models",
                "0",
                "--backend",
                backend,
                "--oracle",
                oracle,
            ])
            .unwrap();
            configured.statistics_view = zetesis_cli::StatisticsView::Records;
            let (_, _, diagnostics) = solve("a.", &configured);
            assert!(
                diagnostics.contains(&format!(
                    "requested: backend={backend}; oracle={oracle}; grounder=auto"
                )),
                "{diagnostics}"
            );
        }
    }
}

#[test]
fn solver_statistics_are_never_silently_discarded_by_the_device_command() {
    let file = Options::try_parse_from(["zetesis", "--stats", "devices"]).unwrap();
    assert!(file.stats);
    assert_eq!(file.command, None);
    assert_eq!(file.input, PathBuf::from("devices"));
    let inventory = Options::try_parse_from(["zetesis", "devices"]).unwrap();
    assert_eq!(inventory.command, Some(zetesis_cli::Command::Devices));
    assert!(Options::try_parse_from(["zetesis", "devices", "--stats"]).is_err());
}

#[test]
fn statistics_flag_is_opt_in_and_preserves_each_supported_cpu_answer_path() {
    assert!(!options(&[]).stats);
    assert!(options(&["--stats"]).stats);
    assert!(Options::try_parse_from(["zetesis", "--stats=false"]).is_err());
    for (source, arguments, effective) in [
        (
            "p.",
            vec!["--grounder", "lazy"],
            "oracle=positive-consequences; grounder=hybrid",
        ),
        (
            "p.",
            vec!["--grounder", "eager"],
            "oracle=positive-consequences; grounder=eager",
        ),
        (
            "{p}.",
            vec!["--grounder", "eager"],
            "oracle=tight-support; grounder=eager",
        ),
        // A tight disjunction is head-cycle-free: shifted tight support.
        ("a | b.", vec![], "oracle=tight-support; grounder=eager"),
        // Not head-cycle-free: countermodel (exact reduct) membership.
        (
            "a | b. a :- b. b :- a.",
            vec![],
            "oracle=countermodel; grounder=eager",
        ),
        (
            "{a;b}. #maximize{2,a:a;1,b:b}.",
            vec![],
            "oracle=tight-support; grounder=eager",
        ),
    ] {
        let mut configured = options(&arguments);
        let (baseline, expected, ordinary) = solve(source, &configured);
        assert!(!ordinary.contains("Statistics:"));
        configured.stats = true;
        let (report, output, diagnostics) = solve(source, &configured);
        assert_eq!(
            before_timing(std::str::from_utf8(&output).unwrap()),
            before_timing(std::str::from_utf8(&expected).unwrap())
        );
        assert_eq!(report.completion, baseline.completion);
        assert_eq!(report.models, baseline.models);
        assert!(diagnostics.starts_with(&ordinary));
        assert!(diagnostics.contains(effective), "{diagnostics}");
        assert!(diagnostics.contains("configured: workers=1; batch=64; displayed models=0"));
        assert!(diagnostics.contains("completion: exhausted"));
        assert!(diagnostics.contains(&format!("GPU compiled={}", cfg!(feature = "gpu"))));
        let timing = diagnostics
            .lines()
            .find(|line| line.starts_with("  driver wall time:"))
            .unwrap();
        let milliseconds: f64 = timing.split_whitespace().nth(3).unwrap().parse().unwrap();
        assert!(milliseconds.is_finite() && milliseconds >= 0.0);
        // Every path is a formula route, so each reports the regions its walk
        // visited.
        assert!(report.countermodel_statistics.is_some());
        assert!(
            diagnostics.contains("candidate regions: visited="),
            "{diagnostics}"
        );
        if source.contains("#maximize") {
            assert!(diagnostics.contains("objective: optimal; costs(priority,value)=[(0, -3)]"));
            assert!(diagnostics.contains("candidate restrictions="));
        }
    }
}

#[test]
fn cancellation_and_source_refusal_have_unavailable_execution_not_zero_work() {
    let options = options(&["--stats", "--oracle", "countermodel"]);
    let cancellation = Cancellation::default();
    cancellation.cancel();
    let mut diagnostics = Vec::new();
    let report = run_with_diagnostics(
        "p(.".into(),
        &options,
        &mut io::sink(),
        &mut diagnostics,
        &cancellation,
    )
    .unwrap();
    assert_eq!(report.completion, Completion::Interrupted);
    assert!(report.countermodel_statistics.is_none());
    let text = String::from_utf8(diagnostics).unwrap();
    assert!(text.contains("effective execution: unavailable (stopped before execution counters)"));
    // No search ran, so no search work is stated, not even zero.
    assert!(!text.contains("Reduct search:"), "{text}");
    let mut diagnostics = Vec::new();
    let mut output = Vec::new();
    let error = run_with_diagnostics(
        "p(.".into(),
        &options,
        &mut output,
        &mut diagnostics,
        &Cancellation::default(),
    )
    .unwrap_err();
    assert!(matches!(error, RunError::FormulaAdmission(_)));
    let text = String::from_utf8(diagnostics).unwrap();
    assert!(text.contains("status: failed; completion=unavailable"));
    assert!(text.contains("effective execution: unavailable; counters=unavailable"));
    assert!(!text.contains("completion: exhausted"));
    assert!(!std::str::from_utf8(&output).unwrap().contains("Answer:"));
}

#[test]
fn automatic_execution_reports_cpu() {
    let mut options = Options::try_parse_from(["zetesis", "--stats", "--workers", "1"]).unwrap();
    options.statistics_view = zetesis_cli::StatisticsView::Records;
    let (_, _, text) = solve("p.", &options);
    assert!(
        text.contains("effective execution: backend=cpu; operation=direct source evaluation"),
        "{text}"
    );
    assert!(!text.contains("backend=untracked"));
}

#[test]
fn source_json_is_accepted_by_canonical_telemetry() {
    use zetesis_validation::{
        performance::matrix::{DeviceWork, Observation, Procedure},
        selected::{Grounder, NativeExecution},
    };

    let request = NativeExecution {
        grounder: Grounder::Auto,
        ..NativeExecution::default()
    };
    let configured = options(&["--json", "--stats", "--grounder", "auto"]);
    for (source, models) in [
        ("a. b :- a.", 1),
        ("a. :- a.", 0),
        (
            include_str!("../../../../corpus/standalone/prime-sieve/variant-01.lp"),
            1,
        ),
    ] {
        let (report, output, diagnostics) = solve(source, &configured);
        assert_eq!(report.completion, Completion::Exhausted);
        assert_eq!(report.models, models);
        let receipt = report.source_evaluation.unwrap();
        let document: serde_json::Value = serde_json::from_slice(&output).unwrap();
        let stats = &document["statistics"];
        for field in [
            "execution",
            "hybrid_execution",
            "terminal_execution",
            "search",
        ] {
            assert_eq!(stats.get(field), Some(&serde_json::Value::Null), "{field}");
        }
        for field in [
            "lazy_execution",
            "shared_execution",
            "closure_execution",
            "query_execution",
            "candidate_restrictions",
        ] {
            assert!(stats.get(field).is_none(), "{field}");
        }
        // Observe the actual bytes' parsed document and diagnostics without
        // inserting fields or replacing the producer's measurements.
        let observed =
            Observation::from_statistics(&document, diagnostics.as_bytes(), request).unwrap();
        assert_eq!(observed.execution.procedure, Procedure::AcyclicSource);
        assert!(matches!(observed.execution.device, DeviceWork::Cpu));
        let decoded = observed.source_evaluation.unwrap();
        assert_eq!(decoded.work, receipt.work);
        assert_eq!(decoded.substitutions, receipt.substitutions);
    }
}

#[test]
fn bundled_sources_use_the_same_statistics_boundary_without_rewriting_stdout() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/correctness/excerpts/shortest-path-reachable.lp");
    let mut configured = options(&[]);
    let mut baseline = Vec::new();
    let first = run_bundle_with_diagnostics(
        SourceBundle::load(&path, BundleLimits::default()).unwrap(),
        &configured,
        &mut baseline,
        &mut io::sink(),
        &Cancellation::default(),
    )
    .unwrap();
    configured.stats = true;
    let mut output = Vec::new();
    let mut diagnostics = Vec::new();
    let report = run_bundle_with_diagnostics(
        SourceBundle::load(&path, BundleLimits::default()).unwrap(),
        &configured,
        &mut output,
        &mut diagnostics,
        &Cancellation::default(),
    )
    .unwrap();
    assert_eq!(
        before_timing(std::str::from_utf8(&output).unwrap()),
        before_timing(std::str::from_utf8(&baseline).unwrap())
    );
    assert_eq!(report.models, first.models);
    assert_eq!(report.completion, first.completion);
    let text = String::from_utf8(diagnostics).unwrap();
    assert_eq!(text.matches("Statistics: zetesis").count(), 1);
    assert!(text.contains("excludes source loading and statistics"));
}

#[test]
fn statistics_writer_failure_is_a_typed_error_with_the_exact_written_prefix() {
    let options = options(&["--stats"]);
    let (_, expected_output, text) = solve("p.", &options);
    let start = text.find("Statistics: zetesis").unwrap();
    for capacity in [start, start + "Statistics: zetesis".len()] {
        let mut diagnostics = BoundedWriter::new(capacity);
        let mut output = Vec::new();
        let error = run_with_diagnostics(
            "p.".into(),
            &options,
            &mut output,
            &mut diagnostics,
            &Cancellation::default(),
        )
        .unwrap_err();
        let RunError::Output(error) = error else {
            panic!("expected statistics write failure: {error}");
        };
        assert_eq!(error.kind(), io::ErrorKind::BrokenPipe);
        assert_eq!(diagnostics.bytes(), &text.as_bytes()[..capacity]);
        assert_eq!(
            before_timing(std::str::from_utf8(&output).unwrap()),
            before_timing(std::str::from_utf8(&expected_output).unwrap()),
            "completed answers and status remain byte-identical if later statistics fail"
        );
    }
}

#[test]
fn the_storage_line_states_both_device_batch_ceilings() {
    // A 2 GiB allowance: a thirty-second for device batches, a sixteenth for
    // the tight support batch.
    let (_, _, text) = solve("{a}.", &options(&["--stats", "--memory", "2147483648"]));
    assert!(
        text.contains("; batch bytes=67108864; tight batch bytes=134217728\n"),
        "{text}"
    );
}

#[test]
fn the_regions_of_independent_pairs_are_the_answers() {
    // Deciding out(i) decides in(i), and two adjacent in atoms are refuted
    // by the edge constraint when a region's narrowing reads it: the
    // regions' leaves are the thirteen independent sets of the path, each
    // checked once.
    let (report, _, diagnostics) = solve(
        "node(1..5). edge(1,2). edge(2,3). edge(3,4). edge(4,5). \
         in(X) :- node(X), not out(X). out(X) :- node(X), not in(X). :- edge(X,Y), in(X), in(Y).",
        &options(&["--stats"]),
    );
    assert_eq!(report.models, 13);
    assert_eq!(report.checked, 13, "{diagnostics}");
    assert!(
        diagnostics.contains("candidate regions: visited=") && diagnostics.contains("; leaves=13;"),
        "{diagnostics}"
    );
}

#[test]
fn arithmetic_root_refutation_reports_no_visited_region() {
    // Checked preparation absorbs before traversal or membership setup.
    let (report, _, text) = solve("{a}. p. :- p.", &options(&["--stats"]));
    assert_eq!(report.models, 0);
    assert_eq!(report.completion, Completion::Exhausted);
    let statistics = report.countermodel_statistics.unwrap();
    let regions = statistics.regions.unwrap();
    assert_eq!(
        regions.parity.status,
        zetesis_ferraris::PreparationStatus::Prepared
    );
    assert!(regions.parity.root_refuted);
    assert_eq!(regions.counts.regions, 0);
    assert_eq!(regions.counts.refuted, 0);
    assert_eq!(statistics.candidates, 0);
    assert_eq!(statistics.countermodel_queries, 0);
    assert_eq!(statistics.search.decisions, 0);
    assert_eq!(
        text.matches("candidate regions: visited=0; refuted=0; leaves=0;")
            .count(),
        1,
        "{text}"
    );
    assert!(
        text.contains("candidate parity: status=prepared;"),
        "{text}"
    );
    assert!(text.contains("root refuted=true;"), "{text}");
    assert!(text.contains(" 0 classical candidates,"), "{text}");
}

#[test]
fn a_walk_root_refutation_reports_one_refuted_region() {
    // Choices keep all nine atoms in the grounded positive constraint.
    // Separate constraints force them true: arithmetic seeds those units, but
    // the nine-atom constraint is refuted only by the first narrowing call.
    let (report, _, text) = solve(
        "{p(1..9)}. :- not p(X), X=1..9. :- p(1),p(2),p(3),p(4),p(5),p(6),p(7),p(8),p(9). {a}.",
        &options(&["--stats"]),
    );
    assert_eq!(report.models, 0);
    assert_eq!(report.completion, Completion::Exhausted);
    let statistics = report.countermodel_statistics.unwrap();
    let regions = statistics.regions.unwrap();
    assert!(!regions.parity.root_refuted);
    assert!(!regions.cardinality.root_refuted);
    assert_eq!(regions.counts.regions, 1);
    assert_eq!(regions.counts.refuted, 1);
    assert_eq!(statistics.candidates, 0);
    assert_eq!(statistics.countermodel_queries, 0);
    assert_eq!(
        text.matches("candidate regions: visited=1; refuted=1; leaves=0;")
            .count(),
        1,
        "{text}"
    );
    assert!(text.contains(" 0 classical candidates,"), "{text}");
}

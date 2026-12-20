//! Ordinary formula invocations select the hybrid before answer-set publication.

use crate::support::options::enumerating;
use zetesis_algebra::Cancellation;
use zetesis_cli::{Completion, RunError, run_with_diagnostics};

mod formula_records;

mod head_element_sources;

use crate::support::projected_conditional_sources;

use crate::support::logical_extremum_sources;

#[cfg(feature = "gpu")]
use crate::support::contribution_sources;

#[cfg(feature = "gpu")]
use crate::support::bound_priority_sources;

#[cfg(feature = "gpu")]
use crate::support::count_objective_sources;
#[cfg(feature = "gpu")]
use crate::support::finite_carrier_sources;
#[cfg(feature = "gpu")]
use crate::support::language_value_sources;
#[cfg(feature = "gpu")]
use crate::support::physical_backend;

fn options(arguments: &[&str]) -> zetesis_cli::Options {
    let mut options = enumerating(arguments);
    options.statistics_view = zetesis_cli::StatisticsView::Records;
    options
}

fn cpu_output(source: &str, json: bool) -> Vec<u8> {
    let mut configuration = options(&["--backend", "cpu"]);
    configuration.json = json;
    let mut output = Vec::new();
    let report = run_with_diagnostics(
        source.into(),
        &configuration,
        &mut output,
        &mut Vec::new(),
        &Cancellation::default(),
    )
    .unwrap();
    assert_eq!(
        report.completion,
        Completion::Exhausted,
        "{source}: {report:?}"
    );
    output
}

/// Compare the complete answer family of a source with no objective.
fn assert_answer_family(source: &str, answers: Vec<Vec<zetesis_core::Atom>>) {
    let mut expected: Vec<_> = answers
        .into_iter()
        .map(|mut atoms| {
            atoms.sort();
            (atoms, None)
        })
        .collect();
    expected.sort();
    assert_eq!(
        formula_records::full_records(&cpu_output(source, true)),
        expected,
        "{source}"
    );
}

#[test]
fn complete_records_distinguish_hidden_atoms() {
    let left = "visible. hidden(left). #show visible/0.";
    let right = "visible. hidden(right). #show visible/0.";
    // Identical displayed records cannot certify the hidden model identity.
    assert_eq!(
        formula_records::displayed_records(&cpu_output(left, false)),
        formula_records::displayed_records(&cpu_output(right, false))
    );
    assert_ne!(
        formula_records::full_records(&cpu_output(left, true)),
        formula_records::full_records(&cpu_output(right, true))
    );
}

#[test]
fn complete_records_preserve_objective_presence() {
    let absent = formula_records::full_records(&cpu_output("a. #show.", true));
    let present = formula_records::full_records(&cpu_output("a. #show. #minimize{0@3}.", true));
    assert_eq!(absent.len(), 1);
    assert_eq!(present.len(), 1);
    assert_eq!(absent[0].0, present[0].0);
    assert_eq!(absent[0].1, None);
    assert_eq!(present[0].1, Some(vec![(3, 0)]));
}

#[test]
fn capacity_fixture_uses_a_prepared_projection() {
    let source = include_str!("../fixtures/shared-preparation/unit_capacity.lp");
    let admitted = zetesis_reference_support::formula(source);
    assert!(zetesis_ferraris::Narrower::new(admitted.theory()).capacity_index_bytes() > 0);
}

#[test]
fn head_elements_preserve_complete_source_answers() {
    use zetesis_core::{Atom, Predicate, Value};

    let atom = |name| Atom::new(Predicate::new(name, 0).unwrap(), Vec::new()).unwrap();
    let a = atom("a");
    let b = atom("b");
    let d =
        |number| Atom::new(Predicate::new("d", 1).unwrap(), vec![Value::Number(number)]).unwrap();
    let expected = [
        vec![vec![a.clone()], vec![b.clone()], vec![a.clone(), b.clone()]],
        vec![vec![a.clone()]],
        vec![vec![], vec![a.clone()]],
        vec![vec![a.clone()]],
        vec![vec![d(1), d(2)]],
        vec![vec![a.clone()], vec![b]],
        vec![vec![], vec![a.clone()]],
        vec![vec![]],
        vec![],
        vec![vec![], vec![a.clone()]],
        vec![vec![]],
        vec![vec![a.clone()]],
        vec![],
        vec![vec![]],
        vec![vec![d(1), d(2)]],
        vec![vec![], vec![a.clone()]],
        vec![vec![], vec![a.clone()]],
        vec![vec![], vec![a.clone()]],
        vec![vec![], vec![a.clone()]],
        vec![vec![], vec![a]],
        vec![],
    ];
    assert_eq!(expected.len(), head_element_sources::SOURCES.len());
    for (source, answers) in head_element_sources::SOURCES.into_iter().zip(expected) {
        assert_answer_family(source, answers);
    }
}

#[test]
fn projected_conditionals_preserve_complete_answers() {
    use zetesis_core::{Atom, Predicate, Value};

    let p =
        |number| Atom::new(Predicate::new("p", 1).unwrap(), vec![Value::Number(number)]).unwrap();
    let q = Atom::new(Predicate::new("q", 0).unwrap(), Vec::new()).unwrap();
    // With no witnesses, default negation succeeds. Double negation succeeds
    // precisely when a witness exists; it can also support the recursive pair.
    let expected = [
        vec![vec![q.clone()], vec![p(1)], vec![p(2)], vec![p(1), p(2)]],
        vec![
            vec![],
            vec![p(1), q.clone()],
            vec![p(2), q.clone()],
            vec![p(1), p(2), q.clone()],
        ],
        vec![],
        vec![vec![], vec![p(1), q]],
    ];
    assert_eq!(expected.len(), projected_conditional_sources::SOURCES.len());
    for (source, answers) in projected_conditional_sources::SOURCES
        .into_iter()
        .zip(expected)
    {
        assert_answer_family(source, answers);
    }
}

#[test]
fn logical_extrema_preserve_complete_answers() {
    use zetesis_core::{Atom, Predicate};

    let a = Atom::new(Predicate::new("a", 0).unwrap(), Vec::new()).unwrap();
    let b = Atom::new(Predicate::new("b", 0).unwrap(), Vec::new()).unwrap();
    let expected = [
        vec![vec![a.clone()], vec![a.clone(), b.clone()]],
        vec![vec![b.clone()], vec![a.clone(), b.clone()]],
        // Symbol z precedes string "a" in logical term order.
        vec![vec![b.clone()], vec![a.clone(), b.clone()]],
        vec![vec![a.clone()], vec![a.clone(), b.clone()]],
        vec![vec![a.clone()], vec![a.clone(), b]],
        // An empty minimum and a selected #sup both satisfy the bound.
        vec![vec![], vec![a]],
    ];
    assert_eq!(expected.len(), logical_extremum_sources::SOURCES.len());
    for (source, answers) in logical_extremum_sources::SOURCES.into_iter().zip(expected) {
        assert_answer_family(source, answers);
    }
}

#[test]
fn cancellation_precedes_explicit_formula_device_initialization() {
    for arguments in [
        vec!["--backend", "metal"],
        vec!["--backend", "gpu", "--oracle", "countermodel"],
        vec!["--backend", "metal", "--grounder", "lazy"],
        vec![
            "--backend",
            "gpu",
            "--oracle",
            "countermodel",
            "--grounder",
            "lazy",
        ],
    ] {
        let cancellation = Cancellation::default();
        cancellation.cancel();
        let mut output = Vec::new();
        let mut diagnostics = Vec::new();
        let report = run_with_diagnostics(
            "1 {a;b} 1.".into(),
            &options(&arguments),
            &mut output,
            &mut diagnostics,
            &cancellation,
        )
        .unwrap();
        assert_eq!(report.completion, Completion::Interrupted);
        assert_eq!((report.models, report.checked), (0, 0));
        assert!(report.formula_execution.is_none());
        assert!(!String::from_utf8(diagnostics).unwrap().contains("Backend:"));
        let text = String::from_utf8(output).unwrap();
        assert!(text.contains("INCOMPLETE"));
        assert!(!text.contains("Backend:"));
        assert!(!text.contains("Answer:"));
        assert!(!text.contains("UNSATISFIABLE"));
    }
}

#[test]
fn formula_admission_precedes_device_initialization() {
    let mut output = Vec::new();
    let error = run_with_diagnostics(
        "invalid ? source".into(),
        &options(&["--backend", "metal", "--oracle", "countermodel"]),
        &mut output,
        &mut Vec::new(),
        &Cancellation::default(),
    )
    .unwrap_err();
    assert!(matches!(error, RunError::FormulaAdmission(_)));
    assert!(!std::str::from_utf8(&output).unwrap().contains("Answer:"));
}

#[test]
fn automatic_formula_route_reports_the_checked_cpu_specialization() {
    let mut output = Vec::new();
    let mut diagnostics = Vec::new();
    let report = run_with_diagnostics(
        "1 {a;b} 1. #minimize{1,a:a;1,b:b}.".into(),
        &options(&["--stats"]),
        &mut output,
        &mut diagnostics,
        &Cancellation::default(),
    )
    .unwrap();
    assert_eq!(report.completion, Completion::Exhausted);
    assert_eq!(report.models, 2);
    assert!(report.formula_execution.is_none());
    let text = String::from_utf8(diagnostics).unwrap();
    assert!(text.contains("backend=cpu; oracle=tight-support"));
    assert!(!text.contains("hybrid GPU"));
}

#[cfg(not(feature = "gpu"))]
#[test]
fn cpu_only_formula_hardware_request_is_explicitly_unavailable() {
    for grounder in ["eager", "lazy"] {
        let mut output = Vec::new();
        let error = run_with_diagnostics(
            "1 {a;b} 1.".into(),
            &options(&["--backend", "metal", "--grounder", grounder]),
            &mut output,
            &mut Vec::new(),
            &Cancellation::default(),
        )
        .unwrap_err();
        assert!(matches!(error, RunError::BackendUnavailable));
        assert!(!std::str::from_utf8(&output).unwrap().contains("Answer:"));
    }
}

#[cfg(feature = "gpu")]
mod physical {
    use super::formula_records::{displayed_records, full_records};
    use super::physical_backend::Physical;
    use super::{Cancellation, Completion, options, run_with_diagnostics};
    use crate::support::prepared;
    use zetesis_backend::GpuApi;

    fn typed(
        source: &str,
        config: &zetesis_cli::PublicationConfig,
        json: bool,
        output: &mut Vec<u8>,
    ) -> zetesis_cli::Report {
        if json {
            let resources = zetesis_solve::Resources::default();
            prepared::formula(
                source,
                config,
                &mut zetesis_cli::JsonRenderer::new(
                    output,
                    resources.json_record_bytes(),
                    resources.formula_limits().theory.max_atoms,
                ),
                &mut Vec::new(),
                &Cancellation::default(),
            )
            .unwrap()
        } else {
            prepared::human(
                source,
                config,
                output,
                &mut Vec::new(),
                &Cancellation::default(),
            )
            .unwrap()
        }
    }

    #[test]
    #[ignore = "requires Metal: executes the ordinary solver and never substitutes CPU"]
    fn ordinary_metal_formula_batches_match_complete_cpu_models_costs_and_displays() {
        qualify_formula_results(GpuApi::Metal);
    }

    #[test]
    #[ignore = "requires Vulkan: ordinary Vulkan formula results match CPU"]
    fn ordinary_vulkan_formula_results_match_cpu() {
        qualify_formula_results(GpuApi::Vulkan);
    }

    #[test]
    #[ignore = "requires Metal: the quantified series' families through the batched completion match the CPU's"]
    fn ordinary_metal_series_families_match_cpu_through_the_batched_completion() {
        crate::inner_series::qualify_batched_completion(GpuApi::Metal.argument());
    }

    #[test]
    #[ignore = "requires Vulkan: the quantified series' families through the batched completion match the CPU's"]
    fn ordinary_vulkan_series_families_match_cpu_through_the_batched_completion() {
        crate::inner_series::qualify_batched_completion(GpuApi::Vulkan.argument());
    }

    #[test]
    #[ignore = "requires Metal: ordinary Metal table joins preserve complete answers"]
    fn ordinary_metal_table_joins_preserve_complete_answers() {
        qualify_table_joins(GpuApi::Metal);
    }

    #[test]
    #[ignore = "requires Vulkan: ordinary Vulkan table joins preserve complete answers"]
    fn ordinary_vulkan_table_joins_preserve_complete_answers() {
        qualify_table_joins(GpuApi::Vulkan);
    }

    fn qualify_table_joins(backend: GpuApi) {
        let source = "edge(1,1). edge(1,2). edge(2,1). edge(2,2). 1{choose(1);choose(2)}1. witness(X,Y):-choose(X),edge(X,Y). diagonal(X):-edge(X,X). #show witness/2.";
        // Automatic grounding can defer these definitions until publication.
        // This fixture must exercise completed-support table joins instead.
        let mut expected = Vec::new();
        let cpu = run_with_diagnostics(
            source.into(),
            &options(&[
                "--backend",
                "cpu",
                "--grounder",
                "eager",
                "--json",
                "--formula-joins",
                "indexed",
            ]),
            &mut expected,
            &mut Vec::new(),
            &Cancellation::default(),
        )
        .unwrap();
        assert_eq!(cpu.completion, Completion::Exhausted);
        assert_eq!(cpu.models, 2);
        let mut actual = Vec::new();
        let gpu = run_with_diagnostics(
            source.into(),
            &options(&[
                "--backend",
                backend.argument(),
                "--grounder",
                "eager",
                "--oracle",
                "countermodel",
                "--formula-joins",
                "table",
                "--json",
                "--stats",
            ]),
            &mut actual,
            &mut Vec::new(),
            &Cancellation::default(),
        )
        .unwrap();
        assert_eq!(gpu.completion, Completion::Exhausted);
        assert_eq!(full_records(&actual), full_records(&expected));
        let execution = gpu.formula_execution.unwrap();
        assert!(execution.adapter.contains(backend.name()));
        assert!(execution.gpu_candidates > 0);
        assert_eq!(execution.gpu_candidates, gpu.checked);
        assert_eq!(execution.gpu_decided + execution.cpu_residuals, gpu.checked);
        assert_eq!(
            (execution.pending_candidates, execution.queued_models),
            (0, 0)
        );
        let grounding = gpu.phase_timings.unwrap().grounding;
        let work = zetesis_cli::GroundingPhase::ALL
            .into_iter()
            .filter_map(|phase| grounding.get(phase))
            .fold(zetesis_cli::GroundingWork::default(), |sum, measured| {
                sum.checked_sum(measured.work)
            });
        assert!(work.table_preparations.unwrap() > 0);
        assert!(work.table_probes.unwrap() > 0);
        assert!(work.table_rows.unwrap() > 0);
    }

    fn qualify_formula_results(backend: GpuApi) {
        qualify_hybrid_output(backend);
        qualify_shared_preparation(backend);
        for source in [
            "a | b.",
            "{a;b;c;d}. x:-x. :-a,b. #show.",
            "1 {a;b;c} 1. #minimize{1@2,a:a;1@2,b:b;2@2,c:c}.",
            "{a;b;c;d}. #maximize{2@1,k:a;2@1,k:b;1@1,c:c}. #show a/0.",
            "{p;-p}. q:-not p,not -p. #show x:q.",
            "{e(1);e(2)}. n(N):-N=#sum{X:e(X)}. #show n/1.",
            // Original sources also occur in weighted_heads' external clingo corpus.
            "1#sum{-1:a;2:b}1.",
            "{d}.0#sum{0:a:not d}0.",
            "{d}.1#sum+{1:a:not d}1.",
            "0#sum+{0:a}0.",
            "{x;y}.1#count{0:not a;0:a}1.#minimize{1@3,k:x;0@1,l:y}.",
        ]
        .into_iter()
        .chain(super::count_objective_sources::SATISFIABLE)
        .chain([super::count_objective_sources::INCONSISTENT])
        .chain(super::language_value_sources::SOURCES)
        .chain(super::head_element_sources::SOURCES)
        .chain(super::projected_conditional_sources::SOURCES)
        .chain(super::logical_extremum_sources::SOURCES)
        .chain(super::contribution_sources::SOURCES)
        .chain(super::bound_priority_sources::SOURCES)
        .chain([super::bound_priority_sources::PROJECTED])
        .chain(super::finite_carrier_sources::SOURCES)
        {
            for json in [false, true] {
                qualify_formula_output(source, backend, json);
            }
        }
    }

    fn qualify_shared_preparation(backend: GpuApi) {
        let capacity = include_str!("../fixtures/shared-preparation/unit_capacity.lp");
        let admitted = zetesis_reference_support::formula(capacity);
        assert!(zetesis_ferraris::Narrower::new(admitted.theory()).capacity_index_bytes() > 0);
        for (source, expected_models) in [
            (
                include_str!("../fixtures/shared-preparation/independent_arithmetic.lp"),
                9,
            ),
            (capacity, 2),
        ] {
            let mut expected = Vec::new();
            let cpu = run_with_diagnostics(
                source.into(),
                &options(&["--backend", "cpu", "--grounder", "eager", "--json"]),
                &mut expected,
                &mut Vec::new(),
                &Cancellation::default(),
            )
            .unwrap();
            assert_eq!(cpu.completion, Completion::Exhausted);
            assert_eq!(cpu.models, expected_models);
            for grounder in ["eager", "lazy"] {
                let mut actual = Vec::new();
                let report = run_with_diagnostics(
                    source.into(),
                    &options(&[
                        "--backend",
                        backend.argument(),
                        "--oracle",
                        "countermodel",
                        "--grounder",
                        grounder,
                        "--workers",
                        "2",
                        "--json",
                        "--stats",
                    ]),
                    &mut actual,
                    &mut Vec::new(),
                    &Cancellation::default(),
                )
                .unwrap();
                assert_eq!(report.completion, Completion::Exhausted);
                assert_eq!(report.models, expected_models);
                assert_eq!(full_records(&actual), full_records(&expected));
                let execution = report.formula_execution.unwrap();
                assert!(execution.adapter.contains(backend.name()));
                assert!(execution.gpu_candidates > 0);
                assert!(execution.gpu_work > 0);
                assert!(execution.gpu_rounds > 0);
                assert_eq!(execution.gpu_candidates, report.checked);
                assert_eq!(execution.gpu_decided, report.checked);
                assert_eq!(execution.cpu_residuals, 0);
                assert_eq!(
                    (execution.pending_candidates, execution.queued_models),
                    (0, 0)
                );
                if grounder == "lazy" {
                    let core = report.hybrid_execution.unwrap();
                    assert_eq!(core.pending, 0);
                    assert_eq!(core.core_answers, core.accepted + core.rejected);
                    assert_eq!(core.accepted, u64::try_from(report.models).unwrap());
                }
            }
        }
    }

    fn qualify_hybrid_output(backend: GpuApi) {
        const OBJECTIVES: &str = include_str!("../fixtures/hybrid-gpu/objectives.lp");
        for source in [
            include_str!("../fixtures/observations/conditional.lp"),
            OBJECTIVES,
            include_str!("../fixtures/hybrid-gpu/terminal.lp"),
        ] {
            for json in [false, true] {
                let mut expected = Vec::new();
                let mut cpu_options = options(&["--backend", "cpu", "--grounder", "eager"]);
                cpu_options.json = json;
                let cpu = run_with_diagnostics(
                    source.into(),
                    &cpu_options,
                    &mut expected,
                    &mut Vec::new(),
                    &Cancellation::default(),
                )
                .unwrap();
                assert_eq!(cpu.completion, Completion::Exhausted);
                for oracle in ["auto", "countermodel"] {
                    let mut actual = Vec::new();
                    let mut diagnostics = Vec::new();
                    let mut configuration = options(&[
                        "--backend",
                        backend.argument(),
                        "--oracle",
                        oracle,
                        "--grounder",
                        "lazy",
                        "--stats",
                    ]);
                    configuration.json = json;
                    let report = run_with_diagnostics(
                        source.into(),
                        &configuration,
                        &mut actual,
                        &mut diagnostics,
                        &Cancellation::default(),
                    )
                    .unwrap();
                    assert_eq!(report.completion, Completion::Exhausted);
                    assert_eq!(report.models, cpu.models);
                    if json {
                        assert_eq!(full_records(&actual), full_records(&expected));
                    } else {
                        assert_eq!(displayed_records(&actual), displayed_records(&expected));
                    }
                    let core = report.hybrid_execution.unwrap();
                    assert_eq!(core.pending, 0);
                    assert_eq!(core.core_answers, core.accepted + core.rejected);
                    if source == OBJECTIVES {
                        // Its one constraint instance fits the formula's
                        // share of the ordinary allowance, so lazy grounding
                        // grounds it with the core the device checks.
                        assert_eq!(
                            (core.streamed.templates, core.streamed.retained_templates),
                            (0, 1)
                        );
                    }
                    let execution = report.formula_execution.unwrap();
                    assert!(execution.adapter.contains(backend.name()));
                    assert!(execution.gpu_candidates > 0);
                    let text = String::from_utf8(diagnostics).unwrap();
                    assert!(text.contains("core grounding: eager"), "{text}");
                    assert!(text.contains("original constraints"), "{text}");
                    assert!(text.contains("grounder=hybrid"), "{text}");
                }
            }
        }
    }

    fn qualify_formula_output(source: &str, backend: GpuApi, json: bool) {
        let mut expected = Vec::new();
        let mut configuration = options(&["--backend", "cpu"]);
        configuration.json = json;
        let cpu = run_with_diagnostics(
            source.into(),
            &configuration,
            &mut expected,
            &mut Vec::new(),
            &Cancellation::default(),
        )
        .unwrap();
        assert_eq!(cpu.completion, Completion::Exhausted);
        for batch in [None, Some(3), Some(7), Some(16)] {
            let mut actual = Vec::new();
            let mut diagnostics = Vec::new();
            let mut configuration = options(&[
                "--backend",
                backend.argument(),
                "--oracle",
                "countermodel",
                "--stats",
            ]);
            configuration.json = json;
            let report = if let Some(batch) = batch {
                let mut config = zetesis_cli::PublicationConfig::from(&configuration);
                config.solve.batch_size = std::num::NonZeroUsize::new(batch).unwrap();
                typed(source, &config, json, &mut actual)
            } else {
                run_with_diagnostics(
                    source.into(),
                    &configuration,
                    &mut actual,
                    &mut diagnostics,
                    &Cancellation::default(),
                )
                .unwrap()
            };
            assert_eq!(report.completion, Completion::Exhausted);
            assert_eq!(report.models, cpu.models);
            if json {
                assert_eq!(
                    full_records(&actual),
                    full_records(&expected),
                    "{source} batch={batch:?}: complete typed models and costs"
                );
            } else {
                assert_eq!(
                    displayed_records(&actual),
                    displayed_records(&expected),
                    "{source} batch={batch:?}: displayed records"
                );
            }
            let stats = report.formula_execution.unwrap();
            assert!(stats.adapter.contains(backend.name()));
            if report.checked > 0 {
                assert!(stats.gpu_batches > 0);
            } else {
                // An inconsistent source can exhaust before proposing a world.
                assert_eq!(report.models, 0);
                assert_eq!(stats.gpu_batches, 0);
            }
            assert_eq!(stats.gpu_candidates, report.checked);
            assert_eq!(stats.gpu_decided + stats.cpu_residuals, report.checked);
            assert_eq!((stats.pending_candidates, stats.queued_models), (0, 0));
            if batch.is_none() {
                let text = String::from_utf8(diagnostics).unwrap();
                assert!(text.contains("hybrid GPU propagation + exact CPU residual search"));
                assert_compute_timing(&stats, &text);
            }
        }
    }

    fn assert_compute_timing(stats: &zetesis_cli::FormulaExecutionStatistics, text: &str) {
        let timing = &stats.gpu_compute_timing;
        assert_ne!(
            timing.status,
            zetesis_backend::ComputeTimingStatus::NotRequested
        );
        assert!(!timing.overflowed);
        // Each decoded batch is reported once: measured, unavailable, or
        // unresolved while its execution has not settled.
        assert_eq!(
            timing.measured_batches + timing.unavailable_batches + timing.unresolved_batches,
            stats.gpu_batches
        );
        assert_eq!(timing.elapsed.is_some(), timing.measured_batches > 0);
        if timing.status == zetesis_backend::ComputeTimingStatus::Unsupported {
            assert_eq!(timing.measured_batches, 0);
            assert_eq!(timing.flush_submissions, 0);
        } else if stats.gpu_batches > 0 {
            // The completed solve settled once, reading its final batch.
            assert_eq!(timing.unresolved_batches, 0);
            assert_eq!(timing.flush_submissions, 1);
        }
        let elapsed = timing.elapsed.map_or_else(
            || "unavailable".to_owned(),
            |duration| duration.as_nanos().to_string(),
        );
        let expected = format!(
            "GPU compute passes: status={}; elapsed_ns={elapsed}; measured batches={}; unavailable batches={}; unresolved batches={}; flush submissions={}; complete={}; host preparation, transfers and waits excluded",
            timing.status.label(),
            timing.measured_batches,
            timing.unavailable_batches,
            timing.unresolved_batches,
            timing.flush_submissions,
            timing.is_complete(),
        );
        assert!(
            text.lines().any(|line| line.trim_start() == expected),
            "{text}"
        );
    }

    #[test]
    #[ignore = "requires Metal: checks resource and diagnostic failures in ordinary solving"]
    fn ordinary_metal_formula_limits_preserve_partial_coverage_and_writer_errors() {
        qualify_formula_limits(GpuApi::Metal);
    }

    #[test]
    #[ignore = "requires Vulkan: ordinary Vulkan formula retains bounded outcomes"]
    fn ordinary_vulkan_formula_retains_bounded_outcomes() {
        qualify_formula_limits(GpuApi::Vulkan);
    }

    fn qualify_formula_limits(backend: GpuApi) {
        qualify_optimization_stop(backend);
        let source = "{a;b;c;d}.";
        let mut output = Vec::new();
        let mut config = zetesis_cli::PublicationConfig::from(&options(&[
            "--backend",
            backend.argument(),
            "--oracle",
            "countermodel",
        ]));
        config.solve.batch_size = std::num::NonZeroUsize::new(7).unwrap();
        config.solve.max_candidates = 3;
        let report = typed(source, &config, false, &mut output);
        assert_eq!(report.completion, Completion::Interrupted);
        assert_eq!(report.models, 3);
        assert!(
            std::str::from_utf8(&output)
                .unwrap()
                .contains("Models: 3 (search incomplete)")
        );
        let mut limited = zetesis_cli::PublicationConfig::from(&options(&[
            "--backend",
            backend.argument(),
            "--oracle",
            "countermodel",
        ]));
        limited.solve.max_batch_bytes = 0;
        let report = typed(source, &limited, false, &mut Vec::new());
        assert_eq!(report.completion, Completion::Interrupted);
        assert_eq!(report.checked, 0);
        assert_eq!(report.formula_execution.unwrap().gpu_batches, 0);
        let mut output = Vec::new();
        let mut broken = zetesis_test_support::io::BoundedWriter::new(0);
        let error = run_with_diagnostics(
            source.into(),
            &options(&[
                "--backend",
                backend.argument(),
                "--oracle",
                "countermodel",
                "--stats",
            ]),
            &mut output,
            &mut broken,
            &Cancellation::default(),
        )
        .unwrap_err();
        assert!(
            matches!(error, super::RunError::Output(ref cause) if cause.kind() == std::io::ErrorKind::BrokenPipe)
        );
        assert!(!std::str::from_utf8(&output).unwrap().contains("Answer:"));
        assert_eq!(broken.bytes(), [] as [u8; 0]);
    }

    fn qualify_optimization_stop(backend: GpuApi) {
        for pruning in [false, true] {
            let mut config = zetesis_cli::PublicationConfig::from(&options(&[
                "--backend",
                backend.argument(),
                "--oracle",
                "countermodel",
            ]));
            config.solve.batch_size = std::num::NonZeroUsize::new(7).unwrap();
            config.solve.max_candidates = 1;
            if !pruning {
                config.solve.max_objective_bound_work = 0;
            }
            let mut output = Vec::new();
            let report = typed(
                super::count_objective_sources::SATISFIABLE[0],
                &config,
                false,
                &mut output,
            );
            assert_eq!(report.completion, Completion::Interrupted);
            assert_eq!(report.checked, 1);
            assert_eq!(report.optimization.unwrap().scored_models, 1);
            let execution = report.formula_execution.unwrap();
            assert!(execution.adapter.contains(backend.name()));
            assert_eq!(execution.gpu_batches, 1);
            assert_eq!(execution.gpu_candidates, 1);
            assert_eq!(execution.gpu_decided + execution.cpu_residuals, 1);
            assert_eq!(
                (execution.pending_candidates, execution.queued_models),
                (0, 0)
            );
            let text = std::str::from_utf8(&output).unwrap();
            assert!(text.contains("INCOMPLETE"));
            assert!(text.contains("(search incomplete)"));
            assert!(!text.contains("OPTIMUM FOUND"));
            assert!(!crate::support::human::exhausted(text));
        }
    }
}

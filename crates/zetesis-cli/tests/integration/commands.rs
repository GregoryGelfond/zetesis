//! Direct invocation, backend diagnostics, and command parsing.

use std::process::{Command as ProcessCommand, Stdio};

use crate::support::options::plain as options;
use clap::Parser;
use zetesis_algebra::Cancellation;
use zetesis_cli::{Backend, Command, Completion, Options, Report, RunError, run_with_diagnostics};
use zetesis_test_support::io::Closed;

#[test]
fn normal_invocation_defaults_to_the_cpu_and_preserves_explicit_backends() {
    let configured = options(&["input.lp"]);
    assert_eq!(configured.backend, Backend::Cpu);
    assert_eq!(configured.input.to_str(), Some("input.lp"));
    assert_eq!(configured.command, None);
    for backend in Backend::ALL {
        assert_eq!(options(&["--backend", backend.label()]).backend, backend);
    }
    assert_eq!(options(&["devices"]).command, Some(Command::Devices));
}

#[test]
fn retired_backend_values_are_explained() {
    for retired in ["auto", "dx12", "gl", "nvidia"] {
        let error = Options::try_parse_from(["zetesis", "--backend", retired]).unwrap_err();
        assert_eq!(
            error.kind(),
            clap::error::ErrorKind::InvalidValue,
            "{retired}"
        );
        assert!(
            error
                .to_string()
                .contains(&format!("`{retired}` is no longer a backend")),
            "{error}"
        );
    }
}

/// A tiny automatic run, one node and one choice, with its models and its
/// diagnostics as text.
fn tiny_auto_run(arguments: &[&str]) -> (Report, String, String) {
    let mut models = Vec::new();
    let mut diagnostics = Vec::new();
    let report = run_with_diagnostics(
        "node(a). {chosen(X)} :- node(X).".into(),
        &options(arguments),
        &mut models,
        &mut diagnostics,
        &Cancellation::default(),
    )
    .unwrap();
    (
        report,
        String::from_utf8(models).unwrap(),
        String::from_utf8(diagnostics).unwrap(),
    )
}

#[test]
fn one_worker_finds_the_first_answer_after_one_check() {
    // The root leaves the one choice open; the walk splits on it, held branch
    // first, so the first answer holds the choice and is found after one
    // check.
    let (report, models, _) = tiny_auto_run(&["--threads", "1"]);
    assert_eq!(report.completion, Completion::RequestedModels);
    assert_eq!(report.checked, 1);
    assert!(
        models.contains("Answer: 1\nchosen(a) node(a)\n"),
        "{models}"
    );
}

#[test]
fn parallel_workers_publish_only_the_requested_answer() {
    let (report, models, _) = tiny_auto_run(&["--threads", "2"]);
    assert_eq!(report.completion, Completion::RequestedModels);
    assert_eq!(report.models, 1);
    // Either leaf can finish first, and its peer may finish a check before
    // the stop. Only the requested answer can reach the output.
    assert!((1..=2).contains(&report.checked));
    assert_eq!(
        models
            .lines()
            .filter(|line| line.starts_with("Answer:"))
            .count(),
        1
    );
    let mut lines = models.lines().skip_while(|line| *line != "Answer: 1");
    assert!(
        matches!(lines.nth(1), Some("chosen(a) node(a)" | "node(a)")),
        "{models}"
    );
}

#[test]
fn default_configuration_precedes_the_models() {
    let (_, models, diagnostics) = tiny_auto_run(&[]);
    assert!(models.contains("Backend: CPU"));
    assert_eq!(diagnostics, "");
    assert!(!diagnostics.contains("Answer:"));
}

#[test]
fn diagnostics_failure_is_propagated_before_model_output() {
    let mut models = Vec::new();
    let error = run_with_diagnostics(
        "a.".into(),
        &options(&["--backend", "cpu", "--stats"]),
        &mut models,
        &mut Closed,
        &Cancellation::default(),
    )
    .unwrap_err();
    assert!(matches!(error, RunError::Output(_)));
    assert!(crate::support::human::preamble(&String::from_utf8_lossy(
        &models
    )));
}

#[test]
fn finite_expansion_is_automatic_and_respects_its_own_limits() {
    let source = "#const n = 3. p(1..n). {q(X)} :- p(X).";
    let mut models = Vec::new();
    let mut diagnostics = Vec::new();
    let report = run_with_diagnostics(
        source.into(),
        &options(&["--backend", "cpu", "--stats"]),
        &mut models,
        &mut diagnostics,
        &Cancellation::default(),
    )
    .unwrap();
    assert_eq!(report.models, 1);
    assert!(
        String::from_utf8(models)
            .unwrap()
            .contains("p(1) p(2) p(3)")
    );
    assert!(
        String::from_utf8(diagnostics)
            .unwrap()
            .contains("oracle: Ferraris reduct membership")
    );
    let error = zetesis_themelios::ParsedSource::new(
        source.into(),
        zetesis_themelios::AdmissionOptions::default(),
    )
    .unwrap()
    .prepare_formula(
        zetesis_reference_support::resource_limits::expansion(
            zetesis_themelios::ExpansionResource::Templates,
            2,
        ),
        zetesis_themelios::FormulaLimits::default(),
    )
    .unwrap_err();
    assert!(matches!(
        error.error(),
        zetesis_themelios::FormulaFailure::Expansion(zetesis_themelios::ExpansionFailure::Limit {
            resource: zetesis_themelios::ExpansionResource::Templates,
            ..
        })
    ));
    assert!(error.error().site().is_some());
    assert_ne!(
        error.error().diagnostics(),
        [] as [zetesis_themelios::base::diagnostic::Diagnostic; 0]
    );
}

#[test]
fn help_and_version_are_directly_runnable_without_input() {
    for argument in ["--help", "--version"] {
        let result = ProcessCommand::new(env!("CARGO_BIN_EXE_zetesis"))
            .arg(argument)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        assert!(result.status.success());
        let output = String::from_utf8(result.stdout).unwrap();
        assert!(output.contains("zetesis"));
        if argument == "--help" {
            assert!(output.contains("devices"));
            assert!(output.contains("solve"));
            assert!(!output.contains("--max-search-work"));
        }
    }
}

#[test]
fn bench_names_the_separate_benchmarking_tool() {
    // `bench` stays reserved, so it is never read as a file-first source; the
    // refusal names the tool and the spelling that solves a file named bench.
    for arguments in [
        &["bench"][..],
        &["bench", "corpus", "--json"],
        &["help", "bench"],
    ] {
        let result = ProcessCommand::new(env!("CARGO_BIN_EXE_zetesis"))
            .args(arguments)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        assert_eq!(result.status.code(), Some(2), "{arguments:?}");
        assert!(result.stdout.is_empty(), "{arguments:?}");
        let message = String::from_utf8(result.stderr).unwrap();
        assert!(
            message.contains("`bench` is not a zetesis command"),
            "{message}"
        );
        assert!(
            message.contains("the separate `zetesis-bench` tool (see INSTALL.md)"),
            "{message}"
        );
        assert!(message.contains("`zetesis solve bench`"), "{message}");
    }
}

#[test]
fn process_includes_configuration_in_the_human_view() {
    let source = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/correctness/excerpts/task-allocation-projections.lp"
    );
    let result = ProcessCommand::new(env!("CARGO_BIN_EXE_zetesis"))
        .args(["--backend", "cpu", source])
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(result.status.success());
    let output = String::from_utf8(result.stdout).unwrap();
    let errors = String::from_utf8(result.stderr).unwrap();
    assert!(output.contains("Answer: 1\n"));
    assert!(output.contains("Backend: CPU"));
    assert_eq!(errors, "");
    assert!(!errors.contains("Answer:"));
}

// The default install's front is also built without `gpu`, but it hands a
// device inventory to its sibling instead of answering it.
#[cfg(not(any(feature = "gpu", feature = "front")))]
#[test]
fn cpu_only_devices_and_explicit_gpu_refusal_are_truthful() {
    let result = ProcessCommand::new(env!("CARGO_BIN_EXE_zetesis"))
        .arg("devices")
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(result.status.success());
    let output = String::from_utf8(result.stdout).unwrap();
    assert!(output.contains("GPU: not compiled into this build"));
    assert!(!output.contains("Answer:"));
    for backend in ["gpu", "metal", "vulkan"] {
        let mut output = Vec::new();
        let error = run_with_diagnostics(
            "a.".into(),
            &options(&["--backend", backend]),
            &mut output,
            &mut Vec::new(),
            &Cancellation::default(),
        )
        .unwrap_err();
        assert!(matches!(error, RunError::BackendUnavailable));
        assert!(crate::support::human::preamble(&String::from_utf8_lossy(
            &output
        )));
    }
}

// No sibling is installed beside a test build, so the front has nothing to hand
// its device inventory to and must say so rather than answer it.
#[cfg(all(unix, feature = "front", not(feature = "gpu")))]
#[test]
fn a_front_without_its_sibling_refuses_its_device_inventory() {
    let result = ProcessCommand::new(env!("CARGO_BIN_EXE_zetesis"))
        .arg("devices")
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(2));
    assert_eq!(result.stdout, [] as [u8; 0]);
    let errors = String::from_utf8(result.stderr).unwrap();
    assert!(errors.contains("this install's GPU executable"), "{errors}");
    assert!(errors.contains("could not be run"), "{errors}");
}

#[cfg(feature = "gpu")]
#[test]
fn default_execution_ignores_device_transport_limits() {
    let mut models = Vec::new();
    let mut diagnostics = Vec::new();
    // Device transport has no producer on the default CPU route. A zero
    // transport ceiling cannot truncate the family or trigger discovery.
    let mut config =
        zetesis_cli::PublicationConfig::from(&options(&["--models", "0", "--grounder", "eager"]));
    config.solve.max_batch_bytes = 0;
    let report = crate::support::prepared::formula(
        "{a}. {b}. {c}. {d}. {e}. {f}.",
        &config,
        &mut zetesis_cli::HumanRenderer::new(
            &mut models,
            zetesis_cli::ColorMode::Never,
            config.observations.max_output_bytes,
        ),
        &mut diagnostics,
        &Cancellation::default(),
    )
    .unwrap();
    assert_eq!(report.completion, Completion::Exhausted);
    assert_eq!((report.models, report.checked), (64, 64));
    let models = String::from_utf8(models).unwrap();
    let lines: Vec<_> = models.lines().collect();
    let answers: std::collections::BTreeSet<_> = lines
        .windows(2)
        .filter(|pair| pair[0].starts_with("Answer:"))
        .map(|pair| pair[1].to_owned())
        .collect();
    // Six independent choices have exactly their powerset as answer sets.
    // Construct that family without consulting the solver's carrier or output.
    let expected: std::collections::BTreeSet<_> = (0_u8..64)
        .map(|mask| {
            ["a", "b", "c", "d", "e", "f"]
                .into_iter()
                .enumerate()
                .filter_map(|(index, atom)| (mask & (1 << index) != 0).then_some(atom))
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect();
    assert_eq!(answers, expected);
    assert!(models.contains("Backend: CPU"));
}

#[cfg(feature = "gpu")]
#[test]
fn explicit_gpu_refusal_cannot_publish_a_cpu_model() {
    use zetesis_wgpu::{GpuErrorKind, GpuOptions, GpuSelection, discover_adapters};

    let mut models = Vec::new();
    let mut config = zetesis_cli::PublicationConfig::from(&options(&[
        "--backend",
        "gpu",
        "--grounder",
        "eager",
    ]));
    // Device selection precedes the first batch. Determine which refusal the
    // host should reach independently of the publication result.
    let selection = discover_adapters().and_then(|adapters| {
        GpuSelection::default()
            .chosen(&adapters, GpuOptions::default())
            .map(|_| ())
    });
    config.solve.max_batch_bytes = 0;
    let result = crate::support::prepared::human(
        "a.",
        &config,
        &mut models,
        &mut Vec::new(),
        &Cancellation::default(),
    );
    let text = String::from_utf8_lossy(&models);
    assert!(!text.contains("Answer:"), "{text}");
    assert!(!text.contains("Backend: CPU"), "{text}");
    assert!(!text.contains("SATISFIABLE"), "{text}");
    match selection {
        Ok(()) => {
            let report = result.unwrap();
            assert_eq!(report.completion, Completion::Interrupted);
            assert_eq!(
                report.interruption,
                Some(zetesis_solve::Interruption::Countermodel(
                    zetesis_stable::Incomplete::PendingBytes
                ))
            );
            assert_eq!(report.models, 0);
            assert!(
                text.contains("INCOMPLETE: pending candidate byte limit reached"),
                "{text}"
            );
        }
        Err(expected) => {
            assert!(
                matches!(
                    expected.kind(),
                    GpuErrorKind::AdapterUnavailable
                        | GpuErrorKind::AdapterRefused
                        | GpuErrorKind::Capacity
                ),
                "unexpected inventory error: {expected}"
            );
            let failure = result.unwrap_err();
            let RunError::Gpu(error) = failure.cause.as_ref() else {
                panic!("expected a GPU selection failure, got {failure}");
            };
            assert_eq!(error.kind(), expected.kind());
            assert!(failure.partial_report.is_none());
        }
    }
}

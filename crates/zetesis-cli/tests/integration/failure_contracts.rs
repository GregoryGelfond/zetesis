//! Transport and admission failures must remain typed, located, and incomplete.

use std::error::Error;
use std::io::{self, Write};
use std::process::{Command, Stdio};

use crate::support::options::serial as options;
use zetesis_algebra::Cancellation;
use zetesis_cli::{
    Completion, RunError, StatisticsView, run_finalized_with_diagnostics, run_with_diagnostics,
};
use zetesis_test_support::io::{BoundedWriter, FULL};

fn bounded_human(
    source: &str,
    config: &zetesis_cli::PublicationConfig,
    output: &mut impl Write,
    diagnostics: &mut impl Write,
    cancellation: &Cancellation,
) -> Result<zetesis_cli::Report, RunError> {
    crate::support::prepared::human(source, config, output, diagnostics, cancellation)
        .map_err(|failure| *failure.cause)
}

fn output_error(error: &RunError) {
    let RunError::Output(source) = error else {
        panic!("expected transport failure: {error}")
    };
    assert_eq!(source.kind(), io::ErrorKind::BrokenPipe);
    assert!(error.to_string().contains(FULL));
    assert_eq!(error.source().unwrap().to_string(), source.to_string());
}

fn before_timing(bytes: &[u8]) -> usize {
    std::str::from_utf8(bytes)
        .unwrap()
        .find("\nTime:")
        .expect("the human summary includes elapsed time")
}

#[test]
fn deterministic_output_prefix_failures_propagate_on_both_oracles() {
    let scenarios: &[(&str, &[&str])] = &[
        (
            "p(1,foo). q(\"a b\\\"c\\\\d\\ne\").",
            &["--oracle", "countermodel", "--grounder", "lazy"],
        ),
        ("-q.", &["--oracle", "countermodel", "--grounder", "lazy"]),
        (
            "{a}. b:-a.",
            &["--oracle", "countermodel", "--grounder", "eager"],
        ),
        ("a | b.", &["--oracle", "countermodel"]),
        (
            "a. #show. #show f(1). #minimize{2@1,k:a}.",
            &["--oracle", "countermodel"],
        ),
        ("a. #minimize{2@1,k:a}.", &["--oracle", "countermodel"]),
    ];
    for &(source, arguments) in scenarios {
        let options = options(arguments);
        let mut complete = Vec::new();
        let report = run_with_diagnostics(
            source.into(),
            &options,
            &mut complete,
            &mut io::sink(),
            &Cancellation::default(),
        )
        .unwrap();
        assert_eq!(report.completion, Completion::Exhausted);
        for capacity in 0..=before_timing(&complete) {
            let mut output = BoundedWriter::new(capacity);
            let error = run_with_diagnostics(
                source.into(),
                &options,
                &mut output,
                &mut io::sink(),
                &Cancellation::default(),
            )
            .unwrap_err();
            output_error(&error);
            assert_eq!(output.bytes(), &complete[..capacity]);
        }
    }
}

#[test]
fn diagnostic_truncation_is_a_transport_failure_before_false_completion() {
    for (source, arguments) in [
        ("a.", vec!["--oracle", "countermodel", "--grounder", "lazy"]),
        (
            "{a}.",
            vec!["--oracle", "countermodel", "--grounder", "eager"],
        ),
        ("{a;b}. #minimize{1:a}.", vec!["--oracle", "countermodel"]),
    ] {
        let mut options = options(&arguments);
        options.stats = true;
        options.statistics_view = StatisticsView::Records;
        let mut complete = Vec::new();
        run_with_diagnostics(
            source.into(),
            &options,
            &mut io::sink(),
            &mut complete,
            &Cancellation::default(),
        )
        .unwrap();
        let text = std::str::from_utf8(&complete).unwrap();
        let backend = text.find("Backend:").expect("selected CPU backend");
        let setup_end = backend + text[backend..].find('\n').unwrap() + 1;
        // Later statistics contain elapsed times and follow completed solving.
        for capacity in 0..setup_end {
            let mut diagnostics = BoundedWriter::new(capacity);
            let mut output = Vec::new();
            let failure = run_finalized_with_diagnostics(
                source.into(),
                &options,
                &mut output,
                &mut diagnostics,
                &Cancellation::default(),
            )
            .unwrap_err();
            output_error(&failure.cause);
            assert_eq!(diagnostics.bytes(), &complete[..capacity]);
            assert_eq!(
                failure
                    .publication()
                    .map_or(0, zetesis_cli::Publication::models),
                0
            );
            assert_eq!(
                failure
                    .semantic()
                    .and_then(zetesis_cli::SemanticOutcome::completion),
                None
            );
            assert!(!String::from_utf8(output).unwrap().contains("Answer:"));
        }
    }
}

#[test]
fn admission_and_materialization_failures_retain_causes_and_locations() {
    for (source, arguments, expected) in [
        ("p(X).", vec![], "formula"),
        ("#external a.", vec!["--oracle", "countermodel"], "formula"),
        ("a. #show a.", vec![], "observation"),
    ] {
        let mut output = Vec::new();
        let error = if expected == "observation" {
            let mut config = zetesis_cli::PublicationConfig::from(&options(&arguments));
            config.observations.max_work = 0;
            *crate::support::prepared::human(
                source,
                &config,
                &mut output,
                &mut io::sink(),
                &Cancellation::default(),
            )
            .unwrap_err()
            .cause
        } else {
            run_with_diagnostics(
                source.into(),
                &options(&arguments),
                &mut output,
                &mut io::sink(),
                &Cancellation::default(),
            )
            .unwrap_err()
        };
        match (&error, expected) {
            (RunError::FormulaAdmission(_), "formula")
            | (RunError::Observation(_), "observation") => {}
            _ => panic!("unexpected {expected} error: {error:?}"),
        }
        assert!(error.source().is_some(), "{error}");
        let message = error.to_string();
        if expected == "formula" {
            assert!(message.starts_with("source admission:"), "{message}");
            assert!(message.contains("bytes "), "{message}");
        }
        assert!(!std::str::from_utf8(&output).unwrap().contains("Answer:"));
    }
    let mut options = zetesis_cli::PublicationConfig::from(&options(&[]));
    options.observations.max_output_bytes = 20;
    let mut output = Vec::new();
    let failure = crate::support::prepared::human(
        "a.b.c.d.e.f.g.h. #show x.",
        &options,
        &mut output,
        &mut io::sink(),
        &Cancellation::default(),
    )
    .unwrap_err();
    let error = *failure.cause;
    assert!(matches!(
        error,
        RunError::ObservationOutputLimit { limit: 20, .. }
    ));
    assert!(error.source().is_none());
    assert!(error.to_string().contains("human Answer requires at least"));
    assert!(!std::str::from_utf8(&output).unwrap().contains("Answer:"));
}

#[test]
fn lower_layer_failures_preserve_typed_causes_at_the_public_cli_boundary() {
    let admission = zetesis_themelios::admit_formula(
        "p(.".to_owned(),
        zetesis_themelios::AdmissionOptions::default(),
        zetesis_themelios::ExpansionLimits::default(),
        zetesis_themelios::FormulaLimits::default(),
    )
    .unwrap_err();
    let error = RunError::FormulaAdmission(admission);
    assert!(
        error
            .source()
            .unwrap()
            .downcast_ref::<zetesis_themelios::FormulaFailure>()
            .is_some()
    );
    let diagnostic = error.to_string();
    assert!(diagnostic.starts_with("source admission:"));
    assert!(diagnostic.contains("<input>:1:3"), "{diagnostic}");
    assert!(diagnostic.contains("1 | p(."), "{diagnostic}");
    assert!(diagnostic.contains("to close this `(`"), "{diagnostic}");
}

#[test]
fn model_retention_failures_preserve_the_typed_cause() {
    let catalog = zetesis_core::AtomCatalog::new(Vec::new()).unwrap();
    let cause = zetesis_core::Model::from_positions(&catalog, [0]).unwrap_err();
    let expected = cause.to_string();
    let error = RunError::from(zetesis_solve::SolveError::Model(cause));
    assert_eq!(error.to_string(), expected);
    assert!(
        error
            .source()
            .unwrap()
            .downcast_ref::<zetesis_core::ModelError>()
            .is_some()
    );
}

#[test]
fn hybrid_device_admission_failure_precedes_device_discovery() {
    let mut options = options(&["--oracle", "countermodel", "--grounder", "lazy"]);
    options.backend = zetesis_cli::Backend::Gpu(Some(zetesis_backend::GpuApi::Metal));
    let mut output = Vec::new();
    let mut diagnostics = Vec::new();
    let error = run_with_diagnostics(
        "this source cannot parse".into(),
        &options,
        &mut output,
        &mut diagnostics,
        &Cancellation::default(),
    )
    .unwrap_err();
    assert!(matches!(error, RunError::FormulaAdmission(_)));
    assert!(error.source().is_some());
    let output = std::str::from_utf8(&output).unwrap();
    assert!(!output.contains("Answer:"));
    assert!(
        !output.contains("Backend:"),
        "no backend may be initialized"
    );
    assert!(!String::from_utf8(diagnostics).unwrap().contains("Backend:"));
}

#[test]
fn process_rejects_non_utf8_and_excessive_stdin_without_claiming_unsat() {
    for (arguments, input, expected) in [
        (
            vec!["--backend", "cpu", "--memory", "1"],
            b"a.".as_slice(),
            "source byte limit",
        ),
        (vec!["--backend", "cpu"], b"\xff".as_slice(), "UTF-8"),
        (
            vec!["--backend", "cpu", "-", "another.lp"],
            b"".as_slice(),
            "must be the only input",
        ),
    ] {
        let mut child = Command::new(env!("CARGO_BIN_EXE_zetesis"))
            .args(arguments)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(input).unwrap();
        let output = child.wait_with_output().unwrap();
        assert_eq!(output.status.code(), Some(2));
        assert_eq!(output.stdout, [] as [u8; 0]);
        let error = String::from_utf8(output.stderr).unwrap();
        assert!(error.contains(expected), "{error}");
        assert!(!error.contains("UNSATISFIABLE"));
    }
}

#[test]
fn device_output_failure_is_reported_before_adapter_discovery() {
    let error = zetesis_cli::devices(&mut BoundedWriter::new(0)).unwrap_err();
    output_error(&error);
}

#[test]
fn incomplete_summaries_propagate_deterministic_prefix_failures() {
    let mut requested =
        zetesis_cli::PublicationConfig::from(&options(&["--oracle", "countermodel"]));
    requested.solve.models = 1;
    let mut candidates =
        zetesis_cli::PublicationConfig::from(&options(&["--oracle", "countermodel"]));
    candidates.solve.max_candidates = 0;
    let mut work = zetesis_cli::PublicationConfig::from(&options(&["--oracle", "countermodel"]));
    work.solve.max_search_work = 0;
    for options in [requested, candidates, work] {
        let mut complete = Vec::new();
        let report = bounded_human(
            "{a}.",
            &options,
            &mut complete,
            &mut io::sink(),
            &Cancellation::default(),
        )
        .unwrap();
        assert_ne!(report.completion, Completion::Exhausted);
        let text = std::str::from_utf8(&complete).unwrap();
        let qualification = match report.completion {
            Completion::RequestedModels => "(answer limit reached)",
            Completion::Interrupted => "(search incomplete)",
            Completion::Exhausted => unreachable!("an incomplete scenario"),
        };
        assert!(text.contains(qualification));
        assert!(!text.contains("UNSATISFIABLE"));
        for capacity in 0..=before_timing(&complete) {
            let mut output = BoundedWriter::new(capacity);
            let error = bounded_human(
                "{a}.",
                &options,
                &mut output,
                &mut io::sink(),
                &Cancellation::default(),
            )
            .unwrap_err();
            output_error(&error);
            assert_eq!(output.bytes(), &complete[..capacity]);
        }
    }
}

#[cfg(not(feature = "gpu"))]
#[test]
fn cpu_only_inventory_propagates_failures_after_each_capability_record() {
    let mut complete = Vec::new();
    zetesis_cli::devices(&mut complete).unwrap();
    for capacity in 0..complete.len() {
        let mut output = BoundedWriter::new(capacity);
        let error = zetesis_cli::devices(&mut output).unwrap_err();
        output_error(&error);
        assert_eq!(output.bytes(), &complete[..capacity]);
    }
}

#[cfg(not(feature = "gpu"))]
#[test]
fn cpu_only_default_eager_routing_stays_on_the_cpu() {
    let mut options = options(&["--oracle", "countermodel", "--grounder", "eager"]);
    options.stats = true;
    options.statistics_view = StatisticsView::Records;
    let mut output = Vec::new();
    let mut diagnostics = Vec::new();
    let report = run_with_diagnostics(
        "{a}.".into(),
        &options,
        &mut output,
        &mut diagnostics,
        &Cancellation::default(),
    )
    .unwrap();
    assert_eq!(report.completion, Completion::Exhausted);
    assert_eq!(report.models, 2);
    let diagnostics = String::from_utf8(diagnostics).unwrap();
    assert!(
        diagnostics.contains("grounder: eager (requested eager)"),
        "{diagnostics}"
    );
    assert!(diagnostics.contains("Backend: cpu"), "{diagnostics}");
}

#[test]
fn device_inventory_exposes_availability_without_claiming_execution() {
    let mut output = Vec::new();
    let result = zetesis_cli::devices(&mut output);
    let output = String::from_utf8(output).unwrap();
    assert!(output.starts_with("CPU: available"));
    match result {
        Ok(()) => {
            assert!(output.contains("Backends: cpu (the default)"));
            assert!(!output.contains("status=PASS"));
        }
        #[cfg(feature = "gpu")]
        Err(RunError::Gpu(error)) => {
            // No native API is a valid inventory result on some targets. Other
            // failures remain test failures; physical devices are never required.
            assert_eq!(error.kind(), zetesis_wgpu::GpuErrorKind::AdapterUnavailable);
            assert!(output.contains("Compiled GPU APIs:"));
            assert!(!output.contains("Backends:"));
        }
        Err(error) => panic!("unexpected inventory failure: {error}"),
    }
}

#[test]
fn a_tiny_lazy_run_uses_the_cpu_by_default() {
    let mut options = options(&["--oracle", "countermodel", "--grounder", "lazy"]);
    options.stats = true;
    options.statistics_view = StatisticsView::Records;
    let mut output = Vec::new();
    let mut diagnostics = Vec::new();
    let report = run_with_diagnostics(
        "a.".into(),
        &options,
        &mut output,
        &mut diagnostics,
        &Cancellation::default(),
    )
    .unwrap();
    assert_eq!(report.completion, Completion::Exhausted);
    assert_eq!(report.models, 1);
    let diagnostics = String::from_utf8(diagnostics).unwrap();
    assert!(diagnostics.contains("Backend: cpu"), "{diagnostics}");
    // A lazy request takes the hybrid route, never a silent eager one.
    assert!(
        diagnostics.contains("Grounding: requested=lazy, effective=hybrid"),
        "{diagnostics}"
    );
    assert!(!diagnostics.contains("effective=eager"), "{diagnostics}");
}

#[cfg(not(feature = "gpu"))]
#[test]
fn cpu_only_binary_reports_explicit_gpu_unavailability_without_fallback() {
    for backend in ["gpu", "metal", "vulkan"] {
        let options =
            crate::support::options::plain(&["--backend", backend, "--oracle", "countermodel"]);
        let mut output = Vec::new();
        let error = run_with_diagnostics(
            "a.".into(),
            &options,
            &mut output,
            &mut io::sink(),
            &Cancellation::default(),
        )
        .unwrap_err();
        assert!(matches!(error, RunError::BackendUnavailable));
        assert!(error.source().is_none());
        assert!(error.to_string().contains("built without GPU support"));
        assert!(!std::str::from_utf8(&output).unwrap().contains("Answer:"));
    }
    let mut output = Vec::new();
    zetesis_cli::devices(&mut output).unwrap();
    let output = String::from_utf8(output).unwrap();
    assert!(output.contains("GPU: not compiled into this build"));
    assert!(!output.contains("Adapter:"));
    assert!(output.contains("Backends: cpu (the default)"));
}

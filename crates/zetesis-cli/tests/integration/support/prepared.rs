//! Typed failure injection after canonical source preparation. No removed CLI
//! flag is parsed here; tests set the existing publication or renderer limits.

use std::io::Write;
use zetesis_algebra::Cancellation;
use zetesis_cli::{
    AnswerRenderer, ColorMode, HumanRenderer, JsonRenderer, Options, PublicationConfig,
    PublicationOutcome, PublicationReport, Report, RunFailure, publish_prepared,
};
use zetesis_themelios::{AdmissionOptions, ExpansionLimits, FormulaLimits, ParsedSource};

pub(crate) fn config(arguments: &[&str]) -> PublicationConfig {
    PublicationConfig::from(&super::options::serial(arguments))
}

/// These callers test publication of a supported formula, independently of
/// source-admission failures and the CLI's route selection.
pub(crate) fn formula(
    source: &str,
    config: &PublicationConfig,
    renderer: &mut impl AnswerRenderer,
    diagnostics: &mut impl Write,
    cancellation: &Cancellation,
) -> Result<Report, RunFailure> {
    let prepared = ParsedSource::new(source.into(), AdmissionOptions::default())
        .unwrap()
        .prepare_formula(ExpansionLimits::default(), FormulaLimits::default())
        .unwrap();
    let admitted = zetesis_solve::ground_formula(prepared, config.solve.grounder, None).unwrap();
    publish_prepared(
        admitted.input(),
        config,
        renderer,
        diagnostics,
        cancellation,
    )
    .and_then(PublicationOutcome::into_legacy)
    .map(PublicationReport::into_report)
    .map_err(zetesis_cli::PublicationFailure::into_legacy)
}

/// The JSON document a publication of `source` under `config` writes,
/// within the record and atom bounds of `options`.
pub(crate) fn json(source: &str, options: &Options, config: &PublicationConfig) -> Vec<u8> {
    let mut output = Vec::new();
    formula(
        source,
        config,
        &mut JsonRenderer::new(
            &mut output,
            options.resources().json_record_bytes(),
            options.resources().formula_limits().theory.max_atoms,
        ),
        &mut Vec::new(),
        &Cancellation::default(),
    )
    .unwrap();
    output
}

pub(crate) fn human(
    source: &str,
    config: &PublicationConfig,
    output: &mut impl Write,
    diagnostics: &mut impl Write,
    cancellation: &Cancellation,
) -> Result<Report, RunFailure> {
    formula(
        source,
        config,
        &mut HumanRenderer::new(
            output,
            ColorMode::Never,
            config.observations.max_output_bytes,
        ),
        diagnostics,
        cancellation,
    )
}

pub(crate) fn formula_run(
    source: &str,
    arguments: &[&str],
    configure: impl FnOnce(&mut PublicationConfig),
) -> (Result<Report, zetesis_cli::RunError>, String, String) {
    let mut config = config(arguments);
    configure(&mut config);
    let mut output = Vec::new();
    let mut diagnostics = Vec::new();
    let result = human(
        source,
        &config,
        &mut output,
        &mut diagnostics,
        &Cancellation::default(),
    )
    .map_err(|failure| *failure.cause);
    (
        result,
        String::from_utf8(output).unwrap(),
        String::from_utf8(diagnostics).unwrap(),
    )
}

/// Bounded source admission remains a typed library operation. A refusal never
/// reaches the renderer; the ordinary CLI's policy is tested separately.
pub(crate) fn bounded_admission(
    source: &str,
    expansion: ExpansionLimits,
    limits: &FormulaLimits,
) -> (Result<Report, zetesis_cli::RunError>, String) {
    let mut output = Vec::new();
    let result = (|| {
        let admitted = zetesis_themelios::admit_formula(
            source.into(),
            AdmissionOptions::default(),
            expansion,
            *limits,
        )
        .map_err(zetesis_cli::RunError::FormulaAdmission)?;
        let config = config(&["--oracle", "countermodel"]);
        publish_prepared(
            zetesis_cli::PreparedInput::formula(&admitted),
            &config,
            &mut HumanRenderer::new(
                &mut output,
                ColorMode::Never,
                config.observations.max_output_bytes,
            ),
            &mut std::io::sink(),
            &Cancellation::default(),
        )
        .and_then(PublicationOutcome::into_legacy)
        .map(PublicationReport::into_report)
        .map_err(|failure| *failure.into_legacy().cause)
    })();
    (result, String::from_utf8(output).unwrap())
}

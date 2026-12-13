//! One case: its contract read, each family its claims read collected once,
//! and the claims judged in the order written.
//!
//! A scenario adds `:- not l.` for each assumption `l` and `:- l.` for each
//! `not l` to the end of the program's sealed copy, which selects exactly the
//! answer sets that agree with the assumptions. An optimal search of a
//! program without an objective is the all-answer search, and serves both
//! ranges.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::num::NonZeroUsize;
use std::path::PathBuf;
use std::time::Instant;

use zetesis_algebra::{Cancellation, Stop as Signal};
use zetesis_core::retention::ModelRetention;
use zetesis_core::{ValueLimits, ValueNode};
use zetesis_solve::shown_family::{ShownError, ShownFamily, ShownLimits};
use zetesis_solve::{AnswerSelection, Resources};
use zetesis_themelios::{GroundingOptions, SealedSources, SourceBundle};
use zetesis_validation::examples::{Case, Corpus};

use super::{Fault, Mismatch, Outcome, Profile, Refusal, Stop, Summary};
use crate::check::{CheckError, Judgement, judge};
use crate::contract::{Assumption, Range, Solver, read};
use zetesis_solve::query::QueryError;

/// What a case's thread owns: the program and every file it reads, sealed.
pub(super) struct Input {
    id: String,
    root: PathBuf,
    path: String,
    text: String,
    files: Vec<(String, Vec<u8>)>,
}

impl Input {
    pub(super) fn new(corpus: &Corpus<()>, case: &Case<()>) -> Self {
        let files: Vec<(String, Vec<u8>)> = case
            .transitive_source_paths()
            .iter()
            .filter_map(|path| corpus.files().iter().find(|file| file.path() == path))
            .map(|file| (file.path().to_owned(), file.source().as_bytes().to_vec()))
            .collect();
        let text = files
            .first()
            .map(|(_, bytes)| String::from_utf8_lossy(bytes).into_owned())
            .unwrap_or_default();
        Self {
            id: case.id().to_owned(),
            root: corpus.root().to_path_buf(),
            path: case.path().to_owned(),
            text,
            files,
        }
    }

    pub(super) fn id(&self) -> &str {
        &self.id
    }
}

/// A case's outcome and the complete families it read.
pub(super) struct Ran {
    pub(super) outcome: Outcome,
    pub(super) families: Vec<Summary>,
}

impl Ran {
    pub(super) const fn outcome(outcome: Outcome) -> Self {
        Self {
            outcome,
            families: Vec::new(),
        }
    }
}

/// One collected family: its scenario and the ranges it serves.
struct Read {
    scenario: Vec<Assumption>,
    serves: Vec<Range>,
    family: ShownFamily,
}

pub(super) fn run(
    input: &Input,
    threads: NonZeroUsize,
    profile: Profile,
    token: &Cancellation,
    deadline: Instant,
) -> Ran {
    let contract = match read(&input.text) {
        Ok(Some(contract)) => contract,
        Ok(None) => return Ran::outcome(Outcome::Error(Fault::Contract("no contract".into()))),
        Err(error) => return Ran::outcome(Outcome::Error(Fault::Contract(error.to_string()))),
    };
    if contract.solver() == Solver::Clingcon {
        return Ran::outcome(Outcome::Refused(Refusal::Clingcon));
    }
    if contract
        .claims()
        .iter()
        .any(|claim| claim.reading().assigns())
    {
        return Ran::outcome(Outcome::Refused(Refusal::Clingcon));
    }
    // Optimal searches first: one of a program without an objective covers
    // every answer set and serves the all-answer claims too.
    let mut searches: Vec<(&[Assumption], Range)> = contract
        .claims()
        .iter()
        .map(|claim| (claim.scenario(), claim.reading().range()))
        .collect();
    searches.sort_by_key(|(_, range)| *range != Range::Optimal);
    let allowance = ShownLimits {
        display_bytes: profile.answer_bytes,
        ..ShownLimits::default()
    };
    let reads = match read_families(input, &searches, threads, allowance, token) {
        Ok(reads) => reads,
        Err((outcome, reads)) => {
            return Ran {
                outcome,
                families: summaries(&reads),
            };
        }
    };
    let outcome = verdict(&contract, &reads, token, deadline);
    Ran {
        outcome,
        families: summaries(&reads),
    }
}

/// The family each search reads, in order, sharing one `allowance` for the
/// whole case: display bytes spent by one search are not available to the
/// next, and one retention ledger charges every family's interpretations,
/// each distinct catalog once, against `allowance.retained_bytes`, since
/// every family is held until the claims are judged. A search that does not complete ends the reading, with its
/// outcome and the families already read.
fn read_families(
    input: &Input,
    searches: &[(&[Assumption], Range)],
    threads: NonZeroUsize,
    allowance: ShownLimits,
    token: &Cancellation,
) -> Result<Vec<Read>, (Outcome, Vec<Read>)> {
    let mut reads: Vec<Read> = Vec::new();
    let mut bytes = 0;
    let mut retention = ModelRetention::default();
    for &(scenario, range) in searches {
        if family(&reads, scenario, range).is_some() {
            continue;
        }
        let selection = match range {
            Range::All => AnswerSelection::All,
            Range::Optimal => AnswerSelection::Optimal,
        };
        let limits = ShownLimits {
            display_bytes: allowance.display_bytes - bytes,
            ..allowance
        };
        let family = match collect(
            input,
            scenario,
            selection,
            threads,
            limits,
            &mut retention,
            token,
        ) {
            Ok(family) => family,
            Err(outcome) => return Err((outcome, reads)),
        };
        bytes += family.display_bytes();
        // An optimal search of a program without an objective covered every
        // answer set: it is the all-answer family too, and an optimal claim
        // reading it is refused by `judge`.
        let serves = if family.selection() == selection {
            vec![range]
        } else {
            vec![Range::All, Range::Optimal]
        };
        reads.push(Read {
            scenario: scenario.to_vec(),
            serves,
            family,
        });
    }
    Ok(reads)
}

/// The read a claim of `scenario` over `range` reads, once collected.
fn family<'r>(reads: &'r [Read], scenario: &[Assumption], range: Range) -> Option<&'r Read> {
    reads
        .iter()
        .find(|read| read.scenario == scenario && read.serves.contains(&range))
}

/// The contract's outcome over `reads`, unless the case stopped by the time
/// it is reached: a verdict after the case's `deadline` or cancellation is
/// not the case's, since its time is spent. The clock is read here, since a
/// poll samples it only now and then.
fn verdict(
    contract: &crate::contract::Contract,
    reads: &[Read],
    token: &Cancellation,
    deadline: Instant,
) -> Outcome {
    match judgement(contract, reads, token) {
        Outcome::Passed | Outcome::Failed(_) if token.poll().is_err() => {
            Outcome::Inconclusive(stopped(token, "the case's time".into()))
        }
        Outcome::Passed | Outcome::Failed(_) if Instant::now() >= deadline => {
            Outcome::Inconclusive(Stop::Deadline)
        }
        outcome => outcome,
    }
}

/// The contract's outcome: a fault of any claim's preconditions first, as
/// elenctic reports a contract error before any verdict, then each claim in
/// written order.
fn judgement(
    contract: &crate::contract::Contract,
    reads: &[Read],
    token: &Cancellation,
) -> Outcome {
    let judged = match preconditions(contract, reads) {
        Ok(judged) => judged,
        Err(outcome) => return outcome,
    };
    for (claim, read) in judged {
        match judge(claim.reading(), &read.family, token) {
            Ok(Judgement::Holds) => {}
            Ok(Judgement::Fails { expected, found }) => {
                return Outcome::Failed(Mismatch {
                    line: claim.line(),
                    expected,
                    found,
                });
            }
            Err(error) => return check_error(error, claim.line(), token),
        }
    }
    Outcome::Passed
}

/// Each claim with the family it is judged on, or the outcome of the first
/// claim whose preconditions fail.
fn preconditions<'a>(
    contract: &'a crate::contract::Contract,
    reads: &'a [Read],
) -> Result<Vec<(&'a crate::contract::Claim, &'a Read)>, Outcome> {
    let mut judged = Vec::new();
    for claim in contract.claims() {
        if claim.reading().assigns() {
            return Err(Outcome::Refused(Refusal::Clingcon));
        }
        let range = claim.reading().range();
        let Some(read) = family(reads, claim.scenario(), range) else {
            return Err(Outcome::Error(Fault::Check(
                "no family was collected for a claim".into(),
            )));
        };
        if range == Range::Optimal && read.family.selection() == AnswerSelection::All {
            return Err(Outcome::Error(Fault::Check(format!(
                "line {}: {}",
                claim.line(),
                CheckError::NoObjective
            ))));
        }
        judged.push((claim, read));
    }
    Ok(judged)
}

/// The outcome of a claim the judge could not decide: a refusal, an
/// exhausted allowance, a stop, or a fault of the check.
fn check_error(error: CheckError, line: usize, token: &Cancellation) -> Outcome {
    match error {
        CheckError::Clingcon => Outcome::Refused(Refusal::Clingcon),
        CheckError::Query(QueryError::Rows { limit }) => Outcome::Inconclusive(Stop::Allowance(
            format!("line {line}: a query's bindings exceed {limit} rows"),
        )),
        CheckError::Query(
            error @ QueryError::Value(
                zetesis_core::ValueError::Limit { .. } | zetesis_core::ValueError::Allocation,
            ),
        ) => Outcome::Inconclusive(Stop::Allowance(format!("line {line}: {error}"))),
        CheckError::Query(QueryError::Stopped(_)) => {
            Outcome::Inconclusive(stopped(token, "a query".into()))
        }
        error => Outcome::Error(Fault::Check(format!("line {line}: {error}"))),
    }
}

/// Admit the program under `scenario` and collect the family of `selection`.
fn collect(
    input: &Input,
    scenario: &[Assumption],
    selection: AnswerSelection,
    threads: NonZeroUsize,
    limits: ShownLimits,
    retention: &mut ModelRetention,
    token: &Cancellation,
) -> Result<ShownFamily, Outcome> {
    let resources = Resources::new(Resources::REFERENCE_MEMORY, threads);
    let bundle = bundle(input, scenario, resources.bundle_limits())?;
    let config = zetesis_solve::SolveConfig {
        models: 0,
        ..resources.solve_config()
    };
    let admitted = zetesis_themelios::prepare_bundle_formula_with_cancellation(
        bundle,
        bundle_options(resources),
        resources.expansion_limits(),
        resources.formula_limits(),
        token,
    )
    .and_then(|prepared| {
        let prepared = prepared
            .with_grounding_options(GroundingOptions {
                joins: zetesis_themelios::JoinStrategy::default(),
                workers: Some(threads),
            })
            .with_domain_analysis(Some(zetesis_themelios::DomainLimits::default()));
        zetesis_solve::prepare_bundle_execution(prepared, &config, None)
    });
    let execution = match admitted {
        Ok(execution) => execution,
        Err(failure) if failure.error().interruption().is_some() => {
            return Err(Outcome::Inconclusive(stopped(token, failure.to_string())));
        }
        // A ceiling says the program needs more than it was allowed, not
        // that zetesis does not support it.
        Err(failure) if failure.error().is_resource_limit() => {
            return Err(Outcome::Inconclusive(Stop::Allowance(failure.to_string())));
        }
        Err(failure) => {
            return Err(Outcome::Refused(Refusal::Admission(failure.to_string())));
        }
    };
    ShownFamily::collect(
        execution.input(),
        execution.metadata(),
        selection,
        config,
        limits,
        retention,
        token,
    )
    .map_err(|error| shown_error(&error, token))
}

/// The case's source bundle, built from the bytes the corpus read, with the
/// scenario's constraints appended to the program. The bundle must read
/// exactly the files the corpus resolved for the program, whose digests the
/// report records: a file resolved and not read, which the sealed sources
/// allow, is refused as a bundle fault; a file read and not resolved cannot
/// occur, since the sealed sources hold no other.
fn bundle(
    input: &Input,
    scenario: &[Assumption],
    limits: zetesis_themelios::BundleLimits,
) -> Result<SourceBundle, Outcome> {
    let program = sealed_bundle(input, &input.text, limits)?;
    if scenario.is_empty() {
        return Ok(program);
    }
    let text = scenario_text(&input.text, scenario, &program.constant_names())?;
    sealed_bundle(input, &text, limits)
}

/// The bundle of the case with `text` as its program, which must read every
/// file the corpus resolved for the case.
fn sealed_bundle(
    input: &Input,
    text: &str,
    limits: zetesis_themelios::BundleLimits,
) -> Result<SourceBundle, Outcome> {
    let mut sealed = SealedSources::new(&input.root);
    for (path, bytes) in &input.files {
        sealed.insert(path, bytes.clone());
    }
    sealed.insert(&input.path, text.as_bytes().to_vec());
    let bundle = SourceBundle::load_sealed([input.root.join(&input.path)], &sealed, limits)
        .map_err(|error| match error {
            zetesis_themelios::BundleError::Limit { .. } => {
                Outcome::Inconclusive(Stop::Allowance(error.to_string()))
            }
            error => Outcome::Error(Fault::Bundle(error.to_string())),
        })?;
    let read: BTreeSet<&std::path::Path> = bundle
        .sources()
        .iter()
        .map(zetesis_themelios::BundleSource::path)
        .collect();
    let unread: Vec<&str> = input
        .files
        .iter()
        .map(|(path, _)| path.as_str())
        .filter(|path| !read.contains(input.root.join(path).as_path()))
        .collect();
    if unread.is_empty() {
        Ok(bundle)
    } else {
        Err(Outcome::Error(Fault::Bundle(format!(
            "the program does not read {}, which the corpus resolved for it",
            unread.join(", ")
        ))))
    }
}

fn bundle_options(resources: Resources) -> zetesis_themelios::BundleAdmissionOptions {
    let admission = resources.admission_options();
    zetesis_themelios::BundleAdmissionOptions {
        max_syntax_nodes: admission.max_syntax_nodes,
        max_syntax_depth: admission.max_syntax_depth,
        max_body_elements: admission.max_body_elements,
        core_limits: admission.core_limits,
    }
}

/// The program's text with the scenario's constraints after it.
/// The program `text` with one constraint per assumption of `scenario`,
/// which selects exactly the answer sets agreeing with it.
///
/// An assumption is a ground atom: a symbol among its arguments is that
/// symbol, while the program's text, the constraint's included, has every
/// name in `constants` replaced by its value. No answer set holds an atom
/// with such a name among its arguments, so its assumption is decided here
/// rather than spelled into the program: assumed to hold, it selects no
/// answer set (`:- #true.`); assumed not to hold, it selects every one.
fn scenario_text(
    text: &str,
    scenario: &[Assumption],
    constants: &BTreeSet<String>,
) -> Result<String, Outcome> {
    let mut program = text.to_owned();
    for assumption in scenario {
        if names_constant(assumption.atom(), constants) {
            if assumption.holds() {
                program.push_str("\n:- #true.");
            }
            continue;
        }
        let atom = assumption
            .atom()
            .shown_value(ValueLimits::default())
            .map_err(|error| Outcome::Error(Fault::Contract(error.to_string())))?;
        let negation = if assumption.holds() { "not " } else { "" };
        let _ = write!(program, "\n:- {negation}{atom}.");
    }
    Ok(program)
}

/// Whether one of `atom`'s arguments contains a constant named in
/// `constants`, of either sign, at any depth.
fn names_constant(atom: &zetesis_core::Atom, constants: &BTreeSet<String>) -> bool {
    atom.values().iter().any(|value| {
        value.preorder().iter().any(|node| match node {
            ValueNode::Symbol(name) | ValueNode::Function { name, arity: 0, .. } => {
                constants.contains(name)
            }
            _ => false,
        })
    })
}

/// Why a family was not returned, as the case's outcome.
fn shown_error(error: &ShownError, token: &Cancellation) -> Outcome {
    match error {
        ShownError::Incomplete(_) => Outcome::Inconclusive(stopped(token, error.to_string())),
        ShownError::DisplayBytes => Outcome::Inconclusive(Stop::AnswerBudget),
        ShownError::Retained(_) => Outcome::Inconclusive(Stop::Allowance(error.to_string())),
        ShownError::Solve(failure)
            if failure
                .semantic()
                .and_then(zetesis_solve::SemanticOutcome::interruption)
                .is_some() =>
        {
            Outcome::Inconclusive(stopped(token, error.to_string()))
        }
        ShownError::View(view) => view_error(view, error, token),
        ShownError::Value(value) if value.is_resource_refusal() => {
            Outcome::Inconclusive(Stop::Allowance(error.to_string()))
        }
        ShownError::Solve(_) | ShownError::Value(_) => {
            Outcome::Error(Fault::Solver(error.to_string()))
        }
    }
}

/// Why a `#show` view was not evaluated, as the case's outcome.
fn view_error(
    view: &zetesis_themelios::observation::Error,
    error: &ShownError,
    token: &Cancellation,
) -> Outcome {
    match view.kind() {
        zetesis_themelios::observation::ErrorKind::Limit { .. } => {
            Outcome::Inconclusive(Stop::Allowance(error.to_string()))
        }
        zetesis_themelios::observation::ErrorKind::Stopped(_) => {
            Outcome::Inconclusive(stopped(token, error.to_string()))
        }
        _ => Outcome::Error(Fault::Solver(error.to_string())),
    }
}

/// The stop a token reports, or else the reason given.
fn stopped(token: &Cancellation, reason: String) -> Stop {
    match token.poll() {
        Err(Signal::Cancelled) => Stop::Cancelled,
        Err(Signal::Deadline) => Stop::Deadline,
        _ => Stop::Allowance(reason),
    }
}

fn summaries(reads: &[Read]) -> Vec<Summary> {
    reads
        .iter()
        .map(|read| {
            let family = &read.family;
            Summary {
                scenario: read
                    .scenario
                    .iter()
                    .map(|assumption| {
                        let atom = assumption
                            .atom()
                            .shown_value(ValueLimits::default())
                            .map_or_else(|_| "?".into(), |value| value.to_string());
                        if assumption.holds() {
                            atom
                        } else {
                            format!("not {atom}")
                        }
                    })
                    .collect(),
                optimal: family.selection() == AnswerSelection::Optimal,
                satisfiable: !family.answer_sets().is_empty(),
                answer_sets: family.answer_sets().len() as u64,
                displays: family.displays().len() as u64,
                shown_sets: family.shown_sets().len() as u64,
                cost: family.cost().map(<[i64]>::to_vec),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An input of `files`, the first the program, under `root`.
    fn input(root: &std::path::Path, files: &[(&str, &str)]) -> Input {
        Input {
            id: "case".to_owned(),
            root: root.to_path_buf(),
            path: files[0].0.to_owned(),
            text: files[0].1.to_owned(),
            files: files
                .iter()
                .map(|(path, text)| ((*path).to_owned(), text.as_bytes().to_vec()))
                .collect(),
        }
    }

    fn limits() -> zetesis_themelios::BundleLimits {
        Resources::new(Resources::REFERENCE_MEMORY, NonZeroUsize::MIN).bundle_limits()
    }

    #[test]
    fn a_bundle_reading_every_resolved_file_is_built() {
        let root = tempfile::tempdir().unwrap();
        let files = [("p.lp", "#include \"q.lp\".\na :- b."), ("q.lp", "b.")];
        let bundle = bundle(&input(root.path(), &files), &[], limits()).unwrap();
        assert_eq!(bundle.sources().len(), 2);
    }

    /// The outcome of the case `program`, at one thread with ample limits.
    fn outcome(program: &str) -> Outcome {
        let root = tempfile::tempdir().unwrap();
        let profile = Profile {
            deadline: std::time::Duration::from_mins(1),
            answer_bytes: 1 << 20,
        };
        run(
            &input(root.path(), &[("p.lp", program)]),
            NonZeroUsize::MIN,
            profile,
            &Cancellation::default(),
            Instant::now() + profile.deadline,
        )
        .outcome
    }

    #[test]
    fn a_verdict_reached_after_the_case_stopped_is_inconclusive() {
        let root = tempfile::tempdir().unwrap();
        let input = input(root.path(), &[("p.lp", "% @expect sat\na.\n")]);
        let contract = read(&input.text).unwrap().unwrap();
        let family = collect(
            &input,
            &[],
            AnswerSelection::All,
            NonZeroUsize::MIN,
            ShownLimits::default(),
            &mut ModelRetention::default(),
            &Cancellation::default(),
        )
        .unwrap();
        let reads = [Read {
            scenario: Vec::new(),
            serves: vec![Range::All],
            family,
        }];
        let token = Cancellation::default();
        let later = Instant::now() + std::time::Duration::from_mins(1);
        assert_eq!(verdict(&contract, &reads, &token, later), Outcome::Passed);
        token.cancel();
        assert_eq!(
            verdict(&contract, &reads, &token, later),
            Outcome::Inconclusive(Stop::Cancelled)
        );
    }

    /// The outcome of collecting the families of `program`'s one claim
    /// under `limits`.
    fn limited(program: &str, limits: ShownLimits) -> Outcome {
        let root = tempfile::tempdir().unwrap();
        let input = input(root.path(), &[("p.lp", program)]);
        let searches: &[(&[Assumption], Range)] = &[(&[], Range::All)];
        let Err((outcome, _)) = read_families(
            &input,
            searches,
            NonZeroUsize::MIN,
            limits,
            &Cancellation::default(),
        ) else {
            panic!("the family exceeds its limits");
        };
        outcome
    }

    #[test]
    fn a_shown_value_beyond_its_limits_is_an_exhausted_allowance() {
        let limits = ShownLimits {
            values: zetesis_core::ValueLimits {
                max_nodes: 1,
                ..zetesis_core::ValueLimits::default()
            },
            ..ShownLimits::default()
        };
        let outcome = limited("% @expect sat\np(f(1)).\n", limits);
        let Outcome::Inconclusive(Stop::Allowance(detail)) = outcome else {
            panic!("{outcome:?}");
        };
        assert!(detail.starts_with("shown value not built: "), "{detail}");
    }

    #[test]
    fn a_view_beyond_its_limits_is_an_exhausted_allowance() {
        let limits = ShownLimits {
            observations: zetesis_themelios::observation::Limits {
                max_output_bytes: 1,
                ..zetesis_themelios::observation::Limits::default()
            },
            ..ShownLimits::default()
        };
        let outcome = limited("% @expect sat\np(1). p(2).\n#show q(X) : p(X).\n", limits);
        let Outcome::Inconclusive(Stop::Allowance(detail)) = outcome else {
            panic!("{outcome:?}");
        };
        assert!(detail.starts_with("display not evaluated: "), "{detail}");
    }

    #[test]
    fn each_undecided_claim_has_the_outcome_of_its_cause() {
        let cancelled = Cancellation::default();
        cancelled.cancel();
        let stop = cancelled.poll().unwrap_err();
        let token = Cancellation::default();
        let allowance = |detail: &str| Outcome::Inconclusive(Stop::Allowance(detail.into()));
        let cases = [
            (
                CheckError::Clingcon,
                &token,
                Outcome::Refused(Refusal::Clingcon),
            ),
            (
                CheckError::Query(QueryError::Rows { limit: 3 }),
                &token,
                allowance("line 7: a query's bindings exceed 3 rows"),
            ),
            (
                CheckError::Query(QueryError::Value(zetesis_core::ValueError::Allocation)),
                &token,
                allowance(&format!(
                    "line 7: {}",
                    QueryError::Value(zetesis_core::ValueError::Allocation)
                )),
            ),
            (
                CheckError::Query(QueryError::Stopped(stop)),
                &cancelled,
                Outcome::Inconclusive(Stop::Cancelled),
            ),
            (
                CheckError::Query(QueryError::Shape),
                &token,
                Outcome::Error(Fault::Check(format!(
                    "line 7: {}",
                    CheckError::Query(QueryError::Shape)
                ))),
            ),
        ];
        for (error, token, outcome) in cases {
            assert_eq!(check_error(error, 7, token), outcome);
        }
    }

    #[test]
    fn a_search_cancelled_before_it_starts_is_cancelled() {
        let cancelled = Cancellation::default();
        cancelled.cancel();
        assert_eq!(
            stopped_search(&cancelled),
            Outcome::Inconclusive(Stop::Cancelled)
        );
    }

    #[test]
    fn a_search_past_its_deadline_is_at_the_deadline() {
        let past = Cancellation::default().until(std::time::Instant::now());
        assert_eq!(stopped_search(&past), Outcome::Inconclusive(Stop::Deadline));
    }

    /// The outcome of collecting a family whose search `token` stops.
    fn stopped_search(token: &Cancellation) -> Outcome {
        let root = tempfile::tempdir().unwrap();
        let input = input(root.path(), &[("p.lp", "% @expect sat\n{a(1..4)}.\n")]);
        let searches: &[(&[Assumption], Range)] = &[(&[], Range::All)];
        let Err((outcome, _)) = read_families(
            &input,
            searches,
            NonZeroUsize::MIN,
            ShownLimits::default(),
            token,
        ) else {
            panic!("a stopped search returns no family");
        };
        outcome
    }

    #[test]
    fn retained_catalogs_are_charged_across_the_case_s_searches() {
        // Each scenario prepares its own input, so each family holds its own
        // catalog; the case may hold exactly the first family's payload.
        let root = tempfile::tempdir().unwrap();
        let program = "% @expect sat\n% @count 2\n% @count 1 assuming { a }\n{a}.\n";
        let input = input(root.path(), &[("p.lp", program)]);
        let contract = read(&input.text).unwrap().unwrap();
        let searches: Vec<(&[Assumption], Range)> = contract
            .claims()
            .iter()
            .map(|claim| (claim.scenario(), claim.reading().range()))
            .collect();
        let mut first = ModelRetention::default();
        collect(
            &input,
            &[],
            AnswerSelection::All,
            NonZeroUsize::MIN,
            ShownLimits::default(),
            &mut first,
            &Cancellation::default(),
        )
        .unwrap();
        let allowance = ShownLimits {
            retained_bytes: first.payload().bytes,
            ..ShownLimits::default()
        };
        let Err((outcome, reads)) = read_families(
            &input,
            &searches,
            NonZeroUsize::MIN,
            allowance,
            &Cancellation::default(),
        ) else {
            panic!("the second family fits only a per-search allowance");
        };
        assert!(matches!(outcome, Outcome::Inconclusive(Stop::Allowance(_))));
        assert_eq!(reads.len(), 1);
    }

    #[test]
    fn a_verdict_at_the_deadline_is_inconclusive_before_a_poll_sees_it() {
        // A token whose clock no poll has sampled since the deadline passed.
        let root = tempfile::tempdir().unwrap();
        let input = input(root.path(), &[("p.lp", "% @expect sat\na.\n")]);
        let contract = read(&input.text).unwrap().unwrap();
        let family = collect(
            &input,
            &[],
            AnswerSelection::All,
            NonZeroUsize::MIN,
            ShownLimits::default(),
            &mut ModelRetention::default(),
            &Cancellation::default(),
        )
        .unwrap();
        let reads = [Read {
            scenario: Vec::new(),
            serves: vec![Range::All],
            family,
        }];
        assert_eq!(
            verdict(&contract, &reads, &Cancellation::default(), Instant::now()),
            Outcome::Inconclusive(Stop::Deadline)
        );
    }

    #[test]
    fn an_assumption_naming_a_constant_reads_the_symbol_not_its_value() {
        // elenctic 1.1.0 passes this contract: `p(n)` is the ground atom whose
        // argument is the symbol `n`, which no answer set holds once `#const`
        // has replaced `n` throughout the program.
        let program = "% @expect unsat assuming { p(n) }\n\
                       % @expect sat assuming { not p(n) }\n\
                       % @count 1 assuming { not p(n) }\n\
                       #const n = 1.\np(1).\n";
        assert_eq!(outcome(program), Outcome::Passed);
    }

    #[test]
    fn a_cost_claim_without_an_objective_is_an_error_before_a_failed_count() {
        // elenctic reports the contract fault, not the count's mismatch.
        let outcome = outcome("% @expect sat\n% @count 3\n% @cost { 0 }\n{a}.\n");
        assert!(
            matches!(&outcome, Outcome::Error(Fault::Check(detail)) if detail.contains("objective")),
            "{outcome:?}"
        );
    }

    #[test]
    fn a_resolved_file_the_bundle_does_not_read_is_a_bundle_fault() {
        // The corpus resolved `q.lp` for this program, which does not include
        // it: the bytes digested would not be the bytes judged.
        let root = tempfile::tempdir().unwrap();
        let files = [("p.lp", "a."), ("q.lp", "b.")];
        let Err(Outcome::Error(Fault::Bundle(detail))) =
            bundle(&input(root.path(), &files), &[], limits())
        else {
            panic!("the bundle and the corpus disagree");
        };
        assert!(detail.contains("q.lp"), "{detail}");
    }

    /// The case `program` run at one thread with ample limits.
    fn ran(program: &str) -> Ran {
        let root = tempfile::tempdir().unwrap();
        let profile = Profile {
            deadline: std::time::Duration::from_mins(1),
            answer_bytes: 1 << 20,
        };
        run(
            &input(root.path(), &[("p.lp", program)]),
            NonZeroUsize::MIN,
            profile,
            &Cancellation::default(),
            Instant::now() + profile.deadline,
        )
    }

    #[test]
    fn a_negated_constant_in_an_assumption_reads_the_symbol() {
        // elenctic 1.1.0 passes this contract: `-c` is the symbol negated,
        // never `-1`.
        let program = "% @expect sat\n% @count 0 assuming { p(-c) }\n\
                       #const c = 1.\n{p(-1)}.\n";
        assert_eq!(outcome(program), Outcome::Passed);
    }

    #[test]
    fn an_assumption_on_a_number_is_spelled_into_the_program() {
        let program = "% @expect sat\n% @count 1 assuming { p(1) }\n{p(1)}.\n";
        assert_eq!(outcome(program), Outcome::Passed);
    }

    #[test]
    fn an_optimal_search_without_an_objective_serves_every_claim() {
        // Without an objective the optimal search covers every answer set,
        // so one search serves both claims (the optimal one is refused).
        let program = "% @expect sat\n% @count 2\n% @count optimal 2\n{a}.\n";
        assert_eq!(ran(program).families.len(), 1);
    }

    #[test]
    fn a_count_of_all_answer_sets_does_not_read_the_optimal_family() {
        let program = "% @expect sat\n% @count 2\n% @count optimal 1\n\
                       {a}. #minimize { 1 : a }.\n";
        assert_eq!(outcome(program), Outcome::Passed);
    }

    /// The searches of `program`'s claims, in claim order.
    fn searches(contract: &crate::contract::Contract) -> Vec<(&[Assumption], Range)> {
        contract
            .claims()
            .iter()
            .map(|claim| (claim.scenario(), claim.reading().range()))
            .collect()
    }

    /// The display bytes of the family of each scenario, read alone.
    fn display_bytes(input: &Input, searches: &[(&[Assumption], Range)]) -> u64 {
        let mut scenarios: Vec<&[Assumption]> =
            searches.iter().map(|&(scenario, _)| scenario).collect();
        scenarios.dedup();
        scenarios
            .into_iter()
            .map(|scenario| {
                collect(
                    input,
                    scenario,
                    AnswerSelection::All,
                    NonZeroUsize::MIN,
                    ShownLimits::default(),
                    &mut ModelRetention::default(),
                    &Cancellation::default(),
                )
                .unwrap()
                .display_bytes()
            })
            .sum()
    }

    #[test]
    fn display_bytes_of_exactly_the_case_s_budget_are_admitted() {
        let root = tempfile::tempdir().unwrap();
        let program = "% @expect sat\n% @count 2\n% @count 1 assuming { a }\n{a}.\n";
        let input = input(root.path(), &[("p.lp", program)]);
        let contract = read(&input.text).unwrap().unwrap();
        let searches = searches(&contract);
        let allowance = ShownLimits {
            display_bytes: display_bytes(&input, &searches),
            ..ShownLimits::default()
        };
        let reads = read_families(
            &input,
            &searches,
            NonZeroUsize::MIN,
            allowance,
            &Cancellation::default(),
        );
        assert_eq!(reads.map(|reads| reads.len()).ok(), Some(2));
    }

    #[test]
    fn display_bytes_of_every_search_are_charged_to_one_budget() {
        let root = tempfile::tempdir().unwrap();
        let program = "% @expect sat\n% @count 2\n% @count 1 assuming { a }\n{a}.\n";
        let input = input(root.path(), &[("p.lp", program)]);
        let contract = read(&input.text).unwrap().unwrap();
        let searches = searches(&contract);
        let allowance = ShownLimits {
            display_bytes: display_bytes(&input, &searches) - 1,
            ..ShownLimits::default()
        };
        let Err((outcome, reads)) = read_families(
            &input,
            &searches,
            NonZeroUsize::MIN,
            allowance,
            &Cancellation::default(),
        ) else {
            panic!("the second family fits only a budget of its own");
        };
        assert_eq!(outcome, Outcome::Inconclusive(Stop::AnswerBudget));
        assert_eq!(reads.len(), 1);
    }
}

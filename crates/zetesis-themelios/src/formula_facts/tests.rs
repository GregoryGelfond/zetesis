//! The fact arena against the rule form it replaces.
//!
//! Each program is compiled twice on this thread: with every fact as a rule
//! with an empty body (the reference path), and with facts in the arena. Both
//! must publish the same support rounds, evaluate the same exact activity,
//! ground the same theory (atoms, nodes, roots, origins, producers, objectives
//! and projection), defer the same terminal definitions and reconstruct the same
//! answer from them. The receipts may differ only where the arena skips work:
//! `Origins` falls by each fact row's evidence, which the fact rule charged a
//! second time for its own vector.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use zetesis_algebra::Cancellation;
use zetesis_core::{Model, ValueLimits};

use super::{FactBlock, Item};
use crate::formula_ir::testing::with_facts_as_rules;
use crate::formula_support::facts::rounds;
use crate::{
    BundleAdmissionOptions, BundleLimits, ExpansionLimits, FormulaLimits, FormulaMaterialization,
    SourceAdmission, SourceBundle,
};

/// Everything both paths must agree on, rendered for comparison.
#[derive(Debug, Default, PartialEq, Eq)]
struct Observed {
    /// Exact normalized source, all nested evidence, graph and class verdicts.
    analysis: String,
    /// Exact source evaluation: support rounds, atoms and selection.
    source: String,
    /// Full grounding: support rounds and the admitted theory.
    ground: String,
    /// Adaptive grounding: the terminal partition and a reconstruction.
    adaptive: String,
}

/// The expansion receipt of full grounding, the evidence of the fact rows the
/// arena holds, and the work a deferred program's admission charged before its
/// first reconstruction call.
#[derive(Debug, Default)]
struct Receipts {
    origins: Option<u128>,
    evidence: u128,
    admission: Option<u64>,
}

fn bundle(path: &Path) -> SourceBundle {
    SourceBundle::load(path, BundleLimits::default())
        .unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

fn prepare(path: &Path) -> Result<crate::PreparedFormulaBundle, String> {
    prepare_within(path, &Budget::default())
}

fn prepare_within(path: &Path, budget: &Budget) -> Result<crate::PreparedFormulaBundle, String> {
    crate::prepare_bundle_formula(
        bundle(path),
        BundleAdmissionOptions::default(),
        budget.expansion,
        budget.formula,
    )
    .map_err(|failure| failure.error().to_string())
}

/// The expansion and formula limits one comparison runs under.
#[derive(Default)]
struct Budget {
    expansion: ExpansionLimits,
    formula: FormulaLimits,
}

/// The corpus agreement test's own budget. The test compares the fact-arena
/// path with the fact-rule path, and is meaningful only where both paths run
/// to completion or refuse alike. The public defaults sit below what the
/// largest corpus programs need: agg10k and closure10k ground about 104k and
/// 95k atoms (as clingo does), stratrec10k charges about 17.2M work on the
/// fact-rule path, and arith10k's source expansion charges about 23.7M scalar
/// bytes on the fact-arena path. So the budget is set explicitly from those
/// measurements, with room to spare, rather than from the public defaults,
/// which it neither changes nor tests.
fn corpus_budget() -> Budget {
    let expansion = ExpansionLimits::default();
    let formula = FormulaLimits::default();
    Budget {
        expansion: ExpansionLimits {
            max_scalar_bytes: 4 * expansion.max_scalar_bytes,
            max_family_bytes: 4 * expansion.max_family_bytes,
            ..expansion
        },
        formula: FormulaLimits {
            max_work: 64_000_000,
            theory: zetesis_ferraris::AdmissionLimits {
                max_atoms: 4 * formula.theory.max_atoms,
                ..formula.theory
            },
            ..formula
        },
    }
}

fn atoms(catalog: &zetesis_core::AtomCatalog) -> String {
    let mut rendered = String::new();
    for atom in catalog.atoms() {
        write!(rendered, "{:?};", atom.to_atom(ValueLimits::default())).unwrap();
    }
    rendered
}

fn grounded(admitted: &crate::AdmittedFormulaBundle) -> String {
    format!(
        "theory {:?}\natoms {}\norigins {:?}\nobjectives {:?}\nobjective origins {:?}\n\
         declarations {:?}\nprojection {:?}\nwarnings {:?}",
        admitted.theory(),
        atoms(admitted.atom_catalog()),
        admitted.formula_origins(),
        admitted.objectives(),
        admitted.objective_origins(),
        admitted.objective_declarations(),
        admitted.projective_domain(),
        admitted.warnings(),
    )
}

/// A deferred program's partition and one reconstruction, rendered, with the
/// work its admission charged before the reconstruction call.
fn reconstructed(owner: &crate::TerminalFormula) -> (String, Option<u64>) {
    let mut rendered = format!(
        "deferred {}\nbase atoms {}\nbase theory {:?}\n",
        owner.deferred_templates(),
        atoms(owner.base_atom_catalog()),
        owner.base_theory(),
    );
    let all = Model::from_positions(
        owner.base_atom_catalog(),
        0..owner.base_atom_catalog().atoms().len(),
    )
    .unwrap();
    let mut cursor = match owner.reconstruction() {
        Ok(cursor) => cursor,
        Err(error) => {
            write!(rendered, "refused {error}").unwrap();
            return (rendered, None);
        }
    };
    let result = cursor.reconstruct(&all, &Cancellation::default());
    let admission = cursor.statistics().admission;
    match result {
        Ok(model) => {
            for atom in model.atoms() {
                write!(rendered, "{:?};", atom.to_atom(ValueLimits::default())).unwrap();
            }
        }
        Err(error) => rendered.push_str(&reconstruction_refused(error, admission)),
    }
    (rendered, Some(admission.work))
}

/// A reconstruction refusal's text. A call reports a work or substitution
/// refusal against its own allowance, the headroom admission left, and fact
/// blocks and fact rules charge admission differently by design; so the
/// refusal is restated against the formula ceiling by adding back admission's
/// charge, and then compared as [`refused`] compares a grounding refusal.
fn reconstruction_refused(
    error: crate::ReconstructionError,
    admission: crate::ReconstructionCharges,
) -> String {
    let failure = match error {
        crate::ReconstructionError::Source(failure)
        | crate::ReconstructionError::Model(zetesis_core::ModelFailure::Stopped(failure)) => {
            failure
        }
        other => return format!("refused {other}"),
    };
    let ceiling = match *failure {
        crate::FormulaFailure::Limit {
            resource:
                resource @ (crate::FormulaResource::Work | crate::FormulaResource::Substitutions),
            limit,
            observed,
            location,
        } => {
            let charged = u128::from(if resource == crate::FormulaResource::Work {
                admission.work
            } else {
                admission.substitutions
            });
            crate::FormulaFailure::Limit {
                resource,
                limit: limit.saturating_add(charged),
                observed: observed.saturating_add(charged),
                location,
            }
        }
        other => other,
    };
    refused(&ceiling)
}

/// A refusal's text. A work ceiling's crossing amount is the work charged up
/// to the operation that crossed it, which fact blocks and fact rules charge
/// differently by design; of a work refusal only the resource and its limit
/// are compared.
fn refused(error: &crate::FormulaFailure) -> String {
    match error.cause() {
        crate::FormulaFailure::Limit {
            resource: crate::FormulaResource::Work,
            limit,
            ..
        } => format!("refused formula work limit {limit} exceeded"),
        _ => format!("refused {error}"),
    }
}

fn observe(path: &Path, limits: &Budget) -> (Observed, Receipts) {
    let mut observed = Observed::default();
    let mut receipts = Receipts::default();
    let (source, published) = rounds::capture(|| match prepare_within(path, limits) {
        Err(error) => format!("refused {error}"),
        Ok(prepared) => match prepared.try_source() {
            Err(failure) => refused(failure.error()),
            Ok(SourceAdmission::NotApplicable(_)) => "not applicable".to_owned(),
            Ok(SourceAdmission::Admitted(source)) => format!(
                "atoms {}\nselected {:?}",
                atoms(source.atom_catalog()),
                source.selected_positions()
            ),
        },
    });
    observed.source = format!("{source}\nrounds {published:?}");
    let (ground, published) = rounds::capture(|| match prepare_within(path, limits) {
        Err(error) => format!("refused {error}"),
        Ok(prepared) => {
            let summary = &prepared.preparation().program.analysis;
            let full = prepared.source_analysis();
            assert_eq!(
                summary.dependencies(),
                full.dependencies(),
                "{}",
                path.display()
            );
            assert_eq!(summary.classes(), full.classes(), "{}", path.display());
            observed.analysis = format!("{:?}\n{:?}", prepared.analyzed_program(), full);
            receipts.evidence = evidence(&prepared);
            match prepared.ground() {
                Err(failure) => refused(failure.error()),
                Ok(admitted) => {
                    receipts.origins = Some(admitted.expansion_usage().origin_locations as u128);
                    grounded(&admitted)
                }
            }
        }
    });
    observed.ground = format!("{ground}\nrounds {published:?}");
    observed.adaptive = match prepare_within(path, limits) {
        Err(error) => format!("refused {error}"),
        Ok(prepared) => match prepared.ground_adaptive() {
            Err(failure) => refused(failure.error()),
            Ok(FormulaMaterialization::Complete(admitted)) => grounded(&admitted),
            Ok(FormulaMaterialization::Terminal(owner)) => {
                let (rendered, admission) = reconstructed(&owner);
                receipts.admission = admission;
                rendered
            }
        },
    };
    (observed, receipts)
}

/// The evidence the arena's fact rows carry: what their fact rules' own
/// origins vectors charged.
fn evidence(prepared: &crate::PreparedFormulaBundle) -> u128 {
    prepared
        .preparation()
        .program
        .items()
        .iter()
        .map(|item| match item {
            Item::Rule(..) => 0,
            Item::Facts(block) => block.rows().map(|row| row.evidence().len() as u128).sum(),
        })
        .sum()
}

/// Compare the two paths on `path` under the default limits, and return its
/// fact rows' evidence.
fn agree(path: &Path) -> u128 {
    agree_within(path, &Budget::default())
}

/// Compare the two paths on `path` under `limits`, and return its fact rows'
/// evidence.
fn agree_within(path: &Path, limits: &Budget) -> u128 {
    let (reference, rule_receipts) = with_facts_as_rules(|| observe(path, limits));
    let (actual, receipts) = observe(path, limits);
    assert_eq!(rule_receipts.evidence, 0, "{}", path.display());
    assert_eq!(actual.analysis, reference.analysis, "{}", path.display());
    assert_eq!(actual.source, reference.source, "{}", path.display());
    assert_eq!(actual.ground, reference.ground, "{}", path.display());
    assert_eq!(actual.adaptive, reference.adaptive, "{}", path.display());
    if let (Some(rule), Some(arena)) = (rule_receipts.origins, receipts.origins) {
        assert_eq!(rule - arena, receipts.evidence, "{}", path.display());
    }
    // A fact block admits its predicate and each column value once, and its
    // rows take no producer visit or join attempt, so it never charges more
    // admission work than the fact rules it replaces.
    if let (Some(rule), Some(arena)) = (rule_receipts.admission, receipts.admission) {
        assert!(arena <= rule, "{}: {arena} > {rule}", path.display());
    }
    receipts.evidence
}

fn written(directory: &Path, name: &str, text: &str) -> PathBuf {
    let path = directory.join(format!("{name}.lp"));
    std::fs::write(&path, text).unwrap();
    path
}

/// The lines `line` writes for each of `count` positions.
fn lines(count: usize, line: impl Fn(&mut String, usize) -> std::fmt::Result) -> String {
    let mut text = String::new();
    for position in 0..count {
        line(&mut text, position).unwrap();
    }
    text
}

/// The fact shapes of the per-fact measurements, at `k` facts.
fn shapes(k: usize) -> Vec<(&'static str, String)> {
    let facts = |name: &str| lines(k, |text, i| writeln!(text, "{name}({i})."));
    let fchoice = format!("{}{{ q(X) }} :- p(X).\n", facts("p"));
    vec![
        ("bare", facts("p")),
        (
            "preds4",
            lines(k, |text, i| writeln!(text, "p{}({i}).", i % 4)),
        ),
        ("copy", format!("{}q(X) :- p(X).\n", facts("p"))),
        (
            "join",
            lines(k / 2, |text, i| writeln!(text, "a({i},{}).", i % 7))
                + &lines(7, |text, i| writeln!(text, "b({i},{}).", i + 1))
                + "c(X,Z) :- a(X,Y), b(Y,Z).\n",
        ),
        (
            "wide",
            lines(k, |text, i| {
                writeln!(text, "e({i}, c{i}, \"s{i}\", f({i}, g({i}))).")
            }),
        ),
        (
            "fcmp",
            format!("{}r(X) :- p(X), X > {}.\n", facts("p"), k - 3),
        ),
        (
            "frange",
            format!("p(0..{}).\nr(X) :- p(X), X > {}.\n", k - 1, k - 3),
        ),
        (
            "orig",
            format!(
                "{}q(X) :- p(X), not r(X).\nr(X) :- p(X), X > {}.\n",
                facts("p"),
                k - 3
            ),
        ),
        ("fchoice", fchoice.clone()),
        (
            "fcycle",
            format!(
                "{}a(X) :- p(X), b(X).\nb(X) :- a(X).\nb(X) :- p(X), X < 3.\n",
                facts("p")
            ),
        ),
        ("fmin", format!("{fchoice}#minimize {{ X : q(X) }}.\n")),
        ("fproj", format!("{fchoice}#project q/1.\n")),
    ]
}

/// Facts the ordering rule must keep in place: duplicates, alternatives of
/// several arities, multi-column products, empty and nullary families,
/// classical negation, interleaved rules and directives.
const EDGES: &[(&str, &str)] = &[
    (
        "duplicates",
        "p(1). p(1;1). p(1). q(1) :- p(1). p(1) :- q(1). r(X) :- p(X).",
    ),
    ("arities", "p(1;a,b). p(2). q(X) :- p(X). s(X,Y) :- p(X,Y)."),
    (
        "columns",
        "p(1..3, a;b). p(4, c). q(X,Y) :- p(X,Y), X > 1. r(Y) :- p(_,Y).",
    ),
    ("empty", "p(1..0). p(1). q(X) :- p(X)."),
    ("nullary", "a. b. c :- a, b. d :- not c."),
    (
        "strings",
        "name(\"alice\"). name(bob). name(\"alice\"). r(X) :- name(X).",
    ),
    ("signs", "-p(1). p(2). q(X) :- p(X). r(X) :- -p(X)."),
    (
        "interleaved",
        "p(1). q(X) :- p(X). p(2). p(3). #show q/1. r(X) :- q(X). p(4). p(5;6).",
    ),
    ("constants", "#const n = 3. p(1..n). q(X) :- p(X), X != n."),
    ("sentinels", "p(-1). p(#inf). p(#sup). q(X) :- p(X)."),
    (
        "keys",
        "p(1,a). p(2,b). p(1,a). :- p(X,Y), p(X,Z), Y != Z. q(X) :- p(X,_).",
    ),
    (
        "terminal",
        "p(1). q(2). d(5). d(X) :- p(X). d(X) :- q(X). e(X) :- d(X), X > 1.",
    ),
    (
        "objective",
        "w(1,10). w(2,20). w(3,5). { s(X) } :- w(X,_). \
         #minimize { C,X : s(X), w(X,C) }. :- not s(1).",
    ),
    (
        "projection",
        "d(1..3). e(a;b). { s(X,Y) : d(X) } :- e(Y). #project s/2.",
    ),
];

#[test]
fn generated_fact_shapes_agree_with_fact_rules() {
    let directory = tempfile::tempdir().unwrap();
    for (name, text) in shapes(40) {
        let path = written(directory.path(), name, &text);
        assert!(agree(&path) > 0, "{name} holds facts");
    }
}

#[test]
fn edge_case_facts_agree_with_fact_rules() {
    let directory = tempfile::tempdir().unwrap();
    for (name, text) in EDGES {
        agree(&written(directory.path(), name, text));
    }
}

fn programs(directory: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(directory).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            programs(&path, found);
        } else if path.extension().is_some_and(|extension| extension == "lp") {
            found.push(path);
        }
    }
}

/// Every program of the corpus and of the book's examples tree, each loaded
/// as a bundle with its includes.
#[test]
fn corpus_programs_agree_with_fact_rules() {
    let mut found = Vec::new();
    programs(&zetesis_test_support::repository::corpus(), &mut found);
    programs(&zetesis_test_support::repository::examples(), &mut found);
    found.sort();
    assert!(found.len() > 100, "{}", found.len());
    let mut evidence = 0;
    let budget = corpus_budget();
    for path in &found {
        evidence += agree_within(path, &budget);
    }
    assert!(evidence > 0);
}

#[test]
fn the_fact_arena_is_leased_for_everything_it_retains() {
    // Every vector the arena grows is reserved through its lease, so the
    // lease holds exactly the arena's retained capacity.
    let directory = tempfile::tempdir().unwrap();
    for (name, text) in shapes(200) {
        let path = written(directory.path(), name, &text);
        let prepared = prepare(&path).unwrap();
        let (leased, retained) = prepared.preparation().program.items().arena_receipt();
        assert!(retained > 0, "{name}");
        assert_eq!(leased, Some(retained), "{name}");
    }
}

#[test]
fn a_run_holds_consecutive_one_row_statements_of_one_predicate() {
    let directory = tempfile::tempdir().unwrap();
    // Statements compile in the program's canonical order: the p facts first.
    let path = written(
        directory.path(),
        "runs",
        "q(1). p(1). p(2). p(3). p(4;5). r(X) :- p(X).",
    );
    let prepared = prepare(&path).unwrap();
    let blocks: Vec<_> = prepared
        .preparation()
        .program
        .items()
        .blocks()
        .map(FactBlock::len)
        .collect();
    // p(1), p(2) and p(3) share a run; p(4;5) is two argument alternatives,
    // a product each; q(1) starts a run of its own.
    assert_eq!(blocks, [3, 1, 1, 1]);
}

#[test]
fn a_product_admits_each_column_value_once() {
    let directory = tempfile::tempdir().unwrap();
    let path = written(directory.path(), "product", "p(1..4, 1..3).");
    let prepared = prepare(&path).unwrap();
    let product = prepared
        .preparation()
        .program
        .items()
        .blocks()
        .next()
        .unwrap();
    assert_eq!(product.len(), 12);
    assert_eq!(product.cells().count(), 7);
}

/// The positive-source certificate's verdict, from the compiled program.
fn positive(source: &str) -> bool {
    let preparation = crate::formula_support::testing::prepare(source);
    let mut counters = crate::formula_support::Counters::default();
    let components = preparation
        .catalog
        .component_view(&preparation.limits, &mut counters, preparation.location)
        .unwrap();
    crate::formula_domains::PositiveSource::check(
        &preparation.program,
        components,
        &preparation.limits,
        &mut counters,
        preparation.location,
    )
    .unwrap()
    .is_some()
}

#[test]
fn the_positive_certificate_reads_fact_cells_as_fact_heads() {
    let long = "x".repeat(5_000);
    for (source, verdict) in [
        ("p(1). p(a). p(\"s\"). q(X) :- p(X).".to_owned(), true),
        ("p(1..3, b). q(X) :- p(X, b).".to_owned(), true),
        ("p(f(1)). q(X) :- p(X).".to_owned(), false),
        ("p((1, 2)). q(X) :- p(X).".to_owned(), false),
        (format!("p(\"{long}\"). q(X) :- p(X)."), false),
        (format!("p({long}). q(X) :- p(X)."), false),
    ] {
        assert_eq!(positive(&source), verdict, "{source}");
        assert_eq!(
            with_facts_as_rules(|| positive(&source)),
            verdict,
            "{source}"
        );
    }
}

/// The typed failure, and its site, of preparing `source` under `options`
/// and `limits`.
fn refusal(
    source: &str,
    options: crate::AdmissionOptions,
    limits: &FormulaLimits,
) -> (String, Option<crate::ProgramSite>) {
    let error = crate::prepare_formula(source.into(), options, ExpansionLimits::default(), *limits)
        .expect_err("refused");
    (format!("{error:?}"), error.site())
}

#[test]
fn a_refused_fact_keeps_its_typed_failure_and_site() {
    let mut narrow = crate::AdmissionOptions::default();
    narrow.core_limits.max_predicate_arity = 1;
    let few = FormulaLimits {
        max_domain_values: 3,
        ..FormulaLimits::default()
    };
    for (source, options, limits) in [
        // The arity ceiling, once per product, at the product's statement.
        (
            "p(1). q(X) :- p(X). r(1,2;3,4).",
            narrow,
            FormulaLimits::default(),
        ),
        // The domain ceiling, at the statement whose value crosses it.
        (
            "p(1). p(2). q(X) :- p(X). p(3..5).",
            crate::AdmissionOptions::default(),
            few,
        ),
    ] {
        let reference = with_facts_as_rules(|| refusal(source, options, &limits));
        assert_eq!(refusal(source, options, &limits), reference, "{source}");
        assert!(reference.1.is_some(), "{source}");
    }
}

/// Adaptive grounding of a deferring `source` under `limits`: its admission's
/// work, the first reconstruction call's outcome and that call's allowance.
fn first_reconstruction(
    source: &str,
    limits: &FormulaLimits,
) -> (u64, Result<u64, crate::ReconstructionError>, u64) {
    let prepared = crate::prepare_formula(
        source.into(),
        crate::AdmissionOptions::default(),
        ExpansionLimits::default(),
        *limits,
    )
    .unwrap();
    let Ok(FormulaMaterialization::Terminal(owner)) = prepared.ground_adaptive() else {
        panic!("{source} defers its terminal definitions");
    };
    let all = Model::from_positions(
        owner.base_atom_catalog(),
        0..owner.base_atom_catalog().atoms().len(),
    )
    .unwrap();
    let mut cursor = owner.reconstruction().unwrap();
    let outcome = cursor.reconstruct(&all, &Cancellation::default());
    let statistics = cursor.statistics();
    (
        statistics.admission.work,
        outcome.map(|_| statistics.latest.work),
        statistics.allowance.work,
    )
}

/// The limit a reconstruction reports for a work refusal.
fn reported_work_limit(error: &crate::ReconstructionError) -> u128 {
    match error {
        crate::ReconstructionError::Source(failure) => match **failure {
            crate::FormulaFailure::Limit {
                resource: crate::FormulaResource::Work,
                limit,
                ..
            } => limit,
            ref other => panic!("not a work refusal: {other}"),
        },
        other => panic!("not a work refusal: {other}"),
    }
}

#[test]
fn reconstruction_refusals_agree_against_the_formula_ceiling() {
    // Forty fact rows: the arena admits their predicate once and takes no
    // producer visit or join attempt for them, so its admission charges less
    // work than the rule form's; the deferred definition's reconstruction
    // derives 1,600 atoms on either path.
    let source = "p(1..40). q(X, Y) :- p(X), p(Y).";
    let (rule_admission, rule_call, _) =
        with_facts_as_rules(|| first_reconstruction(source, &FormulaLimits::default()));
    let (arena_admission, arena_call, _) = first_reconstruction(source, &FormulaLimits::default());
    let saved = rule_admission - arena_admission;
    assert!(saved > 0, "the arena charges less admission work");
    assert!(rule_call.unwrap() > 0);
    assert!(
        arena_call.unwrap() > saved,
        "the call needs more than the arena saved"
    );

    // Under a ceiling the rule form's admission exactly reaches, its call has
    // no allowance and the arena's has exactly the work it saved: both refuse.
    let limits = FormulaLimits {
        max_work: rule_admission,
        ..FormulaLimits::default()
    };
    let (rule_admitted, rule_refusal, rule_allowance) =
        with_facts_as_rules(|| first_reconstruction(source, &limits));
    let (arena_admitted, arena_refusal, arena_allowance) = first_reconstruction(source, &limits);
    assert_eq!(
        (rule_admitted, arena_admitted),
        (rule_admission, arena_admission)
    );
    assert_eq!((rule_allowance, arena_allowance), (0, saved));
    let (rule_refusal, arena_refusal) = (rule_refusal.unwrap_err(), arena_refusal.unwrap_err());

    // Each reports its own allowance as the limit, so the two differ by exactly
    // the admission work the arena saved; restated against the ceiling they
    // are the same refusal.
    assert_eq!(
        reported_work_limit(&rule_refusal),
        u128::from(rule_allowance)
    );
    assert_eq!(
        reported_work_limit(&arena_refusal),
        u128::from(arena_allowance)
    );
    let charges = |work| crate::ReconstructionCharges {
        work,
        substitutions: 0,
    };
    let rule_text = reconstruction_refused(rule_refusal, charges(rule_admission));
    let arena_text = reconstruction_refused(arena_refusal, charges(arena_admission));
    assert_eq!(arena_text, rule_text);
    assert_eq!(
        rule_text,
        format!("refused formula work limit {rule_admission} exceeded")
    );
}

/// Fact rows of a saturated rank join the rank's publication batch, as fact
/// rules' heads do. Staging them one ordered insertion at a time after a large
/// recursive component charged work proportional to that component per row.
#[test]
fn recursive_source_evaluation_charges_no_more_work_than_fact_rules() {
    let work = |path: &Path| -> u64 {
        let prepared = crate::prepare_bundle_formula(
            bundle(path),
            BundleAdmissionOptions::default(),
            ExpansionLimits::default(),
            FormulaLimits {
                max_work: 10_000_000_000,
                ..FormulaLimits::default()
            },
        )
        .unwrap();
        match prepared.try_source() {
            Ok(SourceAdmission::Admitted(source)) => source.statistics().work,
            Ok(SourceAdmission::NotApplicable(_)) => panic!("{} not applicable", path.display()),
            Err(failure) => panic!("{}", failure.error()),
        }
    };
    let directory = tempfile::tempdir().unwrap();
    let n = 100;
    let mut text = lines(n, |text, i| writeln!(text, "node(n{i})."));
    for i in 1..n {
        writeln!(text, "edge(n{i},n{}).", (i * 7) % i).unwrap();
        writeln!(text, "edge(n{i},n{}).", i - 1).unwrap();
    }
    for (name, tail) in [
        (
            "closure",
            "anc(X,Y) :- edge(X,Y).\nanc(X,Z) :- edge(X,Y), anc(Y,Z).\n",
        ),
        (
            "reverse",
            "anc(X,Y) :- edge(X,Y).\nanc(X,Z) :- anc(X,Y), edge(Y,Z).\n",
        ),
    ] {
        let path = written(directory.path(), name, &(text.clone() + tail));
        let rules = with_facts_as_rules(|| work(&path));
        let arena = work(&path);
        assert!(arena <= rules, "{name}: {arena} > {rules}");
    }
}

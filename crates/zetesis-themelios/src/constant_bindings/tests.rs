use super::{ConstantBindingError, ConstantBindings};
use crate::{AdmissionOptions, ExpansionLimits, FormulaLimits, InputLimit, ParsedSource};

fn atoms(program: &str, definitions: &[&str]) -> usize {
    let bindings =
        ConstantBindings::parse(definitions.iter().copied(), AdmissionOptions::default())
            .expect("valid bindings");
    ParsedSource::new(program.into(), AdmissionOptions::default())
        .expect("parsed")
        .with_constants(bindings)
        .prepare_formula(ExpansionLimits::default(), FormulaLimits::default())
        .expect("prepared")
        .ground()
        .expect("grounded")
        .atoms()
        .len()
}

#[test]
fn a_binding_replaces_the_program_value() {
    assert_eq!(atoms("#const n = 2. p(1..n).", &["n=5"]), 5);
}

#[test]
fn the_program_value_holds_without_a_binding() {
    assert_eq!(atoms("#const n = 2. p(1..n).", &[]), 2);
}

#[test]
fn a_binding_defines_a_constant_the_program_lacks() {
    assert_eq!(atoms("p(1..n).", &["n=3"]), 3);
}

#[test]
fn a_binding_of_another_name_leaves_the_program_value() {
    assert_eq!(atoms("#const n = 2. p(1..n).", &["m=7"]), 2);
}

#[test]
fn a_binding_may_be_a_symbolic_term() {
    // `p(c)` and `q(c)` collapse to the one bound constant `b`.
    assert_eq!(
        atoms("#const c = a. p(c). q(b). r :- p(X), q(X).", &["c=b"]),
        3
    );
}

#[test]
fn a_dependent_constant_sees_the_bound_value() {
    assert_eq!(
        atoms("#const n = 2. #const m = n + 1. p(1..m).", &["n=4"]),
        5
    );
}

#[test]
fn spaces_around_the_sign_are_accepted() {
    assert_eq!(atoms("p(1..n).", &[" n = 3 "]), 3);
}

fn refused(definition: &str) -> ConstantBindingError {
    ConstantBindings::parse([definition], AdmissionOptions::default()).expect_err("refused binding")
}

#[test]
fn a_definition_without_a_sign_is_refused() {
    assert!(matches!(
        refused("n"),
        ConstantBindingError::MissingValue { .. }
    ));
}

#[test]
fn an_empty_value_is_refused() {
    assert!(matches!(
        refused("n="),
        ConstantBindingError::MissingValue { .. }
    ));
}

#[test]
fn a_variable_name_is_refused() {
    assert!(matches!(
        refused("N=3"),
        ConstantBindingError::InvalidName { .. }
    ));
}

#[test]
fn a_value_that_is_not_one_term_is_refused() {
    assert!(matches!(
        refused("n=3. p"),
        ConstantBindingError::InvalidValue { .. }
    ));
}

#[test]
fn a_value_with_a_variable_is_refused() {
    assert!(matches!(
        refused("n=X"),
        ConstantBindingError::InvalidValue { .. }
    ));
}

#[test]
fn a_name_bound_twice_is_refused() {
    let error = ConstantBindings::parse(["n=1", "n=2"], AdmissionOptions::default())
        .expect_err("refused binding");
    assert!(matches!(error, ConstantBindingError::Duplicate { ref name } if name == "n"));
}

#[test]
fn an_empty_list_binds_nothing() {
    let bindings = ConstantBindings::parse(std::iter::empty::<&str>(), AdmissionOptions::default())
        .expect("empty bindings");
    assert!(bindings.is_empty());
}

#[test]
fn a_refusal_names_the_definition() {
    let message = refused("N=3").to_string();
    assert!(message.contains("N=3"), "{message}");
}

fn bundle_atoms(definitions: &[&str]) -> usize {
    // The constant is defined in an included file, not in the entry.
    let directory = tempfile::tempdir().expect("temporary directory");
    // The include check refuses a path that resolves through a link, as the
    // macOS temporary directory does, so the fixture uses the resolved path.
    let root = directory.path().canonicalize().expect("resolved directory");
    let part = root.join("size.lp");
    std::fs::write(&part, "#const n = 2.").expect("written part");
    let entry = root.join("entry.lp");
    std::fs::write(&entry, format!("#include \"{}\". p(1..n).", part.display()))
        .expect("written entry");
    let bindings =
        ConstantBindings::parse(definitions.iter().copied(), AdmissionOptions::default())
            .expect("valid bindings");
    let bundle = crate::SourceBundle::load(&entry, crate::BundleLimits::default())
        .expect("loaded bundle")
        .with_constants(bindings);
    crate::prepare_bundle_formula_with_cancellation(
        bundle,
        crate::BundleAdmissionOptions::default(),
        ExpansionLimits::default(),
        FormulaLimits::default(),
        &zetesis_algebra::Cancellation::default(),
    )
    .expect("prepared bundle")
    .ground()
    .expect("grounded bundle")
    .atoms()
    .len()
}

#[test]
fn a_binding_replaces_a_value_from_an_included_file() {
    assert_eq!(bundle_atoms(&["n=4"]), 4);
}

#[test]
fn an_included_value_holds_without_a_binding() {
    assert_eq!(bundle_atoms(&[]), 2);
}

#[test]
fn a_binding_replaces_every_program_definition_of_its_name() {
    assert_eq!(atoms("#const n = 1. #const n = 2. p(1..n).", &["n=3"]), 3);
}

#[test]
fn two_program_definitions_of_an_unbound_name_are_still_refused() {
    let bindings = ConstantBindings::parse(["m=1"], AdmissionOptions::default()).expect("valid");
    let failure = ParsedSource::new(
        "#const n = 1. #const n = 2. p(n).".into(),
        AdmissionOptions::default(),
    )
    .expect("parsed")
    .with_constants(bindings)
    .prepare_formula(ExpansionLimits::default(), FormulaLimits::default())
    .expect_err("duplicate definition");
    assert!(format!("{:?}", failure.error()).contains("DuplicateConstant"));
}

#[test]
fn a_value_may_name_a_program_constant() {
    assert_eq!(atoms("#const m = 3. p(1..n).", &["n=m"]), 3);
}

#[test]
fn a_value_may_name_another_bound_constant() {
    assert_eq!(atoms("p(1..n).", &["n=m", "m=2"]), 2);
}

#[test]
fn a_value_that_contains_its_own_name_is_a_cycle() {
    let bindings = ConstantBindings::parse(["n=f(n)"], AdmissionOptions::default()).expect("valid");
    let failure = ParsedSource::new("p(n).".into(), AdmissionOptions::default())
        .expect("parsed")
        .with_constants(bindings)
        .prepare_formula(ExpansionLimits::default(), FormulaLimits::default())
        .expect_err("cyclic definition");
    assert!(format!("{:?}", failure.error()).contains("ConstantCycle"));
}

fn limited(definitions: &[&str], options: AdmissionOptions) -> ConstantBindingError {
    ConstantBindings::parse(definitions.iter().copied(), options).expect_err("over a limit")
}

#[test]
fn a_value_deeper_than_the_source_limit_is_refused() {
    // Sixty nested terms pass the parser but exceed the default depth of
    // 128 syntax nodes, as the same `#const` in a source file would.
    let value = format!("{}a{}", "f(".repeat(60), ")".repeat(60));
    let error = limited(&[&format!("n={value}")], AdmissionOptions::default());
    assert!(
        matches!(
            error,
            ConstantBindingError::Limit {
                resource: InputLimit::SyntaxDepth,
                ..
            }
        ),
        "{error:?}"
    );
}

#[test]
fn definition_bytes_are_counted_together() {
    // Each three-byte definition fits under five bytes alone; the two do not.
    let options = AdmissionOptions {
        max_source_bytes: 5,
        ..AdmissionOptions::default()
    };
    let error = limited(&["n=1", "m=2"], options);
    assert!(
        matches!(
            error,
            ConstantBindingError::Limit {
                resource: InputLimit::SourceBytes,
                observed: 6,
                ..
            }
        ),
        "{error:?}"
    );
}

#[test]
fn syntax_nodes_are_counted_together() {
    // The smallest node limit one definition fits under; the two exceed it.
    let fits = |max_syntax_nodes| {
        let options = AdmissionOptions {
            max_syntax_nodes,
            ..AdmissionOptions::default()
        };
        ConstantBindings::parse(["n=1"], options).is_ok()
    };
    let max_syntax_nodes = (1..1_000)
        .find(|&limit| fits(limit))
        .expect("a fitting limit");
    let options = AdmissionOptions {
        max_syntax_nodes,
        ..AdmissionOptions::default()
    };
    let error = limited(&["n=1", "m=2"], options);
    assert!(
        matches!(
            error,
            ConstantBindingError::Limit {
                resource: InputLimit::SyntaxNodes,
                ..
            }
        ),
        "{error:?}"
    );
}

#[test]
fn merging_disjoint_bindings_keeps_both() {
    let first = ConstantBindings::parse(["n=1"], AdmissionOptions::default()).expect("valid");
    let second = ConstantBindings::parse(["m=2"], AdmissionOptions::default()).expect("valid");
    let merged = first.merge(second).expect("disjoint");
    assert!(merged.binds("n") && merged.binds("m"));
}

#[test]
fn merging_bindings_of_one_name_is_refused() {
    let first = ConstantBindings::parse(["n=1"], AdmissionOptions::default()).expect("valid");
    let second = ConstantBindings::parse(["n=1"], AdmissionOptions::default()).expect("valid");
    let error = first.merge(second).expect_err("shared name");
    assert!(matches!(error, ConstantBindingError::Duplicate { ref name } if name == "n"));
}

#[test]
fn a_line_comment_after_the_value_is_ignored() {
    // As clingo 5.8.3: the comment cannot swallow the closing period.
    assert_eq!(atoms("p(1..n).", &["n=2 %note"]), 2);
}

#[test]
fn a_period_before_a_line_comment_is_refused() {
    let error = refused("n=1. %note");
    assert!(
        matches!(error, ConstantBindingError::InvalidValue { .. }),
        "{error:?}"
    );
}

#[test]
fn merged_bindings_are_held_to_the_source_limits() {
    // Each three-byte set fits under five bytes; merged they use six.
    let first = ConstantBindings::parse(["n=1"], AdmissionOptions::default()).expect("valid");
    let second = ConstantBindings::parse(["m=2"], AdmissionOptions::default()).expect("valid");
    let options = AdmissionOptions {
        max_source_bytes: 5,
        ..AdmissionOptions::default()
    };
    let failure = ParsedSource::new("p.".into(), options)
        .expect("parsed")
        .with_constants(first.merge(second).expect("disjoint"))
        .prepare_formula(ExpansionLimits::default(), FormulaLimits::default())
        .expect_err("over the byte limit");
    let text = format!("{:?}", failure.error());
    assert!(
        text.contains("SourceBytes") && text.contains("observed: 6"),
        "{text}"
    );
}

#[test]
fn an_unrepresentable_numeral_is_named_as_such() {
    let error = refused("n=2147483648");
    assert!(
        matches!(error, ConstantBindingError::NumberOutOfRange { .. }),
        "{error:?}"
    );
}

#[test]
fn an_oversized_definition_is_reported_by_an_excerpt() {
    let options = AdmissionOptions {
        max_source_bytes: 100,
        ..AdmissionOptions::default()
    };
    let definition = format!("n={}", "1".repeat(1_000));
    let error = limited(&[&definition], options);
    let ConstantBindingError::Limit { definition, .. } = error else {
        panic!("expected a limit refusal: {error:?}");
    };
    assert!(definition.len() < 100, "{definition}");
}

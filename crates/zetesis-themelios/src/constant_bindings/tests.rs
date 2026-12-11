use super::{ConstantBindingError, ConstantBindings};
use crate::{AdmissionOptions, ExpansionLimits, FormulaLimits, ParsedSource};

fn atoms(program: &str, definitions: &[&str]) -> usize {
    let bindings = ConstantBindings::parse(definitions.iter().copied()).expect("valid bindings");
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
    ConstantBindings::parse([definition]).expect_err("refused binding")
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
    let error = ConstantBindings::parse(["n=1", "n=2"]).expect_err("refused binding");
    assert!(matches!(error, ConstantBindingError::Duplicate { ref name } if name == "n"));
}

#[test]
fn an_empty_list_binds_nothing() {
    let bindings = ConstantBindings::parse(std::iter::empty::<&str>()).expect("empty bindings");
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
    let bindings = ConstantBindings::parse(definitions.iter().copied()).expect("valid bindings");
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

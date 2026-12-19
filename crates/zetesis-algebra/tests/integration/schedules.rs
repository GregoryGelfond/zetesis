//! The generating schedule may produce a slot from an arithmetic test
//! instead of enumerating it, and retains the rows of the filter-only
//! schedule.

use std::collections::BTreeSet;
use std::convert::Infallible;

use zetesis_algebra::{Atoms, EnumerationStats, Schedule, Template, TemplateError, rows};

const X: usize = 0;
const Y: usize = 1;

/// The rows `template` retains under `schedule`, with the work recorded.
fn run(template: &Template, schedule: Schedule) -> (BTreeSet<Vec<i32>>, EnumerationStats) {
    let template = template.clone().with_schedule(schedule);
    let mut stats = EnumerationStats::default();
    let Ok(bindings) = rows(
        &template,
        &Atoms::empty(1),
        &mut |_| Ok::<(), Infallible>(()),
        &mut stats,
    );
    (bindings.to_rows().into_iter().collect(), stats)
}

fn row_set(rows: &[&[i32]]) -> BTreeSet<Vec<i32>> {
    rows.iter().map(|row| row.to_vec()).collect()
}

/// Asserts that both schedules retain exactly `expected`, and that the
/// generating schedule visited fewer candidates than the filter-only one: it
/// produced a slot from an arithmetic test instead of enumerating a domain.
fn assert_generated(template: &Template, expected: &[&[i32]]) {
    let expected = row_set(expected);
    let (filtered, filter_only) = run(template, Schedule::FilterOnly);
    let (generated, generating) = run(template, Schedule::Generating);
    assert_eq!(filtered, expected, "filter-only");
    assert_eq!(generated, expected, "generating");
    assert!(
        generating.candidates < filter_only.candidates,
        "generating visited {} candidates, filter-only {}",
        generating.candidates,
        filter_only.candidates
    );
}

#[test]
fn a_remainder_by_the_least_integer_produces_its_multiples() -> Result<(), TemplateError> {
    // X \ Y = 0, X in -1..=1, Y = i32::MIN: of these, only 0 is a multiple.
    let template = Template::new(2)
        .with_range(X, -1, 1)?
        .with_range(Y, i32::MIN, i32::MIN)?
        .with_remainder(X, Y)?;
    assert_generated(&template, &[&[0, i32::MIN]]);
    Ok(())
}

/// `X \ Y = 0` with `Y = i32::MIN`, whose multiples are `i32::MIN` and 0.
/// The generating schedule produces X; the caller gives X its facts.
fn least_divisor() -> Result<Template, TemplateError> {
    Template::new(2)
        .with_range(Y, i32::MIN, i32::MIN)?
        .with_remainder(X, Y)
}

#[test]
fn facts_no_more_numerous_than_the_multiples_are_each_tested() -> Result<(), TemplateError> {
    // Two facts and two multiples in the facts' span: each fact is tested,
    // and no multiple is produced, so no expression is evaluated.
    let template = least_divisor()?.with_facts(X, vec![i32::MIN, 7])?;
    assert_generated(&template, &[&[i32::MIN, i32::MIN]]);
    let (_, generating) = run(&template, Schedule::Generating);
    assert_eq!(generating.expression_evaluations, 0);
    Ok(())
}

#[test]
fn multiples_fewer_than_the_facts_are_tested_for_membership() -> Result<(), TemplateError> {
    // Three facts and two multiples in the facts' span: the multiples are
    // produced, one evaluation, and each is tested for membership.
    let template = least_divisor()?.with_facts(X, vec![i32::MIN, 0, 5])?;
    assert_generated(&template, &[&[i32::MIN, i32::MIN], &[0, i32::MIN]]);
    let (_, generating) = run(&template, Schedule::Generating);
    assert_eq!(generating.expression_evaluations, 1);
    Ok(())
}

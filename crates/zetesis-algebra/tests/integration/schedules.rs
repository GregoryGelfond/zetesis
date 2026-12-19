//! The rows of a template are the assignments that lie in every domain it
//! declares for every slot and pass every one of its tests, each retained
//! once for each choice of one occurrence of its slot's value in every fact
//! column. The filter-only schedule enumerates one domain of each slot and
//! tests the rest; the generating schedule may produce a slot from an
//! arithmetic test instead of enumerating it, and where the domains bind
//! every slot, each through a range, a fact column or a dependent range
//! bounded by a slot so bound, retains the same rows.

use std::ops::RangeInclusive;

use proptest::prelude::*;
use zetesis_algebra::{Atoms, EnumerationStats, Schedule, Template, TemplateError, rows};

const X: usize = 0;
const Y: usize = 1;
const Z: usize = 2;

/// The most work one enumeration here is charged: far more than any template
/// here needs, so that an enumeration that would not end is refused before
/// its rows can grow without bound.
const WORK_LIMIT: u64 = 10_000;

/// The refusal of an enumeration charged more than [`WORK_LIMIT`].
#[derive(Debug)]
struct OverLimit;

/// An account that adds each charge to `charged` and refuses once the total
/// passes [`WORK_LIMIT`].
fn limited(charged: &mut u64) -> impl FnMut(u64) -> Result<(), OverLimit> + '_ {
    move |units| {
        *charged = charged.saturating_add(units);
        if *charged > WORK_LIMIT {
            Err(OverLimit)
        } else {
            Ok(())
        }
    }
}

/// The rows `template` retains under `schedule`, with the work recorded.
fn run(template: &Template, schedule: Schedule) -> (Vec<Vec<i32>>, EnumerationStats) {
    let template = template.clone().with_schedule(schedule);
    let mut stats = EnumerationStats::default();
    let mut charged = 0;
    let bindings = rows(
        &template,
        &Atoms::empty(1),
        &mut limited(&mut charged),
        &mut stats,
    )
    .expect("the enumeration stays within the work limit");
    (sorted(bindings.to_rows()), stats)
}

/// `rows` in lexicographic order with every duplicate kept, so that two
/// enumerations compare row for row, each row as often as it is retained.
fn sorted(mut rows: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
    rows.sort_unstable();
    rows
}

fn sorted_rows(rows: &[&[i32]]) -> Vec<Vec<i32>> {
    sorted(rows.iter().map(|row| row.to_vec()).collect())
}

/// Asserts that both schedules retain exactly `expected`.
fn assert_rows(template: &Template, expected: &[&[i32]]) {
    let expected = sorted_rows(expected);
    assert_eq!(
        run(template, Schedule::FilterOnly).0,
        expected,
        "filter-only"
    );
    assert_eq!(
        run(template, Schedule::Generating).0,
        expected,
        "generating"
    );
}

/// A template three slots wide with X and Y in 1..=2, the operands of the
/// tests that bound their result Z.
fn operands_from_one_to_two() -> Result<Template, TemplateError> {
    Template::new(3).with_range(X, 1, 2)?.with_range(Y, 1, 2)
}

/// Asserts that both schedules retain exactly `expected`, and that the
/// generating schedule visited fewer candidates than the filter-only one: it
/// produced a slot from an arithmetic test instead of enumerating a domain.
fn assert_generated(template: &Template, expected: &[&[i32]]) {
    let expected = sorted_rows(expected);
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
fn a_sum_stays_in_the_range_of_its_result() -> Result<(), TemplateError> {
    // X + Y = Z, X and Y in 1..=2, Z in 0..=2: only 1 + 1 lies in Z's range.
    let template = operands_from_one_to_two()?
        .with_range(Z, 0, 2)?
        .with_plus(X, Y, Z)?;
    assert_generated(&template, &[&[1, 1, 2]]);
    Ok(())
}

#[test]
fn a_product_stays_in_the_range_of_its_result() -> Result<(), TemplateError> {
    // X * Y = Z, X and Y in 1..=2, Z in 0..=2: 2 * 2 lies outside Z's range.
    let template = operands_from_one_to_two()?
        .with_range(Z, 0, 2)?
        .with_times(X, Y, Z)?;
    assert_generated(&template, &[&[1, 1, 1], &[1, 2, 2], &[2, 1, 2]]);
    Ok(())
}

#[test]
fn a_quotient_stays_in_the_range_of_its_result() -> Result<(), TemplateError> {
    // X / Y = Z, X in 4..=5, Y in 1..=2, Z in 0..=2: 4 / 1 and 5 / 1 lie
    // outside Z's range.
    let template = Template::new(3)
        .with_range(X, 4, 5)?
        .with_range(Y, 1, 2)?
        .with_range(Z, 0, 2)?
        .with_quotient(X, Y, Z)?;
    assert_generated(&template, &[&[4, 2, 2], &[5, 2, 2]]);
    Ok(())
}

#[test]
fn a_produced_slot_keeps_both_bounds_of_its_dependent_range() -> Result<(), TemplateError> {
    // X + Y = Z, X and Y in 1..=2, Z in 3..=X+3: 1 + 1 lies below Z's range.
    let template = operands_from_one_to_two()?
        .with_dependent_range(Z, 3, X, 3)?
        .with_plus(X, Y, Z)?;
    assert_generated(&template, &[&[1, 2, 3], &[2, 1, 3], &[2, 2, 4]]);
    Ok(())
}

#[test]
fn a_sum_stays_in_a_range_bounded_by_a_dependent_slot() -> Result<(), TemplateError> {
    // X + Y = Z, X in 1..=4, Y in 1..=X, Z in 1..=Y+2: the sum fits only
    // where X is at most 2.
    let template = Template::new(3)
        .with_range(X, 1, 4)?
        .with_dependent_range(Y, 1, X, 0)?
        .with_dependent_range(Z, 1, Y, 2)?
        .with_plus(X, Y, Z)?;
    assert_generated(&template, &[&[1, 1, 2], &[2, 1, 3], &[2, 2, 4]]);
    Ok(())
}

#[test]
fn an_absolute_value_stays_in_a_range_bounded_by_a_dependent_slot() -> Result<(), TemplateError> {
    // |X| = Z, X in 1..=4, Y in 1..=X, Z in 1..=Y: Z = X fits only where Y = X.
    let template = Template::new(3)
        .with_range(X, 1, 4)?
        .with_dependent_range(Y, 1, X, 0)?
        .with_dependent_range(Z, 1, Y, 0)?
        .with_abs(X, Z)?;
    assert_generated(&template, &[&[1, 1, 1], &[2, 2, 2], &[3, 3, 3], &[4, 4, 4]]);
    Ok(())
}

#[test]
fn a_slot_two_tests_could_produce_satisfies_both() -> Result<(), TemplateError> {
    // X + Y = Z and X * Y = Z, X and Y in 1..=2, Z in 0..=9: only 2 + 2 = 2 * 2.
    let template = operands_from_one_to_two()?
        .with_range(Z, 0, 9)?
        .with_plus(X, Y, Z)?
        .with_times(X, Y, Z)?;
    assert_generated(&template, &[&[2, 2, 4]]);
    Ok(())
}

#[test]
fn sums_that_produce_each_other_keep_their_rows() -> Result<(), TemplateError> {
    // X + Y = Z and Z + Y = X, all in 0..=2: each sum could produce the slot
    // the other one reads. The rows have Y = 0 and Z = X.
    let template = Template::new(3)
        .with_range(X, 0, 2)?
        .with_range(Y, 0, 2)?
        .with_range(Z, 0, 2)?
        .with_plus(X, Y, Z)?
        .with_plus(Z, Y, X)?;
    assert_generated(&template, &[&[0, 0, 0], &[1, 0, 1], &[2, 0, 2]]);
    Ok(())
}

#[test]
fn an_absolute_value_and_a_sum_that_produce_each_other_keep_their_rows() -> Result<(), TemplateError>
{
    // |X| = Z and X + Y = Z, X and Y in 0..=3, Z in -1..=1: X could be
    // produced from Z and Z from X.
    let template = Template::new(3)
        .with_range(X, 0, 3)?
        .with_range(Y, 0, 3)?
        .with_range(Z, -1, 1)?
        .with_abs(X, Z)?
        .with_plus(X, Y, Z)?;
    assert_generated(&template, &[&[0, 0, 0], &[1, 0, 1]]);
    Ok(())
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

#[test]
fn a_remainder_by_minus_one_accepts_the_least_integer() -> Result<(), TemplateError> {
    // X \ Y = 0, X in i32::MIN..=i32::MIN + 1, Y = -1: the remainder of
    // i32::MIN by -1 is 0, as only the quotient overflows there, so the test
    // holds at both values, where X is enumerated and where Y produces X
    // with one evaluation.
    let template = Template::new(2)
        .with_range(X, i32::MIN, i32::MIN + 1)?
        .with_range(Y, -1, -1)?
        .with_remainder(X, Y)?;
    assert_rows(&template, &[&[i32::MIN, -1], &[i32::MIN + 1, -1]]);
    let (_, generating) = run(&template, Schedule::Generating);
    assert_eq!(generating.expression_evaluations, 1);
    Ok(())
}

#[test]
fn the_order_of_two_remainder_tests_keeps_their_rows() -> Result<(), TemplateError> {
    // X \ Y = 0 and X \ Z = 0, X in i32::MIN..=i32::MIN + 3, Y = -1 and
    // Z = -2. Y is bound first, so in either order the remainder by -1
    // produces the four values of X and the remainder by -2 is tested: the
    // rows are the even values of X, i32::MIN among them.
    let domains = Template::new(3)
        .with_range(X, i32::MIN, i32::MIN + 3)?
        .with_range(Y, -1, -1)?
        .with_range(Z, -2, -2)?;
    let by_minus_one_first = domains.clone().with_remainder(X, Y)?.with_remainder(X, Z)?;
    let by_minus_two_first = domains.with_remainder(X, Z)?.with_remainder(X, Y)?;
    let expected: &[&[i32]] = &[&[i32::MIN, -1, -2], &[i32::MIN + 2, -1, -2]];
    assert_rows(&by_minus_one_first, expected);
    assert_rows(&by_minus_two_first, expected);
    for template in [&by_minus_one_first, &by_minus_two_first] {
        assert_eq!(run(template, Schedule::Generating).1.candidates, 4);
    }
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
    // Three facts and two multiples, i32::MIN and 0, in the facts' span: the
    // multiples are produced, one evaluation, and each is tested for
    // membership, so a multiple is retained only where it is a fact.
    let cases: [(Vec<i32>, &[&[i32]]); 2] = [
        (
            vec![i32::MIN, 0, 5],
            &[&[i32::MIN, i32::MIN], &[0, i32::MIN]],
        ),
        // 0 lies between the facts but is not one of them.
        (vec![i32::MIN, 5, 7], &[&[i32::MIN, i32::MIN]]),
    ];
    for (facts, expected) in cases {
        let template = least_divisor()?.with_facts(X, facts)?;
        assert_generated(&template, expected);
        let (_, generating) = run(&template, Schedule::Generating);
        assert_eq!(generating.expression_evaluations, 1, "{template:?}");
    }
    Ok(())
}

#[test]
fn a_slot_takes_the_values_its_ranges_share() -> Result<(), TemplateError> {
    let template = Template::new(1).with_range(X, 0, 5)?.with_range(X, 3, 8)?;
    assert_rows(&template, &[&[3], &[4], &[5]]);
    Ok(())
}

#[test]
fn a_slot_takes_the_values_its_range_and_facts_share() -> Result<(), TemplateError> {
    let template = Template::new(1)
        .with_range(X, 0, 5)?
        .with_facts(X, vec![4, 7])?;
    assert_rows(&template, &[&[4]]);
    Ok(())
}

#[test]
fn a_produced_value_is_retained_once_for_each_fact_equal_to_it() -> Result<(), TemplateError> {
    // X in 1..=1, Y's fact column [2, 2] and X + X = Y. The filter-only
    // schedule binds Y to each fact; the generating schedule produces Y = 2
    // from the sum, and keeps it once for each fact equal to it.
    let template = Template::new(2)
        .with_range(X, 1, 1)?
        .with_facts(Y, vec![2, 2])?
        .with_plus(X, X, Y)?;
    assert_rows(&template, &[&[1, 2], &[1, 2]]);
    Ok(())
}

#[test]
fn a_fact_column_that_only_tests_its_slot_keeps_each_occurrence() -> Result<(), TemplateError> {
    // The range binds X and the fact column [2, 2] tests it, so the row is
    // retained once for each occurrence of 2, as where the column binds X.
    let template = Template::new(1)
        .with_range(X, 0, 3)?
        .with_facts(X, vec![2, 2])?;
    assert_rows(&template, &[&[2], &[2]]);
    Ok(())
}

#[test]
fn a_slot_takes_the_values_its_range_and_dependent_range_share() -> Result<(), TemplateError> {
    // Y in 0..=2 and in 2..=X+1, X in 1..=3: Y = 2 for every X.
    let template = Template::new(2)
        .with_range(X, 1, 3)?
        .with_range(Y, 0, 2)?
        .with_dependent_range(Y, 2, X, 1)?;
    assert_rows(&template, &[&[1, 2], &[2, 2], &[3, 2]]);
    Ok(())
}

#[test]
fn the_zero_carrier_row_must_lie_in_every_dependent_range() -> Result<(), TemplateError> {
    // A template without a range or a fact column has one carrier row, all
    // zeros, which its dependent ranges test like any other row.
    let within = Template::new(2).with_dependent_range(Y, 0, X, 3)?;
    let outside = Template::new(2).with_dependent_range(Y, 1, X, 3)?;
    assert_rows(&within, &[&[0, 0]]);
    assert_rows(&outside, &[]);
    Ok(())
}

#[test]
fn an_arithmetic_test_binds_a_slot_without_a_domain() -> Result<(), TemplateError> {
    // The result of X + Y = Z, and of |X| = Y, has no domain, so the
    // generating schedule binds it to the values the test produces. The
    // filter-only schedule has no domain of the result to enumerate and
    // retains no row, so the properties below give every slot a domain.
    let sum = operands_from_one_to_two()?.with_plus(X, Y, Z)?;
    let absolute = Template::new(2).with_range(X, -1, 1)?.with_abs(X, Y)?;
    assert_eq!(
        run(&sum, Schedule::Generating).0,
        sorted_rows(&[&[1, 1, 2], &[1, 2, 3], &[2, 1, 3], &[2, 2, 4]]),
        "sum"
    );
    assert_eq!(
        run(&absolute, Schedule::Generating).0,
        sorted_rows(&[&[-1, 1], &[0, 0], &[1, 1]]),
        "absolute value"
    );
    Ok(())
}

#[test]
fn a_slot_that_nothing_binds_takes_no_value() -> Result<(), TemplateError> {
    // Y has no domain and no test produces it, so the template has no row:
    // Y is not left at zero, as in the carrier row of a template that
    // declares no range and no fact column.
    let template = Template::new(2).with_range(X, 0, 1)?;
    assert_rows(&template, &[]);
    Ok(())
}

#[test]
fn a_slot_bounded_only_by_itself_is_bound_only_by_a_test() -> Result<(), TemplateError> {
    // X in 1..=1, Y in 1..=Y and X + X = Y. Y's one domain admits every
    // value from 1 but is bounded by Y itself, so the domains do not bind Y,
    // and the schedules need not agree. The generating schedule produces
    // Y = 2 from the sum; the filter-only schedule cannot bind Y and retains
    // no row.
    let template = Template::new(2)
        .with_range(X, 1, 1)?
        .with_dependent_range(Y, 1, Y, 0)?
        .with_plus(X, X, Y)?;
    assert_eq!(
        run(&template, Schedule::Generating).0,
        sorted_rows(&[&[1, 2]]),
        "generating"
    );
    assert_eq!(
        run(&template, Schedule::FilterOnly).0,
        sorted_rows(&[]),
        "filter-only"
    );
    Ok(())
}

#[test]
fn an_empty_domain_ends_the_enumeration_before_any_work() -> Result<(), TemplateError> {
    // X in 0..=9 and X + X = Y, with Z's range 1..=0 or its fact column
    // empty: the template has no row. The generating schedule would bind X,
    // then produce Y from the sum, before it met Z, so a walk that found the
    // empty domain only there would evaluate the sum ten times.
    let operands = Template::new(3).with_range(X, 0, 9)?.with_plus(X, X, Y)?;
    let empty_range = operands.clone().with_range(Z, 1, 0)?;
    let empty_facts = operands.with_facts(Z, Vec::new())?;
    for template in [&empty_range, &empty_facts] {
        for schedule in [Schedule::FilterOnly, Schedule::Generating] {
            let template = template.clone().with_schedule(schedule);
            let mut charged = 0;
            let mut stats = EnumerationStats::default();
            let bindings = rows(
                &template,
                &Atoms::empty(1),
                &mut limited(&mut charged),
                &mut stats,
            )
            .expect("the enumeration stays within the work limit");
            assert!(bindings.to_rows().is_empty(), "{template:?}");
            assert_eq!(stats, EnumerationStats::default(), "{template:?}");
            assert_eq!(charged, 0, "{template:?}");
        }
    }
    Ok(())
}

/// Asserts that `template`, which has no comparison and whose every domain
/// binds a slot under `schedule`, retains a row and makes no integer
/// comparison.
fn assert_no_domain_retested(template: &Template, schedule: Schedule) {
    let (rows, stats) = run(template, schedule);
    assert!(!rows.is_empty(), "{schedule:?}: no row");
    assert_eq!(stats.integer_comparisons, 0, "{schedule:?}");
}

#[test]
fn a_domain_that_binds_a_slot_is_not_tested_again() -> Result<(), TemplateError> {
    // Testing a row against the domain that gave the slot its value would
    // charge work that cannot change the row. The domains bind by
    // enumeration (a range, a fact column, a dependent range) or with a
    // test that produces the slot: X + X = Y into Y's facts, and the
    // multiples of Y within X's range.
    let range = Template::new(1).with_range(X, 0, 2)?;
    let facts = Template::new(1).with_facts(X, vec![1, 2])?;
    let dependent = Template::new(2)
        .with_range(X, 1, 2)?
        .with_dependent_range(Y, 0, X, 0)?;
    let sum_into_facts = Template::new(2)
        .with_range(X, 1, 2)?
        .with_facts(Y, vec![2, 3, 4])?
        .with_plus(X, X, Y)?;
    let multiples = Template::new(2)
        .with_range(X, 1, 6)?
        .with_range(Y, 2, 3)?
        .with_remainder(X, Y)?;
    for template in [&range, &facts, &dependent] {
        assert_no_domain_retested(template, Schedule::FilterOnly);
    }
    // The generating schedule lifts a dependent range to a static one and
    // keeps the dependent range as a test, so it is left out here.
    for template in [&range, &facts, &sum_into_facts, &multiples] {
        assert_no_domain_retested(template, Schedule::Generating);
    }
    Ok(())
}

#[test]
fn each_residual_test_made_is_counted_and_charged_one_unit() -> Result<(), TemplateError> {
    // X and Y in 0..=1 and Z in 0..=2 give 12 candidates. The filter-only
    // schedule tests X + Y = Z on each, 12 evaluations; the 4 sums go on
    // to Z in 1..=2, 4 comparisons; the 3 that lie there go on to X < Y,
    // 3 comparisons; and 1 row is retained. Each candidate, test made and
    // retained row is charged one unit.
    let template = Template::new(3)
        .with_range(X, 0, 1)?
        .with_range(Y, 0, 1)?
        .with_range(Z, 0, 2)?
        .with_range(Z, 1, 2)?
        .with_plus(X, Y, Z)?
        .with_lt(X, Y)?;
    let mut charged = 0;
    let mut stats = EnumerationStats::default();
    let bindings = rows(
        &template,
        &Atoms::empty(1),
        &mut limited(&mut charged),
        &mut stats,
    )
    .expect("the enumeration stays within the work limit");
    assert_eq!(bindings.to_rows(), vec![vec![0, 1, 1]]);
    assert_eq!(stats.candidates, 12);
    assert_eq!(stats.expression_evaluations, 12);
    assert_eq!(stats.integer_comparisons, 4 + 3);
    assert_eq!(stats.retained, 1);
    assert_eq!(charged, 12 + 12 + 4 + 3 + 1);
    Ok(())
}

#[test]
fn a_produced_slot_is_charged_one_test_of_its_dependent_range() -> Result<(), TemplateError> {
    // X in 0..=0, Y in 0..=X and X + X = Y. The generating schedule bounds Y
    // by 0..=0, the range its dependent range admits under X's range, and
    // produces Y from the sum, so the dependent range alone is left to test
    // Y: the one row costs its candidate, that test and its retention.
    const ONE_ROW: u64 = 3;
    let template = Template::new(2)
        .with_range(X, 0, 0)?
        .with_dependent_range(Y, 0, X, 0)?
        .with_plus(X, X, Y)?
        .with_schedule(Schedule::Generating);
    let mut charged = 0;
    let mut account = |units| {
        charged += units;
        if charged > ONE_ROW {
            Err(OverLimit)
        } else {
            Ok(())
        }
    };
    let mut stats = EnumerationStats::default();
    let bindings = rows(&template, &Atoms::empty(1), &mut account, &mut stats)
        .expect("the one row stays within its three units of work");
    assert_eq!(bindings.to_rows(), vec![vec![0, 0]]);
    assert_eq!(stats.integer_comparisons, 1);
    Ok(())
}

/// A domain a random template declares for one slot.
#[derive(Clone, Debug)]
enum Domain {
    /// `lo..lo + len`, empty where `len` is zero.
    Range {
        lo: i32,
        len: i32,
    },
    Facts(Vec<i32>),
    /// `lo..=row[parent] + delta`, where `parent` is another slot.
    Dependent {
        lo: i32,
        parent: usize,
        delta: i32,
    },
}

impl Domain {
    /// How many times the domain holds `value`, the value of its slot in
    /// `row`: once for each occurrence in a fact column, else once or never.
    fn occurrences(&self, value: i32, row: &[i32]) -> usize {
        match self {
            Domain::Range { lo, len } => usize::from((*lo..lo + len).contains(&value)),
            Domain::Facts(values) => values.iter().filter(|&&fact| fact == value).count(),
            Domain::Dependent { lo, parent, delta } => usize::from(
                row[*parent]
                    .checked_add(*delta)
                    .is_some_and(|hi| (*lo..=hi).contains(&value)),
            ),
        }
    }
}

/// A test a random template applies to each row.
#[derive(Clone, Copy, Debug)]
enum Test {
    Remainder {
        dividend: usize,
        divisor: usize,
    },
    Quotient {
        dividend: usize,
        divisor: usize,
        quot: usize,
    },
    Plus {
        left: usize,
        right: usize,
        result: usize,
    },
    Times {
        left: usize,
        right: usize,
        result: usize,
    },
    Abs {
        input: usize,
        result: usize,
    },
    Less {
        left: usize,
        right: usize,
    },
    Distinct {
        left: usize,
        right: usize,
    },
}

impl Test {
    /// Whether `row` passes: an operation without a value, or with a value
    /// outside `i32`, fails.
    fn holds(self, row: &[i32]) -> bool {
        match self {
            // A remainder by -1 is 0 for every dividend, i32::MIN included.
            Test::Remainder { dividend, divisor } => {
                row[divisor] != 0 && row[dividend].wrapping_rem(row[divisor]) == 0
            }
            Test::Quotient {
                dividend,
                divisor,
                quot,
            } => row[dividend].checked_div(row[divisor]) == Some(row[quot]),
            Test::Plus {
                left,
                right,
                result,
            } => row[left].checked_add(row[right]) == Some(row[result]),
            Test::Times {
                left,
                right,
                result,
            } => row[left].checked_mul(row[right]) == Some(row[result]),
            Test::Abs { input, result } => row[input].checked_abs() == Some(row[result]),
            Test::Less { left, right } => row[left] < row[right],
            Test::Distinct { left, right } => row[left] != row[right],
        }
    }
}

/// A random template, described independently of the enumeration. The slots
/// are ranked in a random order, every slot has a domain, and a dependent
/// range is bounded by a slot of lower rank, so the dependent ranges form no
/// cycle and the domains bind every slot: the filter-only schedule can
/// enumerate every slot and is a reference for the generating one.
#[derive(Clone, Debug)]
struct Model {
    width: usize,
    /// Each slot's domains, in the order the template declares them.
    declarations: Vec<(usize, Domain)>,
    tests: Vec<Test>,
}

impl Model {
    fn template(&self) -> Result<Template, TemplateError> {
        let mut template = Template::new(self.width);
        for (slot, domain) in &self.declarations {
            template = match domain {
                Domain::Range { lo, len } => template.with_range(*slot, *lo, lo + len - 1),
                Domain::Facts(values) => template.with_facts(*slot, values.clone()),
                Domain::Dependent { lo, parent, delta } => {
                    template.with_dependent_range(*slot, *lo, *parent, *delta)
                }
            }?;
        }
        for test in &self.tests {
            template = match *test {
                Test::Remainder { dividend, divisor } => template.with_remainder(dividend, divisor),
                Test::Quotient {
                    dividend,
                    divisor,
                    quot,
                } => template.with_quotient(dividend, divisor, quot),
                Test::Plus {
                    left,
                    right,
                    result,
                } => template.with_plus(left, right, result),
                Test::Times {
                    left,
                    right,
                    result,
                } => template.with_times(left, right, result),
                Test::Abs { input, result } => template.with_abs(input, result),
                Test::Less { left, right } => template.with_lt(left, right),
                Test::Distinct { left, right } => template.with_ne(left, right),
            }?;
        }
        Ok(template)
    }

    /// How many times the template retains `row`: never where a test fails,
    /// else the product of the times each declared domain holds its slot's
    /// value.
    fn occurrences(&self, row: &[i32]) -> usize {
        if !self.tests.iter().all(|test| test.holds(row)) {
            return 0;
        }
        self.declarations
            .iter()
            .map(|(slot, domain)| domain.occurrences(row[*slot], row))
            .product()
    }
}

/// Every value a slot of a model can take: ranges and fact columns lie in
/// -2..=4, and a dependent range starts at -1 and ends at most 1 above the
/// slot that bounds it, so at most 2 above a range or a fact column.
const VALUES: RangeInclusive<i32> = -2..=6;

/// The rows of `model` by definition, in lexicographic order: each
/// assignment of [`VALUES`] to its slots, as often as the model retains it.
fn satisfying(model: &Model) -> Vec<Vec<i32>> {
    let (first, last) = (*VALUES.start(), *VALUES.end());
    let mut satisfying = Vec::new();
    let mut row = vec![first; model.width];
    loop {
        satisfying.extend(std::iter::repeat_n(row.clone(), model.occurrences(&row)));
        let Some(slot) = row.iter().rposition(|&value| value < last) else {
            return satisfying;
        };
        row[slot] += 1;
        row[slot + 1..].fill(first);
    }
}

/// A domain for the slot of `rank`: a range or a fact column of at most three
/// values, or a dependent range, which names the rank of the slot that bounds
/// it. So the filter-only schedule visits at most 3 × 7 × 8 candidates of a
/// model: a range or fact column at rank 0, then dependent ranges of at most
/// 7 and 8 values.
fn domain(rank: usize) -> BoxedStrategy<Domain> {
    let range = (-2..=2, 0..=3).prop_map(|(lo, len)| Domain::Range { lo, len });
    let facts = prop::collection::vec(-2..=4, 0..=3).prop_map(Domain::Facts);
    if rank == 0 {
        return prop_oneof![range, facts].boxed();
    }
    let dependent = (-1..=1, 0..rank, -1..=1).prop_map(|(lo, parent, delta)| Domain::Dependent {
        lo,
        parent,
        delta,
    });
    prop_oneof![range, facts, dependent].boxed()
}

/// A test over the slots of a model `width` slots wide; the arithmetic
/// tests, which the generating schedule may use, are the likelier.
fn test(width: usize) -> impl Strategy<Value = Test> {
    let slot = move || 0..width;
    prop_oneof![
        2 => (slot(), slot()).prop_map(|(dividend, divisor)| Test::Remainder { dividend, divisor }),
        2 => (slot(), slot(), slot()).prop_map(|(dividend, divisor, quot)| Test::Quotient {
            dividend,
            divisor,
            quot
        }),
        2 => (slot(), slot(), slot()).prop_map(|(left, right, result)| Test::Plus {
            left,
            right,
            result
        }),
        2 => (slot(), slot(), slot()).prop_map(|(left, right, result)| Test::Times {
            left,
            right,
            result
        }),
        2 => (slot(), slot()).prop_map(|(input, result)| Test::Abs { input, result }),
        1 => (slot(), slot()).prop_map(|(left, right)| Test::Less { left, right }),
        1 => (slot(), slot()).prop_map(|(left, right)| Test::Distinct { left, right }),
    ]
}

/// Models of one to three slots and up to three tests. Each slot has one or
/// two domains, declared in a random order.
fn model() -> impl Strategy<Value = Model> {
    (1_usize..=3).prop_flat_map(|width| {
        let domains: Vec<_> = (0..width)
            .map(|rank| {
                prop_oneof![
                    5 => prop::collection::vec(domain(rank), 1),
                    2 => prop::collection::vec(domain(rank), 2),
                ]
            })
            .collect();
        let ranked = Just((0..width).collect::<Vec<usize>>()).prop_shuffle();
        let declarations = (domains, ranked)
            .prop_map(|(domains, ranked)| {
                let mut declarations = Vec::new();
                for (rank, domains) in domains.into_iter().enumerate() {
                    for domain in domains {
                        let domain = match domain {
                            Domain::Dependent { lo, parent, delta } => Domain::Dependent {
                                lo,
                                parent: ranked[parent],
                                delta,
                            },
                            other => other,
                        };
                        declarations.push((ranked[rank], domain));
                    }
                }
                declarations
            })
            .prop_shuffle();
        (declarations, prop::collection::vec(test(width), 0..=3)).prop_map(
            move |(declarations, tests)| Model {
                width,
                declarations,
                tests,
            },
        )
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    fn generating_rows_equal_filter_only_rows(model in model()) {
        let template = model.template().expect("the model's slots lie within its width");
        prop_assert_eq!(
            run(&template, Schedule::Generating).0,
            run(&template, Schedule::FilterOnly).0
        );
    }

    #[test]
    fn filter_only_rows_are_the_satisfying_assignments(model in model()) {
        let template = model.template().expect("the model's slots lie within its width");
        prop_assert_eq!(run(&template, Schedule::FilterOnly).0, satisfying(&model));
    }
}

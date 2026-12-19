//! A remainder test overflows only where it divides `i32::MIN` by `-1`, and
//! the rows of a template retain no row on which a test overflows. A caller
//! that must refuse such a row instead asks first whether the domains may
//! give a remainder test that pair. The answer errs only toward yes: it
//! reads a dependent range by its lower bound alone, and a slot without a
//! domain may take any value.

use zetesis_algebra::{Template, TemplateError};

const X: usize = 0;
const Y: usize = 1;
const Z: usize = 2;

/// `domains` with the test `X \ Y = 0`.
fn remainder(domains: Template) -> Result<Template, TemplateError> {
    domains.with_remainder(X, Y)
}

#[test]
fn a_remainder_may_overflow_where_every_domain_may_hold_the_pair() -> Result<(), TemplateError> {
    let templates = [
        // The ranges hold exactly i32::MIN and -1.
        remainder(
            Template::new(2)
                .with_range(X, i32::MIN, i32::MIN)?
                .with_range(Y, -1, -1)?,
        )?,
        // A fact column of each holds the pair, beside a range that does.
        remainder(
            Template::new(2)
                .with_range(X, i32::MIN, 0)?
                .with_facts(X, vec![i32::MIN, 3])?
                .with_facts(Y, vec![-1, 2])?,
        )?,
        // X's range is bounded by Y and starts at i32::MIN.
        remainder(
            Template::new(2)
                .with_dependent_range(X, i32::MIN, Y, 0)?
                .with_range(Y, -1, 1)?,
        )?,
        // X has no domain, beside a sum that cannot overflow.
        remainder(Template::new(3).with_range(Y, -1, 1)?)?
            .with_range(Z, 0, 1)?
            .with_plus(Y, Z, Z)?,
    ];
    for template in templates {
        assert!(template.remainder_may_overflow(), "{template:?}");
    }
    Ok(())
}

#[test]
fn a_remainder_cannot_overflow_where_one_domain_excludes_the_pair() -> Result<(), TemplateError> {
    let dividend = || Template::new(2).with_range(X, i32::MIN, 0);
    let divisor = || Template::new(2).with_range(Y, -1, 1);
    let templates = [
        // X's range starts above i32::MIN.
        remainder(divisor()?.with_range(X, i32::MIN + 1, 0)?)?,
        // X's fact column lacks i32::MIN, beside a range that holds it.
        remainder(
            divisor()?
                .with_range(X, i32::MIN, 0)?
                .with_facts(X, vec![3])?,
        )?,
        // X's range bounded by Y starts above i32::MIN.
        remainder(
            divisor()?
                .with_range(X, i32::MIN, 0)?
                .with_dependent_range(X, i32::MIN + 1, Y, 0)?,
        )?,
        // Y's range lies above -1.
        remainder(dividend()?.with_range(Y, 0, 1)?)?,
        // Y's fact column lacks -1.
        remainder(dividend()?.with_facts(Y, vec![1, 2])?)?,
        // Y's range bounded by X starts above -1.
        remainder(dividend()?.with_dependent_range(Y, 0, X, 1)?)?,
    ];
    for template in templates {
        assert!(!template.remainder_may_overflow(), "{template:?}");
    }
    Ok(())
}

#[test]
fn a_template_without_a_remainder_test_has_none_to_overflow() -> Result<(), TemplateError> {
    let template = Template::new(2)
        .with_range(X, i32::MIN, i32::MIN)?
        .with_range(Y, -1, -1)?;
    assert!(!template.remainder_may_overflow());
    Ok(())
}

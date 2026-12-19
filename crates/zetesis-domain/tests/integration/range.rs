//! A checked interval transfer encloses every value an operation takes over
//! two intervals, and declines where some pair of operands has none.

use themelios_program::term::BinaryOp;
use zetesis_domain::Range;

#[test]
fn the_remainder_of_the_least_integer_by_minus_one_is_zero() {
    // A remainder needs no quotient, so this one is defined though the
    // quotient of the same operands overflows.
    let remainder = Range::point(i32::MIN).binary(BinaryOp::Mod, Range::point(-1));
    assert_eq!(remainder.map(Range::bounds), Some((0, 0)));
}

#[test]
fn the_quotient_of_the_least_integer_by_minus_one_declines() {
    let quotient = Range::point(i32::MIN).binary(BinaryOp::Div, Range::point(-1));
    assert_eq!(quotient, None);
}

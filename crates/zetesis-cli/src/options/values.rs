//! Checked human units at the argument boundary; library settings retain bytes and seconds.

pub(super) fn seconds(value: &str) -> Result<u64, String> {
    quantity(value, &[("", 1), ("s", 1), ("m", 60), ("h", 3_600)]).map_err(|()| {
        "expected whole seconds or a whole number with s, m or h; value must fit u64 seconds"
            .to_owned()
    })
}

/// One `NAME=VALUE` constant definition, checked on its own; a name given
/// twice is refused when the definitions are bound together.
pub(super) fn constant(value: &str) -> Result<String, String> {
    zetesis_themelios::ConstantBindings::parse([value])
        .map(|_| value.to_owned())
        .map_err(|error| error.to_string())
}

fn quantity(value: &str, units: &[(&str, u64)]) -> Result<u64, ()> {
    let boundary = value
        .find(|character: char| !character.is_ascii_digit())
        .unwrap_or(value.len());
    let (number, suffix) = value.split_at(boundary);
    let amount: u64 = number.parse().map_err(|_| ())?;
    let factor = units
        .iter()
        .find_map(|(unit, factor)| (*unit == suffix).then_some(*factor))
        .ok_or(())?;
    amount.checked_mul(factor).ok_or(())
}

//! The contract a corpus program states in its leading comments, in the
//! elenctic tags the corpus uses (ruling 0018): `@expect`, `@count`, `@cost`,
//! `@answer-set`, `@optimal`, `@cautious`, `@cautious optimal` and `@note`.

use super::{Contract, Error, Family, Satisfiability};
use crate::answers;

/// The contract of the program `text` at `path`, from the annotation lines
/// of its leading comment block: the lines before the first one that is
/// neither blank nor an ordinary `%` comment. An annotation anywhere else is
/// refused rather than ignored, and so is a block comment in the header,
/// which this reader does not lex.
///
/// # Errors
/// [`Error::Contract`] for a misplaced, unknown, malformed or conflicting
/// annotation, or a header without `@expect`.
pub(crate) fn contract(path: &str, text: &str) -> Result<Contract, Error> {
    let mut header = Vec::new();
    let mut in_header = true;
    for line in text.lines() {
        let trimmed = line.trim();
        if in_header && trimmed.starts_with("%*") {
            return Err(Error::Contract(format!(
                "block comment in the header of {path}"
            )));
        }
        in_header &= trimmed.is_empty() || trimmed.starts_with('%');
        if is_annotation(line) {
            if !in_header {
                return Err(Error::Contract(format!(
                    "annotation after the header of {path}"
                )));
            }
            header.push(line);
        }
    }
    translate(&header).map_err(|error| match error {
        Error::Contract(detail) => Error::Contract(format!("{path}: {detail}")),
        other => other,
    })
}

/// Refuse any annotation in `text`, a file that is not a runnable program.
///
/// # Errors
/// [`Error::Contract`] naming `path`.
pub(crate) fn none(path: &str, text: &str) -> Result<(), Error> {
    if text.lines().any(is_annotation) {
        return Err(Error::Contract(format!(
            "annotation in included file {path}"
        )));
    }
    Ok(())
}

fn is_annotation(line: &str) -> bool {
    crate::tags::tag_line(line).is_some()
}

fn invalid(detail: &str) -> Error {
    Error::Contract(detail.into())
}
fn braces(text: &str) -> Result<&str, Error> {
    text.strip_prefix('{')
        .and_then(|value| value.strip_suffix('}'))
        .map(str::trim)
        .ok_or_else(|| invalid("annotation requires braces"))
}
fn symbols(text: &str) -> Result<Vec<String>, Error> {
    answers::split_display(braces(text)?, true, answers::Limits::for_bytes(text.len()))
        .map_err(|error| Error::Contract(error.to_string()))
}
/// The family a `@cautious` claim ranges over and its braced symbols: the
/// optimal answer sets after `optimal`, every answer set when no scope is
/// written. Any other scope is refused.
fn cautious_scope(argument: &str) -> Result<(Family, &str), Error> {
    if let Some(symbols) = argument.strip_prefix("optimal ") {
        Ok((Family::Optimal, symbols.trim()))
    } else if argument.starts_with('{') {
        Ok((Family::All, argument))
    } else {
        Err(invalid("unsupported required-symbol annotation scope"))
    }
}
fn set<T: PartialEq>(slot: &mut Option<T>, value: T) -> Result<(), Error> {
    if slot.as_ref().is_some_and(|previous| previous != &value) {
        return Err(invalid("conflicting annotation contracts"));
    }
    *slot = Some(value);
    Ok(())
}

/// The contract that the ordered annotation lines `annotations` state.
fn translate(annotations: &[&str]) -> Result<Contract, Error> {
    let mut satisfiability = None;
    let mut family = None;
    let mut shown_set_count = None;
    let mut cost = None;
    let mut witnesses = Vec::new();
    let mut required_symbols = Vec::new();
    let mut notes = Vec::new();
    for annotation in annotations {
        let text = annotation
            .trim_start()
            .strip_prefix("% @")
            .ok_or_else(|| invalid("unsupported annotation comment"))?;
        let (tag, argument) = text
            .split_once(char::is_whitespace)
            .ok_or_else(|| invalid("annotation argument is missing"))?;
        let argument = argument.trim();
        match tag {
            "expect" => set(
                &mut satisfiability,
                match argument {
                    "sat" => Satisfiability::Sat,
                    "unsat" => Satisfiability::Unsat,
                    _ => return Err(invalid("unsupported satisfiability annotation")),
                },
            )?,
            "count" => {
                let (scope, count) = argument
                    .strip_prefix("optimal ")
                    .map_or((Family::All, argument), |count| {
                        (Family::Optimal, count.trim())
                    });
                set(&mut family, scope)?;
                set(
                    &mut shown_set_count,
                    count
                        .parse::<u64>()
                        .map_err(|error| Error::Contract(error.to_string()))?,
                )?;
            }
            "cost" => {
                set(&mut family, Family::Optimal)?;
                set(
                    &mut cost,
                    answers::parse_costs(
                        braces(argument)?,
                        answers::Limits::for_bytes(argument.len()),
                    )
                    .map_err(|error| Error::Contract(error.to_string()))?,
                )?;
            }
            "answer-set" | "optimal" => {
                set(
                    &mut family,
                    if tag == "answer-set" {
                        Family::All
                    } else {
                        Family::Optimal
                    },
                )?;
                witnesses.push(symbols(argument)?);
            }
            "cautious" => {
                let (scope, argument) = cautious_scope(argument)?;
                set(&mut family, scope)?;
                required_symbols.extend(symbols(argument)?);
            }
            "note" => notes.push(argument.to_owned()),
            _ => return Err(invalid("unsupported annotation")),
        }
    }
    required_symbols.sort();
    let contract = Contract {
        satisfiability: satisfiability.ok_or_else(|| invalid("missing @expect contract"))?,
        family: family.unwrap_or(Family::All),
        model_count: None,
        shown_set_count,
        cost,
        witnesses,
        required_symbols,
        notes,
    };
    contract.validate()?;
    Ok(contract)
}

#[cfg(test)]
mod tests;

//! Event-bounded preparation into the same authoritative scalar/packed Row.
//! This is the existing row selection/count/copy algorithm with admission of
//! its one optional packed buffer before allocation. Other sources keep their
//! established preparation path and tariff.

use zetesis_algebra::{MeterBytes, Quota, Stop};

use super::{Literals, Row, Word, append, count_words};
use crate::regions::Meter;
use crate::regions::ledger::UsedCapture;
use crate::regions::reasons::{Decline, Refusal};

impl Row {
    pub(in crate::regions::ledger) fn prepare_used<Q: Quota + ?Sized>(
        literals: Literals,
        bytes: &mut MeterBytes,
        capture: &mut UsedCapture,
        work: &mut Meter<'_, Q>,
    ) -> Result<Self, Refusal<Q::Error>> {
        let scalar_bytes = literals.retained_bytes();
        let premise_words = count_words(
            literals.conditions.iter().map(|&(atom, _)| atom),
            &mut capture.remaining,
            work,
        )?
        .ok_or(Refusal::Declined(Decline::Work))?;
        let output_words = count_words(
            literals.outputs.iter().map(|&(atom, _)| atom),
            &mut capture.remaining,
            work,
        )?
        .ok_or(Refusal::Declined(Decline::Work))?;
        let count = premise_words
            .checked_add(output_words)
            .ok_or(Stop::StorageLimit)?;
        let requested = count as u128 * size_of::<Word>() as u128;
        if requested >= scalar_bytes {
            return Ok(Self::Scalar(literals));
        }
        let mut words = capture.event(work).reserve::<Word>(bytes, count)?;
        if words.capacity() as u128 * size_of::<Word>() as u128 >= scalar_bytes {
            return Ok(Self::Scalar(literals));
        }
        for &(atom, held) in &literals.conditions {
            capture.event(work).visit()?;
            append(&mut words, 0, atom, held);
        }
        for &(atom, present) in &literals.outputs {
            capture.event(work).visit()?;
            append(&mut words, premise_words, atom, present);
        }
        debug_assert_eq!(words.len(), count);
        Ok(Self::Packed {
            words,
            premise_words,
            conditions: literals.conditions.len(),
            outputs: literals.outputs.len(),
        })
    }
}

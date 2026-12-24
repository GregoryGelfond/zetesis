//! Named-capacity accounting, with requested replacement and observed capacity
//! checks. A refused reservation can leave larger retained capacity; it is
//! charged before returning. These measures are not allocator/RSS guarantees.

use std::mem::size_of;

use zetesis_algebra::MeterBytes;

use super::Fault;

#[derive(Clone, Debug)]
pub(super) struct Budget {
    pub(super) used: u128,
    pub(super) peak: u128,
    pub(super) limit: usize,
}

impl Budget {
    pub(super) fn new(limit: usize, initial: usize) -> Self {
        Self {
            used: initial as u128,
            peak: initial as u128,
            limit,
        }
    }

    pub(super) fn check(&self) -> Result<(), Fault> {
        self.check_extra(0)
    }

    pub(super) fn check_extra(&self, extra: u128) -> Result<(), Fault> {
        let required = self.used.checked_add(extra).ok_or(Fault::Overflow)?;
        MeterBytes::check(required, self.limit as u128).map_err(|_| Fault::Storage {
            required,
            limit: self.limit,
        })
    }

    pub(super) fn add(&mut self, bytes: u128) -> Result<(), Fault> {
        self.check_extra(bytes)?;
        self.used += bytes;
        self.peak = self.peak.max(self.used);
        Ok(())
    }

    pub(super) fn observed(&mut self, before: u128, after: u128) -> Result<(), Fault> {
        // Reservation succeeded. Count both old and replacement capacities as
        // a conservative overlap envelope; rejected preflight checks never
        // contribute to this peak. This is not an allocator trace.
        let overlap = self.used.checked_add(after).ok_or(Fault::Overflow)?;
        let overlap_admission =
            MeterBytes::observe_peak(overlap, self.limit as u128, &mut self.peak);
        // Retained-size overflow still takes precedence over overlap refusal.
        self.used = self
            .used
            .checked_sub(before)
            .and_then(|n| n.checked_add(after))
            .ok_or(Fault::Overflow)?;
        overlap_admission.map_err(|_| Fault::Storage {
            required: overlap,
            limit: self.limit,
        })?;
        self.check()
    }
}

pub(super) fn capacity<T>(values: &Vec<T>) -> u128 {
    values.capacity() as u128 * size_of::<T>() as u128
}

fn target_capacity(len: usize, capacity: usize, additional: usize) -> Result<usize, Fault> {
    let count = len.checked_add(additional).ok_or(Fault::Overflow)?;
    Ok(if count <= capacity {
        capacity
    } else {
        count.max(capacity.checked_mul(2).unwrap_or(count)).max(4)
    })
}

/// The capacity reached by growing for `additional` cells one at a time:
/// [`target_capacity`] applied once per cell.
pub(super) fn chain_capacity(
    len: usize,
    capacity: usize,
    additional: usize,
) -> Result<usize, Fault> {
    let count = len.checked_add(additional).ok_or(Fault::Overflow)?;
    let mut target = capacity;
    while target < count {
        target = target.checked_mul(2).ok_or(Fault::Overflow)?.max(4);
    }
    Ok(target)
}

/// [`reserve`] for `additional` cells at the capacity one-at-a-time growth
/// would reach, so a batch leaves the same capacity as its rows one by one.
pub(super) fn reserve_rows<T>(
    values: &mut Vec<T>,
    additional: usize,
    budget: &mut Budget,
) -> Result<(), Fault> {
    let target = chain_capacity(values.len(), values.capacity(), additional)?;
    if target <= values.capacity() {
        return budget.check();
    }
    let before = capacity(values);
    budget.check_extra(target as u128 * size_of::<T>() as u128)?;
    values
        .try_reserve_exact(target - values.len())
        .map_err(|_| Fault::Allocation)?;
    budget.observed(before, capacity(values))
}

/// Give back the room of `values` beyond `target` cells, admitted as
/// [`reserve_rows`] admits growth: the new buffer beside the old before any
/// cell moves, then the capacity the shrink leaves. `target` must be at least
/// `values.len()`: `shrink_to` then leaves exactly `target` cells, so the
/// first check admits all the shrink keeps, and a refused shrink has not
/// started. A buffer whose capacity is at most `target` is only checked, as
/// [`reserve_rows`] checks one that needs no growth.
pub(super) fn trim_rows<T>(
    values: &mut Vec<T>,
    target: usize,
    budget: &mut Budget,
) -> Result<(), Fault> {
    if values.capacity() <= target {
        return budget.check();
    }
    let before = capacity(values);
    budget.check_extra(target as u128 * size_of::<T>() as u128)?;
    values.shrink_to(target);
    budget.observed(before, capacity(values))
}

/// Known requested capacity, before any allocation. An allocator may still
/// return more, so callers must also check the observed capacity afterwards.
pub(super) fn reservation_bytes<T>(values: &Vec<T>, additional: usize) -> Result<u128, Fault> {
    Ok(
        target_capacity(values.len(), values.capacity(), additional)? as u128
            * size_of::<T>() as u128,
    )
}

pub(super) fn reserve<T>(
    values: &mut Vec<T>,
    additional: usize,
    budget: &mut Budget,
) -> Result<(), Fault> {
    let target = target_capacity(values.len(), values.capacity(), additional)?;
    if target <= values.capacity() {
        return budget.check();
    }
    let before = capacity(values);
    budget.check_extra(target as u128 * size_of::<T>() as u128)?;
    values
        .try_reserve_exact(target - values.len())
        .map_err(|_| Fault::Allocation)?;
    budget.observed(before, capacity(values))
}

pub(super) fn reserve_text(
    text: &mut String,
    additional: usize,
    budget: &mut Budget,
) -> Result<(), Fault> {
    let target = target_capacity(text.len(), text.capacity(), additional)?;
    if target <= text.capacity() {
        return budget.check();
    }
    let before = text.capacity() as u128;
    budget.check_extra(target as u128)?;
    text.try_reserve_exact(target - text.len())
        .map_err(|_| Fault::Allocation)?;
    budget.observed(before, text.capacity() as u128)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requested_bytes_leave_current_and_peak_unchanged() {
        let budget = Budget {
            used: 8,
            peak: 32,
            limit: 12,
        };
        assert_eq!(budget.check_extra(4), Ok(()));
        assert_eq!(
            budget.check_extra(5),
            Err(Fault::Storage {
                required: 13,
                limit: 12,
            })
        );
        // The complete addition must fail before the byte ceiling can refuse.
        assert_eq!(budget.check_extra(u128::MAX), Err(Fault::Overflow));
        assert_eq!(budget.used, 8);
        assert_eq!(budget.peak, 32);
        assert_eq!(budget.limit, 12);
    }

    #[test]
    fn observed_overlap_refuses_excess_allocator_capacity() {
        let mut budget = Budget::new(24, 12);
        assert_eq!(
            budget.observed(8, 16),
            Err(Fault::Storage {
                required: 28,
                limit: 24
            })
        );
        // A refusal cannot undo the completed allocation. Its retained capacity
        // remains charged even though the transient envelope exceeded the limit.
        assert_eq!(budget.used, 20);
        assert_eq!(budget.peak, 28);
    }

    #[test]
    fn observed_overlap_accepts_the_exact_allowance() {
        let mut budget = Budget::new(28, 12);
        assert_eq!(budget.observed(8, 16), Ok(()));
        assert_eq!(budget.used, 20);
        assert_eq!(budget.peak, 28);
    }

    #[test]
    fn retained_arithmetic_failure_precedes_overlap_refusal() {
        let mut budget = Budget::new(24, 12);
        assert_eq!(budget.observed(13, 16), Err(Fault::Overflow));
        // The overlap was observed, but invalid retained arithmetic cannot
        // commit a replacement or be flattened into the overlapping refusal.
        assert_eq!(budget.used, 12);
        assert_eq!(budget.peak, 28);
        assert_eq!(budget.limit, 24);
    }

    #[test]
    fn overlap_overflow_leaves_accounting_unchanged() {
        let mut budget = Budget {
            used: u128::MAX,
            peak: u128::MAX,
            limit: usize::MAX,
        };
        assert_eq!(budget.observed(0, 1), Err(Fault::Overflow));
        assert_eq!(budget.used, u128::MAX);
        assert_eq!(budget.peak, u128::MAX);
        assert_eq!(budget.limit, usize::MAX);
    }

    #[test]
    fn a_higher_historical_peak_does_not_refuse_a_fitting_total() {
        let mut budget = Budget::new(24, 12);
        assert_eq!(
            budget.observed(8, 16),
            Err(Fault::Storage {
                required: 28,
                limit: 24,
            })
        );
        assert_eq!(budget.observed(0, 0), Ok(()));
        assert_eq!(budget.used, 20);
        assert_eq!(budget.peak, 28);
    }
}

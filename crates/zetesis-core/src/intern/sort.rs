//! One fixed-block sort; serial admissions and pooled polls are scheduling adapters.

use super::control::{self, Control};
use std::cmp::Ordering;
use std::convert::Infallible;
use std::sync::atomic::{AtomicU64, Ordering as Atomic};
use std::sync::{Mutex, PoisonError};
use zetesis_algebra::threads::Pool;

/// Entries per independently sorted block.
pub const BLOCK: usize = 1024;
const RUN: usize = 16;

/// Sort content with fixed comparison geometry, independent of pool size.
pub fn sort_by_content<T, F>(items: &mut [T], pool: Option<&Pool>, compare: F) -> u64
where
    T: Copy + Send + Sync,
    F: Fn(&T, &T) -> Ordering + Sync,
{
    let mut scratch = items.to_vec();
    sort_with_scratch(items, &mut scratch, pool, compare)
}

pub(super) fn sort_with_scratch<T, F>(
    items: &mut [T],
    scratch: &mut [T],
    pool: Option<&Pool>,
    compare: F,
) -> u64
where
    T: Copy + Send + Sync,
    F: Fn(&T, &T) -> Ordering + Sync,
{
    let (result, count) = parallel(items, scratch, pool, compare, &|| Ok::<_, Infallible>(()));
    match result {
        Ok(()) => count,
        Err(never) => match never {},
    }
}

/// Serial debit-only callers never reserve an estimate or debit unused work.
pub(super) fn serial<T, F, C>(
    items: &mut [T],
    scratch: &mut [T],
    compare: F,
    control: &mut C,
) -> (Result<(), C::Error>, u64)
where
    T: Copy,
    F: Fn(&T, &T) -> Ordering,
    C: Control + ?Sized,
{
    let mut count = 0;
    let result = (|| {
        for (block, scratch) in items.chunks_mut(BLOCK).zip(scratch.chunks_mut(BLOCK)) {
            block_sort(block, scratch, &compare, control, &mut count)?;
        }
        let mut width = BLOCK;
        while width < items.len() {
            for (input, output) in items.chunks(width * 2).zip(scratch.chunks_mut(width * 2)) {
                let (left, right) = input.split_at(width.min(input.len()));
                merge_into(left, right, output, &compare, control, &mut count)?;
            }
            control::copy(items, scratch, control)?;
            width = width.saturating_mul(2);
        }
        Ok(())
    })();
    (result, count)
}

struct Poll<'a, P>(&'a P);
impl<E, P: Fn() -> Result<(), E>> Control for Poll<'_, P> {
    type Error = E;
    fn admit(&mut self) -> Result<(), E> {
        Ok(())
    }
    fn poll(&mut self) -> Result<(), E> {
        (self.0)()
    }
}

/// Every task joins before its performed comparisons are settled. Error choice
/// follows task ordinal; control arrival may still change the performed prefix.
pub(super) fn parallel<T, F, E, P>(
    items: &mut [T],
    scratch: &mut [T],
    pool: Option<&Pool>,
    compare: F,
    observe: &P,
) -> (Result<(), E>, u64)
where
    T: Copy + Send + Sync,
    F: Fn(&T, &T) -> Ordering + Sync,
    E: Send,
    P: Fn() -> Result<(), E> + Sync,
{
    let total = AtomicU64::new(0);
    let failure = Mutex::new(None);
    let finish = |at, result: Result<(), E>, count| {
        total.fetch_add(count, Atomic::Relaxed);
        if let Err(error) = result {
            let mut failure = failure.lock().unwrap_or_else(PoisonError::into_inner);
            if failure.as_ref().is_none_or(|(old, _)| at < *old) {
                *failure = Some((at, error));
            }
        }
    };
    let block = |(at, (items, scratch)): (usize, (&mut [T], &mut [T]))| {
        let mut count = 0;
        let result = block_sort(items, scratch, &compare, &mut Poll(observe), &mut count);
        finish(at, result, count);
    };
    let parallel_blocks = items.len() > BLOCK;
    let tasks = items
        .chunks_mut(BLOCK)
        .zip(scratch.chunks_mut(BLOCK))
        .enumerate();
    match pool {
        Some(pool) if parallel_blocks => pool.scope(|scope| {
            let block = &block;
            for task in tasks {
                scope.spawn(move |_| block(task));
            }
        }),
        _ => tasks.for_each(block),
    }
    if let Some((_, error)) = failure
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .take()
    {
        return (Err(error), total.load(Atomic::Relaxed));
    }
    let mut width = BLOCK;
    while width < items.len() {
        let pair = |(at, (input, output)): (usize, (&[T], &mut [T]))| {
            let mut count = 0;
            let (left, right) = input.split_at(width.min(input.len()));
            let result = merge_into(
                left,
                right,
                output,
                &compare,
                &mut Poll(observe),
                &mut count,
            );
            finish(at, result, count);
        };
        let tasks = items
            .chunks(width * 2)
            .zip(scratch.chunks_mut(width * 2))
            .enumerate();
        match pool {
            Some(pool) => pool.scope(|scope| {
                let pair = &pair;
                for task in tasks {
                    scope.spawn(move |_| pair(task));
                }
            }),
            None => tasks.for_each(pair),
        }
        if let Some((_, error)) = failure
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
        {
            return (Err(error), total.load(Atomic::Relaxed));
        }
        if let Err(error) = control::copy(items, scratch, &mut Poll(observe)) {
            return (Err(error), total.load(Atomic::Relaxed));
        }
        width = width.saturating_mul(2);
    }
    (Ok(()), total.into_inner())
}

fn comparison<T, C: Control + ?Sized>(
    left: &T,
    right: &T,
    compare: &impl Fn(&T, &T) -> Ordering,
    control: &mut C,
    count: &mut u64,
) -> Result<Ordering, C::Error> {
    if count.is_multiple_of(zetesis_algebra::POLL_INTERVAL) {
        control.poll()?;
    }
    control.admit()?;
    let result = compare(left, right);
    *count += 1;
    Ok(result)
}

fn block_sort<T: Copy, C: Control + ?Sized>(
    block: &mut [T],
    scratch: &mut [T],
    compare: &impl Fn(&T, &T) -> Ordering,
    control: &mut C,
    count: &mut u64,
) -> Result<(), C::Error> {
    control.poll()?;
    for run in block.chunks_mut(RUN) {
        for end in 1..run.len() {
            let item = run[end];
            let (mut low, mut high) = (0, end);
            while low < high {
                let middle = low + (high - low) / 2;
                if comparison(&run[middle], &item, compare, control, count)? == Ordering::Greater {
                    high = middle;
                } else {
                    low = middle + 1;
                }
            }
            // RUN is sixteen: this copy has a fixed bound.
            run.copy_within(low..end, low + 1);
            run[low] = item;
        }
    }
    let mut width = RUN;
    while width < block.len() {
        for (input, output) in block.chunks(width * 2).zip(scratch.chunks_mut(width * 2)) {
            let (left, right) = input.split_at(width.min(input.len()));
            merge_into(left, right, output, compare, control, count)?;
        }
        control::copy(block, scratch, control)?;
        width *= 2;
    }
    Ok(())
}

fn merge_into<T: Copy, C: Control + ?Sized>(
    left: &[T],
    right: &[T],
    output: &mut [T],
    compare: &impl Fn(&T, &T) -> Ordering,
    control: &mut C,
    count: &mut u64,
) -> Result<(), C::Error> {
    let (mut i, mut j) = (0, 0);
    for (at, slot) in output.iter_mut().enumerate() {
        if at.is_multiple_of(control::COPY) {
            control.poll()?;
        }
        let take_left = if i == left.len() {
            false
        } else if j == right.len() {
            true
        } else {
            comparison(&left[i], &right[j], compare, control, count)? != Ordering::Greater
        };
        if take_left {
            *slot = left[i];
            i += 1;
        } else {
            *slot = right[j];
            j += 1;
        }
    }
    Ok(())
}

/// Merge two sorted runs, using the same comparison/move primitive as freeze.
pub(super) fn merge<T: Copy>(
    left: &[T],
    right: &[T],
    count: &mut u64,
    compare: impl Fn(&T, &T) -> Ordering,
) -> Vec<T> {
    let mut output = left.to_vec();
    output.extend_from_slice(right);
    match merge_into(
        left,
        right,
        &mut output,
        &compare,
        &mut control::Ordinary,
        count,
    ) {
        Ok(()) => output,
        Err(never) => match never {},
    }
}

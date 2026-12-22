//! The existing fresh-carrier deletion core, under its source's lifetime work.
//! Temporary capacities are observations, not a new byte allowance. Reused
//! worker scratch remains with its existing owner; no Used event is installed.

use super::{
    Context, Count, Counters, Knowledge, Known, Masks, Narrower, NarrowingScratch, NarrowingState,
    NarrowingStatistics, OriginalSubject, PartialInterpretation, Step, Width, compact_fits,
    ledger::Literals, support,
};
use std::marker::PhantomData;
use std::mem::size_of;
use zetesis_algebra::{AnswerSetsSought, Failure, Meter, MeterBytes, Quota, Stop, words::Words};

mod hooks;
#[cfg(test)]
mod tests;

type Literal = (usize, bool);

#[derive(Default)]
pub(super) struct Temporary {
    live: u128,
    pub(super) peak: u128,
}

impl Temporary {
    fn observe(&mut self, extra: u128) -> Result<(), Stop> {
        let bytes = self.live.checked_add(extra).ok_or(Stop::Allocation)?;
        MeterBytes::observe_peak(bytes, u128::MAX, &mut self.peak).map_err(|_| Stop::Allocation)
    }

    fn own(&mut self, bytes: u128) -> Result<(), Stop> {
        self.observe(bytes)?;
        self.live = self.live.checked_add(bytes).ok_or(Stop::Allocation)?;
        Ok(())
    }
}

/// Fallible private initialization: one vector initialization visit, the
/// caller's exact cell operations, then the existing two-word box transfer.
/// Observe actual temporary capacity before any fallible cell initialization.
pub(super) fn boxed<T, Q: Quota + ?Sized>(
    length: usize,
    work: &mut Meter<'_, Q>,
    temporary: &mut Temporary,
    mut initialize: impl FnMut(usize, &mut Meter<'_, Q>) -> Result<T, Failure<Q::Error>>,
) -> Result<Box<[T]>, Failure<Q::Error>> {
    work.tick()?;
    let mut values = Vec::new();
    temporary.observe(size_of::<Vec<T>>() as u128)?;
    values
        .try_reserve_exact(length)
        .map_err(|_| Stop::Allocation)?;
    temporary.observe(
        size_of::<Vec<T>>() as u128 + values.capacity() as u128 * size_of::<T>() as u128,
    )?;
    for position in 0..length {
        values.push(initialize(position, work)?);
    }
    let values = work.bounded(2, || (values.into_boxed_slice(), 2))?;
    temporary.own(length as u128 * size_of::<T>() as u128)?;
    Ok(values)
}

fn zeros<T: Default, Q: Quota + ?Sized>(
    length: usize,
    work: &mut Meter<'_, Q>,
    temporary: &mut Temporary,
) -> Result<Box<[T]>, Failure<Q::Error>> {
    boxed(length, work, temporary, |_, work| {
        work.tick()?;
        Ok(T::default())
    })
}

struct Core<'a> {
    scratch: &'a mut NarrowingScratch,
    statistics: &'a mut NarrowingStatistics,
    bound: bool,
    maximum_conditions: usize,
    temporary: &'a mut Temporary,
}

impl Narrower {
    pub(super) fn capture_minimized<Q: Quota + ?Sized>(
        &self,
        subject: OriginalSubject<'_>,
        region: &PartialInterpretation,
        scratch: &mut NarrowingScratch,
        work: &mut Meter<'_, Q>,
        statistics: &mut NarrowingStatistics,
        bound: bool,
    ) -> Result<(), Failure<Q::Error>> {
        let Some(mut capture) = scratch
            .learning
            .current()
            .begin_minimized_capture(bound, statistics)
        else {
            return Ok(());
        };
        let saved_skip = scratch.learning.skip_capture;
        scratch.learning.skip_capture = true;
        let result = work
            .within(&mut capture.remaining, |work| {
                self.minimized_core(
                    subject,
                    region,
                    work,
                    Core {
                        scratch,
                        statistics,
                        bound,
                        maximum_conditions: capture.maximum_conditions,
                        temporary: &mut capture.temporary,
                    },
                )
            })
            .map(Option::flatten);
        scratch.learning.skip_capture = saved_skip;
        scratch
            .learning
            .current()
            .finish_minimized_capture(capture, result, work, statistics)
    }

    fn minimized_core<Q: Quota + ?Sized>(
        &self,
        subject: OriginalSubject<'_>,
        region: &PartialInterpretation,
        work: &mut Meter<'_, Q>,
        capture: Core<'_>,
    ) -> Result<Option<Literals>, Failure<Q::Error>> {
        let Core {
            scratch,
            statistics,
            bound,
            maximum_conditions,
            temporary,
        } = capture;
        let mut decided = collect(region, work, temporary)?;
        let before = decided.len();
        let mut position = 0;
        let context = Context::from(subject);
        while position < decided.len() && decided.len() > 1 {
            work.poll()?;
            let core_bytes = temporary.live;
            let mut trial = PartialInterpretation::try_new_with(
                context.theory().atom_count(),
                &mut (&mut *work, &mut *temporary),
                &mut |(work, _), amount| work.bounded(amount, || ((), amount)),
                &mut |(_, temporary), bytes| temporary.observe(bytes).map_err(Failure::from),
            )?;
            temporary.own(trial.retained_bytes())?;
            // This is exactly clone/remove's ordered trial set without its
            // redundant owned copy. The literal deletion algorithm is unchanged.
            for &(atom, value) in decided[..position].iter().chain(&decided[position + 1..]) {
                work.tick()?;
                if !(if value {
                    trial.assign(atom, true)
                } else {
                    trial.assign(atom, false)
                }) {
                    return Err(Stop::InvalidProgram.into());
                }
            }
            let mut knowledge = self.minimized_knowledge(work, temporary)?;
            let refuted = match &mut knowledge.width {
                Width::Compact16(known) => {
                    self.minimized_probe(context, &mut trial, known, scratch, work, temporary)
                }
                Width::Compact32(known) => {
                    self.minimized_probe(context, &mut trial, known, scratch, work, temporary)
                }
                Width::Native(known) => {
                    self.minimized_probe(context, &mut trial, known, scratch, work, temporary)
                }
            }?;
            drop(knowledge);
            drop(trial);
            temporary.live = core_bytes;
            if refuted {
                // Each moved literal and the final length write is admitted
                // before it runs; a refused partial core is never published.
                for index in position..decided.len() - 1 {
                    work.tick()?;
                    decided[index] = decided[index + 1];
                }
                work.tick()?;
                decided.pop();
            } else {
                position += 1;
            }
        }
        let removed = (before - decided.len()) as u64;
        if bound {
            statistics.bound_explanations.shrunk += removed;
        } else {
            statistics.conflict_explanations.shrunk += removed;
        }
        if decided.is_empty() || decided.len() - 1 > maximum_conditions {
            return Ok(None);
        }
        work.tick()?;
        let (atom, value) = decided.pop().expect("nonempty completed core");
        work.tick()?;
        let mut outputs = Vec::new();
        temporary.observe(size_of::<Vec<Literal>>() as u128)?;
        outputs.try_reserve_exact(1).map_err(|_| Stop::Allocation)?;
        temporary.own(
            size_of::<Vec<Literal>>() as u128
                + outputs.capacity() as u128 * size_of::<Literal>() as u128,
        )?;
        work.tick()?;
        outputs.push((atom, !value));
        Ok(Some(Literals {
            conditions: decided,
            outputs,
        }))
    }

    fn minimized_knowledge<Q: Quota + ?Sized>(
        &self,
        work: &mut Meter<'_, Q>,
        temporary: &mut Temporary,
    ) -> Result<Knowledge<AnswerSetsSought>, Failure<Q::Error>> {
        temporary.own(size_of::<Knowledge<AnswerSetsSought>>() as u128)?;
        let width = if compact_fits::<u16>(self.counter_bound) {
            Width::Compact16(self.minimized_known(work, temporary)?)
        } else if compact_fits::<u32>(self.counter_bound) {
            Width::Compact32(self.minimized_known(work, temporary)?)
        } else {
            Width::Native(self.minimized_known(work, temporary)?)
        };
        Ok(Knowledge {
            width,
            class: PhantomData,
        })
    }

    fn minimized_known<C: Count, Q: Quota + ?Sized>(
        &self,
        work: &mut Meter<'_, Q>,
        temporary: &mut Temporary,
    ) -> Result<Known<C>, Failure<Q::Error>> {
        let mut unknown = Counters::from_cells(zeros(self.atom_nodes.len(), work, temporary)?);
        for (atom, nodes) in self.atom_nodes.iter().enumerate() {
            work.tick()?;
            for &node in nodes {
                work.tick()?;
                let count = self.parents[node]
                    .len()
                    .checked_add(self.thresholds.parent_count(node))
                    .and_then(|count| count.checked_add(self.extrema.parent_count(node)))
                    .ok_or(Stop::InvalidProgram)?;
                unknown.add(atom, count);
            }
        }
        let words =
            Masks::word_count(self.parents.len(), self.atom_nodes.len(), self.chains.len())?;
        let masks = Masks::from_storage(
            self.parents.len(),
            self.atom_nodes.len(),
            self.chains.len(),
            zeros(words, work, temporary)?,
        )?;
        let neutral_operands = Counters::from_cells(zeros(self.chains.len(), work, temporary)?);
        let thresholds = self.thresholds.try_knowledge(work, temporary)?;
        // The three reset flags and the fresh producer progress state.
        work.bounded(4, || {
            (
                Known {
                    masks,
                    neutral_operands,
                    unknown,
                    thresholds,
                    seeded: false,
                    founded_closed: false,
                    shortened: false,
                    support_progress: support::Progress::default(),
                },
                4,
            )
        })
    }

    fn minimized_probe<W: Count, Q: Quota + ?Sized>(
        &self,
        subject: Context<'_, AnswerSetsSought>,
        region: &mut PartialInterpretation,
        known: &mut Known<W>,
        scratch: &mut NarrowingScratch,
        work: &mut Meter<'_, Q>,
        temporary: &mut Temporary,
    ) -> Result<bool, Failure<Q::Error>> {
        scratch.common.prepare(subject.theory().atom_count());
        scratch.common.founded.end_local();
        if subject.producers().is_some() && subject.frozen().is_none() {
            scratch.common.founded.forget_foreign(subject.theory());
            scratch
                .common
                .founded
                .begin_local(subject.theory(), known.founded_closed, work)?;
        }
        scratch.common.matching = subject.learning().is_some();
        if let Some(owner) = subject.learning() {
            scratch.learning.current().prepare(owner);
            scratch.learning.current().begin_narrowing();
            scratch.common.match_dirty = true;
            scratch.learning.decided.clear();
        }
        let mut closure = NarrowingState {
            known: known.borrow(),
            lists: &mut scratch.common,
            learning: &mut scratch.learning,
            hooks: hooks::Observed(temporary),
        };
        let mut unused = NarrowingStatistics::default();
        Ok(closure.close(subject, self, region, work, &mut unused)? == Step::Contradiction)
    }
}

fn collect<Q: Quota + ?Sized>(
    region: &PartialInterpretation,
    work: &mut Meter<'_, Q>,
    temporary: &mut Temporary,
) -> Result<Vec<Literal>, Failure<Q::Error>> {
    let (held, cut) = region.decision_words();
    let mut length = 0usize;
    for (&held, &cut) in held.iter().zip(cut) {
        work.tick()?;
        length = length
            .checked_add((held | cut).count_ones() as usize)
            .ok_or(Stop::Allocation)?;
    }
    work.tick()?;
    let mut decided = Vec::new();
    temporary.observe(size_of::<Vec<Literal>>() as u128)?;
    decided
        .try_reserve_exact(length)
        .map_err(|_| Stop::Allocation)?;
    temporary.own(
        size_of::<Vec<Literal>>() as u128
            + decided.capacity() as u128 * size_of::<Literal>() as u128,
    )?;
    for (word, (&held, &cut)) in held.iter().zip(cut).enumerate() {
        work.tick()?;
        for offset in Words::<u64>::bits(held | cut) {
            work.tick()?;
            decided.push((word * 64 + offset, held & (1u64 << offset) != 0));
        }
    }
    Ok(decided)
}

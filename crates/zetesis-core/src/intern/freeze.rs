//! One freeze preparation and value traversal, with two publication owners.

mod execution;
mod publication;

use super::control::{self, Control, ControlledFailure, Kind, MeterControl, Ordinary};
use super::storage::Scratch;
use super::{
    ContentInterner, ContentOrder, Generation, Id, Open, OpenGeneration, Pending, Refusal, Work,
};
use execution::{Execution, Serial};
use publication::{Rows, Tables};
use std::sync::PoisonError;
use zetesis_algebra::{CancellationPoll, Failure, Meter, Quota, threads::Pool};

impl<O: ContentOrder> ContentInterner<O> {
    /// End the generation using the existing uncontrolled work tally and direct
    /// publication. Content order and counted comparison geometry are shared
    /// with the controlled operations. No source callback is invoked.
    /// # Errors
    /// Typed native failure restores the open coordinates; grown capacity stays
    /// owned. Finite receipt arithmetic is checked before further operations.
    /// # Panics
    /// A supplied comparator or callback may panic. An unwinding bounded
    /// operation supplies no reusable receipt: do not reuse or refund its
    /// meter, or reuse the interner, after catching such an unwind.
    pub fn freeze(&mut self, pool: Option<&Pool>, work: &mut Work) -> Result<Generation, Refusal> {
        control::ordinary(self.freeze_using(pool, &mut Ordinary, work))
    }

    /// Freeze serially with nonrefundable admission before each counted native
    /// operation and independent uncharged control polls. Typed failure keeps
    /// prior frozen membership and all open coordinates retryable. Replacement
    /// tables overlap their old owners until the final fixed-size commit.
    /// # Errors
    /// Returns native failures or the exact admission/control error. A reused
    /// interner counts one extra write per old table identity copied for rollback.
    /// The caller must bound its comparator and allocation primitives themselves.
    /// # Panics
    /// A supplied comparator or callback may panic. An unwinding bounded
    /// operation supplies no reusable receipt: do not reuse or refund its
    /// meter, or reuse the interner, after catching such an unwind.
    pub fn freeze_controlled<C: Control + ?Sized>(
        &mut self,
        control: &mut C,
        work: &mut Work,
    ) -> Result<Generation, ControlledFailure<C::Error>> {
        self.freeze_using(None, &mut Serial(control), work)
    }

    /// Freeze with the counted pool and an algebraic reservation for each fixed
    /// comparison pass. Completed comparisons settle on success and failure;
    /// unused grants remain in `meter` for its owner to reuse or refund.
    /// Copies poll at least every 256 elements without new logical charges.
    /// Source-independent successful work is identical at every pool size.
    /// # Errors
    /// A conservative comparison reservation can refuse where actual work would
    /// fit. Other operations admit one unit immediately before execution.
    /// Publication is serial, so nonrefundable prefixes retain source order.
    /// # Panics
    /// A supplied comparator or callback may panic. An unwinding bounded
    /// operation supplies no reusable receipt: do not reuse or refund its
    /// meter, or reuse the interner, after catching such an unwind.
    pub fn freeze_metered<Q: Quota + ?Sized>(
        &mut self,
        pool: Option<&Pool>,
        cancellation: Option<CancellationPoll<'_>>,
        meter: &mut Meter<'_, Q>,
        work: &mut Work,
    ) -> Result<Generation, ControlledFailure<Failure<Q::Error>>> {
        self.freeze_using(
            pool,
            &mut MeterControl {
                meter,
                cancellation,
            },
            work,
        )
    }

    fn freeze_using<C: Execution>(
        &mut self,
        pool: Option<&Pool>,
        control: &mut C,
        work: &mut Work,
    ) -> Result<Generation, ControlledFailure<C::Error>> {
        control.poll().map_err(ControlledFailure::Control)?;
        control::room(work, 0)?;
        let storage = self.storage.clone();
        let mut open = OpenGeneration {
            scratch: Scratch::new(&storage, self.shards.len())?,
            storage: &storage,
        };
        for shard in &mut self.shards {
            open.scratch.values.push(std::mem::take(
                shard.open.get_mut().unwrap_or_else(PoisonError::into_inner),
            ));
        }
        let result = self.freeze_open(&open.scratch.values, pool, control, work);
        if result.is_err() {
            for (shard, open) in self.shards.iter_mut().zip(open.scratch.values.drain(..)) {
                *shard.open.get_mut().unwrap_or_else(PoisonError::into_inner) = open;
            }
        }
        result
    }

    fn freeze_open<C: Execution>(
        &mut self,
        open: &[Open],
        pool: Option<&Pool>,
        control: &mut C,
        work: &mut Work,
    ) -> Result<Generation, ControlledFailure<C::Error>> {
        let count = open
            .iter()
            .try_fold(0usize, |n, shard| n.checked_add(shard.arena.len()))
            .ok_or(Refusal::Exhausted)?;
        let base = self.arena.len();
        let end = base.checked_add(count).ok_or(Refusal::Exhausted)?;
        u32::try_from(end).map_err(|_| Refusal::Exhausted)?;
        let storage = self.storage.clone();
        let mut generation = Generation::new(base, storage.clone())?;
        if count == 0 {
            return Ok(generation);
        }
        let mut entries = Scratch::new(&storage, count)?;
        collect(open, &mut entries.values, control, work)?;
        self.order_entries(&mut entries.values, open, pool, control, work)?;
        self.prepare_publication(open, &mut generation, control)?;
        let mut tables = Tables::prepare(self, open, C::STAGED, control, &storage)?;
        let old_words = self.arena.words.len();
        let result = publication::write(
            self,
            Rows {
                open,
                entries: &entries.values,
                generation: &mut generation,
            },
            &mut tables,
            pool,
            control,
            work,
        );
        if result.is_err() {
            self.arena.words.truncate(old_words);
            self.arena.starts.truncate(base);
        }
        result?;
        tables.commit(&mut self.shards);
        self.generations
            .push(u32::try_from(end).expect("checked identity space"));
        Ok(generation)
    }

    fn order_entries<C: Execution>(
        &self,
        entries: &mut [Pending],
        open: &[Open],
        pool: Option<&Pool>,
        control: &mut C,
        work: &mut Work,
    ) -> Result<(), ControlledFailure<C::Error>> {
        control.prepare_sort(entries.len(), work)?;
        let mut scratch = Scratch::new(&self.storage, entries.len())?;
        control::extend(&mut scratch.values, entries, control)
            .map_err(ControlledFailure::Control)?;
        let frozen = self.frozen();
        let content = |entry: &Pending| open[entry.shard as usize].arena.get(entry.local as usize);
        let compare = |left: &Pending, right: &Pending| {
            self.order.compare(frozen, content(left), content(right))
        };
        let canonical = |left: &Pending, right: &Pending| {
            open[left.shard as usize].hashes[left.local as usize]
                .cmp(&open[right.shard as usize].hashes[right.local as usize])
                .then_with(|| compare(left, right))
        };
        control.sort(entries, &mut scratch.values, pool, canonical, false, work)?;
        control.sort(entries, &mut scratch.values, pool, compare, true, work)
    }

    fn prepare_publication<C: Control + ?Sized>(
        &mut self,
        open: &[Open],
        generation: &mut Generation,
        control: &mut C,
    ) -> Result<(), ControlledFailure<C::Error>> {
        self.storage
            .reserve(&mut generation.remap, open.len(), true)?;
        for shard in open {
            control.poll().map_err(ControlledFailure::Control)?;
            generation.remap.push(Vec::new());
            let row = generation.remap.last_mut().expect("new remap lane");
            self.storage.reserve(row, shard.arena.len(), true)?;
            while row.len() < shard.arena.len() {
                control.poll().map_err(ControlledFailure::Control)?;
                row.resize((row.len() + control::COPY).min(shard.arena.len()), Id(0));
            }
        }
        let words = open
            .iter()
            .try_fold(0usize, |n, shard| n.checked_add(shard.arena.words.len()))
            .ok_or(Refusal::Exhausted)?;
        let end = self
            .arena
            .words
            .len()
            .checked_add(words)
            .ok_or(Refusal::Exhausted)?;
        u32::try_from(end).map_err(|_| Refusal::Exhausted)?;
        let count = generation.remap.iter().map(Vec::len).sum();
        self.storage.reserve(&mut self.arena.words, words, true)?;
        self.storage.reserve(&mut self.arena.starts, count, true)?;
        self.storage.reserve(&mut self.generations, 1, false)?;
        Ok(())
    }
}

fn collect<C: Control + ?Sized>(
    open: &[Open],
    entries: &mut Vec<Pending>,
    control: &mut C,
    work: &mut Work,
) -> Result<(), ControlledFailure<C::Error>> {
    for (shard, open) in open.iter().enumerate() {
        for local in 0..open.arena.len() {
            control::step(control, work, Kind::Write)?;
            entries.push(Pending {
                shard: u32::try_from(shard).expect("shard index"),
                local: u32::try_from(local).expect("checked open arena"),
            });
        }
    }
    Ok(())
}

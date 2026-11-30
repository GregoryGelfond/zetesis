//! Direct and staged owners around the same arena/remap/table publication.

use super::super::control::{self, Control, ControlledFailure, Kind, Ordinary};
use super::super::storage::Scratch;
use super::super::{
    Arena, ContentInterner, ContentOrder, Generation, Id, Open, Pending, Refusal, Shard, Storage,
    Work, hash_of, table_bytes,
};
use super::execution::Execution;
use hashbrown::HashTable;
use zetesis_algebra::threads::Pool;

pub(super) struct Tables<'a> {
    staged: Option<Scratch<'a, HashTable<u32>>>,
    storage: &'a Storage,
}

impl<'a> Tables<'a> {
    pub(super) fn prepare<O: ContentOrder, C: Control + ?Sized>(
        interner: &mut ContentInterner<O>,
        open: &[Open],
        staged: bool,
        control: &mut C,
        storage: &'a Storage,
    ) -> Result<Self, ControlledFailure<C::Error>> {
        let mut owner = Self {
            staged: None,
            storage,
        };
        if staged {
            owner.staged = Some(Scratch::new(storage, open.len())?);
            let tables = &mut owner.staged.as_mut().expect("staged owner").values;
            for (shard, open) in interner.shards.iter().zip(open) {
                control.poll().map_err(ControlledFailure::Control)?;
                tables.push(HashTable::new());
                let count = shard
                    .frozen
                    .len()
                    .checked_add(open.arena.len())
                    .ok_or(Refusal::Exhausted)?;
                storage.table(tables.last_mut().expect("new table"), count, |_| {
                    unreachable!("empty table")
                })?;
            }
        } else {
            let arena = &interner.arena;
            for (shard, open) in interner.shards.iter_mut().zip(open) {
                storage.table(&mut shard.frozen, open.arena.len(), |&id| {
                    hash_of(arena.get(id as usize))
                })?;
            }
        }
        Ok(owner)
    }

    pub(super) fn commit(&mut self, shards: &mut [Shard]) {
        if let Some(tables) = &mut self.staged {
            for (shard, table) in shards.iter_mut().zip(&mut tables.values) {
                std::mem::swap(&mut shard.frozen, table);
            }
        }
    }
}

impl Drop for Tables<'_> {
    fn drop(&mut self) {
        if let Some(tables) = &self.staged {
            for table in &tables.values {
                self.storage.release(table_bytes(table));
            }
        }
    }
}

pub(super) struct Rows<'a> {
    pub(super) open: &'a [Open],
    pub(super) entries: &'a [Pending],
    pub(super) generation: &'a mut Generation,
}

pub(super) fn write<O: ContentOrder, C: Execution>(
    interner: &mut ContentInterner<O>,
    rows: Rows<'_>,
    tables: &mut Tables<'_>,
    pool: Option<&Pool>,
    control: &mut C,
    work: &mut Work,
) -> Result<(), ControlledFailure<C::Error>> {
    let Rows {
        open,
        entries,
        generation,
    } = rows;
    // In the ordinary direct owner no fallible arithmetic/control boundary may
    // remain after frozen table mutation starts. Check the complete tariff now.
    let maximum = (entries.len() as u64)
        .checked_mul(2)
        .and_then(|n| {
            n.checked_add(if C::STAGED {
                interner.arena.len() as u64
            } else {
                0
            })
        })
        .ok_or(Refusal::Exhausted)?;
    control::room(work, maximum)?;
    append(
        &mut interner.arena,
        open,
        entries,
        generation,
        control,
        work,
    )?;
    if let Some(tables) = &mut tables.staged {
        for (at, table) in tables.values.iter_mut().enumerate() {
            copy_old(
                table,
                &interner.shards[at].frozen,
                &interner.arena,
                control,
                work,
            )?;
            fill_new(
                table,
                &open[at],
                &generation.remap[at],
                &interner.arena,
                control,
                work,
            )?;
        }
        control.poll().map_err(ControlledFailure::Control)?;
    } else {
        let arena = &interner.arena;
        let update = |(shard, (open, remap)): (&mut Shard, (&Open, &Vec<Id>))| {
            let mut tally = Work::default();
            let result = fill_new(
                &mut shard.frozen,
                open,
                remap,
                arena,
                &mut Ordinary,
                &mut tally,
            );
            control::ordinary(result).expect("reserved direct publication");
        };
        let pairs = interner
            .shards
            .iter_mut()
            .zip(open.iter().zip(&generation.remap));
        match pool {
            Some(pool) => pool.scope(|scope| {
                let update = &update;
                for pair in pairs {
                    scope.spawn(move |_| update(pair));
                }
            }),
            None => pairs.for_each(update),
        }
        work.written += entries.len() as u64;
    }
    Ok(())
}

fn append<C: Control + ?Sized>(
    arena: &mut Arena,
    open: &[Open],
    entries: &[Pending],
    generation: &mut Generation,
    control: &mut C,
    work: &mut Work,
) -> Result<(), ControlledFailure<C::Error>> {
    for (offset, entry) in entries.iter().enumerate() {
        let id = Id(u32::try_from(generation.base + offset).expect("checked identity space"));
        let content = open[entry.shard as usize].arena.get(entry.local as usize);
        control::step(control, work, Kind::Write)?;
        // This admitted identity operation starts with its arena offset write.
        // A later copy stop retains that performed unit, without publication.
        arena
            .starts
            .push(u32::try_from(arena.words.len()).expect("reserved word space"));
        control::extend(&mut arena.words, content, control).map_err(ControlledFailure::Control)?;
        generation.remap[entry.shard as usize][entry.local as usize] = id;
    }
    Ok(())
}

fn copy_old<C: Control + ?Sized>(
    table: &mut HashTable<u32>,
    old: &HashTable<u32>,
    arena: &Arena,
    control: &mut C,
    work: &mut Work,
) -> Result<(), ControlledFailure<C::Error>> {
    for &id in old {
        let content = arena.get(id as usize);
        let mut hash = crate::mix_word(0, content.len() as u64);
        for (at, &word) in content.iter().enumerate() {
            if at % control::COPY == 0 {
                control.poll().map_err(ControlledFailure::Control)?;
            }
            hash = crate::mix_word(hash, u64::from(word));
        }
        control::step(control, work, Kind::Write)?;
        table.insert_unique(hash, id, |_| unreachable!("reserved staged table"));
    }
    Ok(())
}

fn fill_new<C: Control + ?Sized>(
    table: &mut HashTable<u32>,
    open: &Open,
    remap: &[Id],
    arena: &Arena,
    control: &mut C,
    work: &mut Work,
) -> Result<(), ControlledFailure<C::Error>> {
    for (local, id) in remap.iter().enumerate() {
        control::step(control, work, Kind::Write)?;
        table.insert_unique(open.hashes[local], id.0, |&id| {
            hash_of(arena.get(id as usize))
        });
    }
    Ok(())
}

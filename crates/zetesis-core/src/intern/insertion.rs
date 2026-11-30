//! One insertion traversal, with ordinary or fallible operation admission.

use super::control::{self, Control, ControlledFailure, Kind, Ordinary};
use super::{Arena, ContentInterner, ContentOrder, Handle, Id, Open, Pending, Refusal, Work};
use hashbrown::HashTable;
use std::sync::PoisonError;

impl<O: ContentOrder> ContentInterner<O> {
    /// Intern content under the ordinary unrestricted work boundary.
    /// # Errors
    /// Returns a typed native identity, allocation, storage or receipt failure.
    /// # Panics
    /// A callback may panic; unwinding supplies no retry or receipt guarantee.
    pub fn intern(&self, content: &[u32], work: &mut Work) -> Result<Handle, Refusal> {
        control::ordinary(self.intern_controlled(content, &mut Ordinary, work))
    }

    /// Intern with nonrefundable admission before hashing, probing, comparing
    /// and writing. Typed failure preserves content membership and existing
    /// provisional handles; successful capacity growth remains owned.
    /// # Errors
    /// Returns a native refusal or the unchanged caller error. A comparison
    /// admitted before a mid-comparison control stop retains its started unit.
    /// Container growth/lookup internals and allocator calls remain bounded
    /// library operations, not forcibly preemptible instructions.
    /// # Panics
    /// A callback may panic; unwinding supplies no retry or receipt guarantee.
    pub fn intern_controlled<C: Control + ?Sized>(
        &self,
        content: &[u32],
        control: &mut C,
        work: &mut Work,
    ) -> Result<Handle, ControlledFailure<C::Error>> {
        control.poll().map_err(ControlledFailure::Control)?;
        let hash = hash(content, control, work)?;
        let shard = Self::shard(hash);
        if let Some(id) = find(
            &self.shards[shard].frozen,
            &self.arena,
            content,
            hash,
            control,
            work,
        )? {
            return Ok(Handle::Final(Id(id)));
        }
        let mut open = self.shards[shard]
            .open
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let Open {
            arena,
            table,
            hashes,
        } = &mut *open;
        let shard = u32::try_from(shard).expect("shard count fits u32");
        if let Some(local) = find(table, arena, content, hash, control, work)? {
            return Ok(Handle::Pending(Pending { shard, local }));
        }
        let local = u32::try_from(arena.len()).map_err(|_| Refusal::Exhausted)?;
        let start = arena.words.len();
        u32::try_from(start.checked_add(content.len()).ok_or(Refusal::Exhausted)?)
            .map_err(|_| Refusal::Exhausted)?;
        self.storage.reserve(hashes, 1, false)?;
        self.storage
            .table(table, 1, |&local| hashes[local as usize])?;
        self.storage.reserve(&mut arena.starts, 1, false)?;
        self.storage
            .reserve(&mut arena.words, content.len(), false)?;
        let result = write(arena, content, control, work);
        if let Err(error) = result {
            arena.starts.truncate(local as usize);
            arena.words.truncate(start);
            return Err(error);
        }
        // No callback/allocation remains between membership writes.
        hashes.push(hash);
        table.insert_unique(hash, local, |&local| hashes[local as usize]);
        Ok(Handle::Pending(Pending { shard, local }))
    }
}

fn hash<C: Control + ?Sized>(
    content: &[u32],
    control: &mut C,
    work: &mut Work,
) -> Result<u64, ControlledFailure<C::Error>> {
    control::step(control, work, Kind::Hash)?;
    let mut hash = crate::mix_word(0, content.len() as u64);
    for (at, &word) in content.iter().enumerate() {
        if at % control::COPY == 0 {
            control.poll().map_err(ControlledFailure::Control)?;
        }
        control::step(control, work, Kind::Hash)?;
        hash = crate::mix_word(hash, u64::from(word));
    }
    Ok(hash)
}

fn find<C: Control + ?Sized>(
    table: &HashTable<u32>,
    arena: &Arena,
    content: &[u32],
    hash: u64,
    control: &mut C,
    work: &mut Work,
) -> Result<Option<u32>, ControlledFailure<C::Error>> {
    control::step(control, work, Kind::Probe)?;
    let mut failure = None;
    let found = table
        .find(hash, |&id| {
            if failure.is_some() {
                return false;
            }
            let compared = (|| {
                control::step(control, work, Kind::Compare)?;
                equal(arena.get(id as usize), content, control).map_err(ControlledFailure::Control)
            })();
            match compared {
                Ok(equal) => equal,
                Err(error) => {
                    failure = Some(error);
                    false
                }
            }
        })
        .copied();
    failure.map_or(Ok(found), Err)
}

fn equal<C: Control + ?Sized>(
    left: &[u32],
    right: &[u32],
    control: &mut C,
) -> Result<bool, C::Error> {
    if left.len() != right.len() {
        return Ok(false);
    }
    for (left, right) in left.chunks(control::COPY).zip(right.chunks(control::COPY)) {
        control.poll()?;
        if left != right {
            return Ok(false);
        }
    }
    Ok(true)
}

fn write<C: Control + ?Sized>(
    arena: &mut Arena,
    content: &[u32],
    control: &mut C,
    work: &mut Work,
) -> Result<(), ControlledFailure<C::Error>> {
    control::step(control, work, Kind::Write)?;
    arena
        .starts
        .push(u32::try_from(arena.words.len()).expect("checked word space"));
    for (at, &word) in content.iter().enumerate() {
        if at % control::COPY == 0 {
            control.poll().map_err(ControlledFailure::Control)?;
        }
        control::step(control, work, Kind::Write)?;
        arena.words.push(word);
    }
    Ok(())
}

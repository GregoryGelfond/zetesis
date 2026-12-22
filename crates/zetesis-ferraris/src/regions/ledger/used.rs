//! One optional Used capture attempt and its work allowance.
//!
//! The allowance counts visits: reads or writes the caller's Meter admits.
//! Every attempt receives the whole `conflict_work` when it begins. Each visit
//! of the attempt (both resets, both replays, the reason log, the core and its
//! retention) is charged once to that allowance and once to the caller's
//! Meter; a visit the spent allowance refuses declines the attempt, and what
//! the attempt leaves unspent ends with it. The tier is charged the attempt,
//! never its visits, so no attempt spends what a later attempt receives.
//!
//! The caller first resets/replays the original classical closure WITHOUT a
//! log, and only its contradiction permits `allocate`. The logged replay uses
//! the same token after a second reset. `finish_used_capture` must run on every
//! result; no token path refunds the caller's Meter or creates another ledger.

use zetesis_algebra::{Failure, MeterBytes, Quota, Stop, words::Words};

use super::{Compared, ConflictCore, Entry, Ledger, Literals, Retained, Source, row::Row};
use crate::PartialInterpretation;
use crate::regions::counters::Initialized;
use crate::regions::reason_hooks::{Probe, Scope};
use crate::regions::reasons::{Decline, Event, PackedReasons, Refusal, Unexplained};
use crate::regions::{ConflictLearningStatistics, Meter, Theory, flag_words};

#[cfg(test)]
mod tests;

/// Linear event receipt. Its fields are private capabilities of the closure
/// module, never a public source of certified assumptions or ledger rows.
#[must_use]
pub(in crate::regions) struct UsedCapture {
    /// The visits this attempt may still spend.
    pub(in crate::regions) remaining: u64,
    pub(in crate::regions) peak: u128,
    pub(in crate::regions) byte_limit: u128,
    pub(in crate::regions) width: usize,
    /// First-touch tags of the replay's neutral counts, live from admission
    /// before the first reset until the logged closure ends.
    pub(in crate::regions) initialized: Initialized,
    original: Theory,
    baseline: u128,
}

impl UsedCapture {
    pub(in crate::regions) fn event<'a, 'q, Q: Quota + ?Sized>(
        &'a mut self,
        work: &'a mut Meter<'q, Q>,
    ) -> Event<'a, 'q, Q> {
        Event::new(work, &mut self.remaining, self.byte_limit, &mut self.peak)
    }

    /// A replay's hooks: this event's allowance and its first-touch tags.
    pub(in crate::regions) fn probe(&mut self) -> Probe<'_> {
        Probe {
            scope: Scope {
                remaining: &mut self.remaining,
                byte_limit: self.byte_limit,
                peak: &mut self.peak,
            },
            initialized: &mut self.initialized,
        }
    }

    /// Admit one first-touch tag per chain beside this token, before the
    /// first reset fills them: one reservation visit for a nonempty buffer.
    /// The token header, which embeds the tags' own header, is observed with
    /// the requested payload; actual capacity joins the peak before refusal.
    pub(in crate::regions) fn admit_initialized<Q: Quota + ?Sized>(
        &mut self,
        chains: usize,
        work: &mut Meter<'_, Q>,
    ) -> Result<(), Refusal<Q::Error>> {
        let mut bytes = MeterBytes::new();
        bytes.observe(size_of::<Self>() as u128, self.byte_limit, &mut self.peak)?;
        let words = flag_words(chains);
        if words != 0 {
            let words = self.event(work).reserve::<u64>(&mut bytes, words)?;
            self.initialized = Initialized::new(words);
        }
        Ok(())
    }

    /// No reader of the tags follows the logged closure. Dropping their
    /// payload lowers live ownership before core extraction and publication;
    /// the peak already observed is kept.
    pub(in crate::regions) fn release_initialized(&mut self) {
        self.initialized = Initialized::default();
    }

    /// Only the successful unlogged contradiction branch may call this.
    /// Transfer buffers precede the arena, so actual transfer capacity cannot
    /// be consumed speculatively by the log. All allocations are event-local.
    /// The live first-touch tags are a simultaneous owner of the event's
    /// bytes and are subtracted before the log is offered the remainder.
    pub(in crate::regions) fn allocate<Q: Quota + ?Sized>(
        &mut self,
        facts: usize,
        work: &mut Meter<'_, Q>,
    ) -> Result<UsedWorkspace, Refusal<Q::Error>> {
        let mut bytes = MeterBytes::new();
        // The token and transfer headers and the live tag payload.
        let held = size_of::<Self>() as u128
            + size_of::<Literals>() as u128
            + self.initialized.allocated_bytes();
        bytes.observe(held, self.byte_limit, &mut self.peak)?;
        let width = self.width;
        let (conditions, outputs) = {
            let mut event = self.event(work);
            (
                event.reserve(&mut bytes, width)?,
                event.reserve(&mut bytes, 1)?,
            )
        };
        let literals = Literals {
            conditions,
            outputs,
        };
        let transfer = held + literals.retained_bytes();
        let log_limit = self
            .byte_limit
            .checked_sub(transfer)
            .ok_or(Refusal::Declined(Decline::Bytes))?;
        let mut log_peak = 0;
        let result = PackedReasons::new(
            facts,
            width,
            &mut Event::new(work, &mut self.remaining, log_limit, &mut log_peak),
        );
        self.peak = self.peak.max(transfer + log_peak);
        let log = result?;
        self.peak = self.peak.max(transfer + log.retained_bytes());
        Ok(UsedWorkspace { log, literals })
    }
}

/// Reason storage and the exact bounded output transfer coexist during replay.
/// Consuming this workspace drops the log before ledger comparison/allocation.
pub(in crate::regions) struct UsedWorkspace {
    pub(in crate::regions) log: PackedReasons,
    literals: Literals,
}

impl UsedWorkspace {
    /// Validate that every complete-cone literal is a signed original-region
    /// input. A hook cannot smuggle a derived decision into the retained row.
    pub(in crate::regions) fn core<Q: Quota + ?Sized>(
        mut self,
        contradiction: usize,
        region: &PartialInterpretation,
        capture: &mut UsedCapture,
        work: &mut Meter<'_, Q>,
    ) -> Result<Literals, Refusal<Q::Error>> {
        let width = capture.width;
        let mut event = capture.event(work);
        let cone = self.log.cone(contradiction, &mut event)?;
        if cone.is_empty() {
            return Err(Refusal::Declined(Decline::Unconditional));
        }
        if cone.len() > width {
            return Err(Refusal::Unexplained(Unexplained::Width));
        }
        let (held, cut) = region.decision_words();
        let mut previous = None;
        for &literal in cone {
            event.visit()?;
            let atom = usize::try_from(literal / 2).map_err(|_| Stop::StorageLimit)?;
            let value = literal & 1 != 0;
            if previous.is_some_and(|prior| prior >= atom) {
                return Err(Stop::InvalidProgram.into());
            }
            previous = Some(atom);
            event.visit()?;
            let decisions = if value { held } else { cut };
            if decisions
                .get(atom / 64)
                .is_none_or(|bits| bits & (1_u64 << (atom % 64)) == 0)
            {
                return Err(Refusal::Declined(Decline::NotInput));
            }
            // Capacity was admitted together with the log; this never grows.
            event.visit()?;
            if self.literals.conditions.len() == self.literals.conditions.capacity() {
                return Err(Refusal::Declined(Decline::Capacity));
            }
            self.literals.conditions.push((atom, value));
        }
        event.visit()?;
        let (atom, value) = self.literals.conditions.pop().ok_or(Stop::InvalidProgram)?;
        event.visit()?;
        if self.literals.outputs.capacity() == 0 {
            return Err(Refusal::Declined(Decline::Capacity));
        }
        self.literals.outputs.push((atom, !value));
        Ok(self.literals)
    }
}

impl Ledger {
    /// Begin only for the exact original Theory's theory-class ledger. Bound,
    /// frozen, Off, zero-byte and exhausted routes do not consume an attempt.
    pub(in crate::regions) fn begin_used_capture(
        &mut self,
        original: &Theory,
        counts: &mut ConflictLearningStatistics,
    ) -> Result<Option<UsedCapture>, Stop> {
        let limits = self.limits();
        if limits.conflict_core != ConflictCore::Used
            || !self.can_capture_conflict()
            || !self
                .owner
                .as_ref()
                .is_some_and(|owner| owner.owns(original))
        {
            return Ok(None);
        }
        let width = limits
            .conflict_conditions
            .checked_add(1)
            .ok_or(Stop::StorageLimit)?;
        self.conflict_attempts += 1;
        counts.attempts += 1;
        Ok(Some(UsedCapture {
            remaining: self.conflict_allowance(),
            peak: 0,
            byte_limit: u128::from(limits.conflict_event_bytes),
            width,
            initialized: Initialized::default(),
            original: original.clone(),
            baseline: self.retained_bytes(),
        }))
    }

    /// Settle the complete attempted prefix before exposing a typed global
    /// error. Optional decline never overturns the original refutation. Used
    /// does not increment `shrunk`, whose contract is literal minimization.
    pub(in crate::regions) fn finish_used_capture<Q: Quota + ?Sized>(
        &mut self,
        mut capture: UsedCapture,
        replay: Result<Option<Literals>, Refusal<Q::Error>>,
        work: &mut Meter<'_, Q>,
        counts: &mut ConflictLearningStatistics,
    ) -> Result<(), Failure<Q::Error>> {
        let result = (|| {
            if !self
                .owner
                .as_ref()
                .is_some_and(|owner| owner.owns(&capture.original))
            {
                return Err(Stop::InvalidProgram.into());
            }
            match replay? {
                Some(literals) => self.retain_used(literals, &mut capture, work),
                None => Ok(Retained::Declined),
            }
        })();
        self.peak_bytes = self
            .peak_bytes
            .max(capture.baseline + capture.peak)
            .max(self.retained_bytes());
        match result {
            Ok(Retained::Added(_)) => counts.certified += 1,
            Ok(Retained::Subsumed(_) | Retained::Declined)
            | Err(Refusal::Declined(_) | Refusal::Unexplained(_)) => {
                counts.declined += 1;
            }
            Err(Refusal::Global(failure)) => return Err(failure),
        }
        Ok(())
    }

    /// Same authoritative rows, canonical comparisons and packing as every
    /// other source. Used's single negated output never requires output-union
    /// allocation: union cardinality1 is already present; cardinality>1 fails
    /// the existing limit of one output. Additional temporary ownership is
    /// admitted before allocation, and publication starts only after all work.
    fn retain_used<Q: Quota + ?Sized>(
        &mut self,
        mut literals: Literals,
        capture: &mut UsedCapture,
        work: &mut Meter<'_, Q>,
    ) -> Result<Retained, Refusal<Q::Error>> {
        if literals.outputs.len() != 1 || literals.conditions.len() >= capture.width {
            return Err(Stop::InvalidProgram.into());
        }
        let mut bytes = MeterBytes::new();
        let headers = size_of::<UsedCapture>() as u128
            + size_of::<Literals>() as u128
            + size_of::<Words<u64>>() as u128
            + size_of::<Entry>() as u128
            + size_of::<Vec<Entry>>() as u128;
        bytes.observe(
            headers + literals.retained_bytes(),
            capture.byte_limit,
            &mut capture.peak,
        )?;
        let replaced = match self.compare_used(&mut literals, &mut bytes, capture, work)? {
            Compared::Replaces(replaced) => replaced,
            Compared::Subsumed(position) => return Ok(Retained::Subsumed(position)),
            Compared::Declined => return Ok(Retained::Declined),
        };
        let rows = self.rows.len();
        let mut first = None;
        for (index, &word) in replaced.iter().enumerate() {
            capture.event(work).visit()?;
            if first.is_none() && word != 0 {
                first = Some(index * 64 + word.trailing_zeros() as usize);
            }
        }
        let victim = if first.is_none() && rows >= self.limits().tier_rows {
            let protected = self.founded <= self.limits().founded_floor;
            let mut victim = None;
            for (position, entry) in self.rows.iter().enumerate() {
                capture.event(work).visit()?;
                if !protected || entry.source != Source::Founded {
                    let key = (entry.hits, entry.born);
                    if victim.is_none_or(|(_, old)| key < old) {
                        victim = Some((position, key));
                    }
                }
            }
            let Some((victim, _)) = victim else {
                return Ok(Retained::Declined);
            };
            Some(victim)
        } else {
            None
        };
        let row = Row::prepare_used(literals, &mut bytes, capture, work)?;
        // Scalar witness headers/buffers no longer coexist with the prepared
        // row. Observe the actual owners still live before admitting growth.
        bytes.observe(
            size_of::<UsedCapture>() as u128
                + size_of::<Entry>() as u128
                + size_of::<Words<u64>>() as u128
                + size_of::<Vec<Entry>>() as u128
                + row.retained_bytes()
                + replaced.capacity() as u128 * size_of::<u64>() as u128,
            capture.byte_limit,
            &mut capture.peak,
        )?;
        self.publish_used(row, &replaced, (first, victim), &mut bytes, capture, work)
    }

    fn compare_used<Q: Quota + ?Sized>(
        &self,
        literals: &mut Literals,
        bytes: &mut MeterBytes,
        capture: &mut UsedCapture,
        work: &mut Meter<'_, Q>,
    ) -> Result<Compared, Refusal<Q::Error>> {
        let rows = self.rows.len();
        let mut replaced = {
            let mut event = capture.event(work);
            let replaced = event.reserve::<u64>(bytes, rows.div_ceil(64))?;
            let mut replaced = Words::new(replaced);
            for _ in 0..rows.div_ceil(64) {
                event.visit()?;
                replaced.storage_mut().push(0);
            }
            replaced
        };
        for (position, entry) in self.rows.iter().enumerate() {
            capture.event(work).visit()?;
            let row = &entry.row;
            let subsumed = row
                .subsumes(literals, &mut capture.remaining, work)?
                .ok_or(Refusal::Declined(Decline::Work))?;
            if subsumed {
                return Ok(Compared::Subsumed(position));
            }
            if row
                .union_outputs(literals, 1, &mut capture.remaining, work, &mut capture.peak)?
                .ok_or(Refusal::Declined(Decline::Work))?
            {
                capture.event(work).visit()?;
                replaced.insert(position);
            }
        }
        for (position, entry) in self.rows.iter().enumerate() {
            capture.event(work).visit()?;
            if !replaced.contains(position)
                && entry
                    .row
                    .subsumed_by(literals, &mut capture.remaining, work)?
                    .ok_or(Refusal::Declined(Decline::Work))?
            {
                capture.event(work).visit()?;
                replaced.insert(position);
            }
        }
        Ok(Compared::Replaces(replaced))
    }

    fn publish_used<Q: Quota + ?Sized>(
        &mut self,
        row: Row,
        replaced: &Words<u64>,
        placement: (Option<usize>, Option<usize>),
        bytes: &mut MeterBytes,
        capture: &mut UsedCapture,
        work: &mut Meter<'_, Q>,
    ) -> Result<Retained, Refusal<Q::Error>> {
        let (first, victim) = placement;
        let rows = self.rows.len();
        // Allocate a separate replacement owner, never grow the retained Vec
        // before the event succeeds. Its observed capacity is part of the cap.
        let growth = if first.is_none() && victim.is_none() && rows == self.rows.capacity() {
            Some(
                capture
                    .event(work)
                    .reserve::<Entry>(bytes, rows.checked_add(1).ok_or(Stop::StorageLimit)?)?,
            )
        } else {
            None
        };
        let born = self.born.checked_add(1).ok_or(Stop::StorageLimit)?;
        let epoch = self.epoch.checked_add(1).ok_or(Stop::StorageLimit)?;
        let evicted = self
            .evicted
            .checked_add(u64::from(victim.is_some()))
            .ok_or(Stop::StorageLimit)?;
        // Admit each actual mutation traversal, before its first write: row
        // replacement/compaction or ownership move, then recount and optional
        // hit decay. No old row is changed by a refused prefix.
        if first.is_some() || growth.is_some() {
            for _ in 0..rows {
                capture.event(work).visit()?;
            }
        } else if victim.is_some() {
            capture.event(work).visit()?;
        }
        let resulting_rows = if first.is_some() {
            let mut removed = 0;
            for &word in replaced {
                capture.event(work).visit()?;
                removed += word.count_ones() as usize;
            }
            rows - removed + 1
        } else if victim.is_some() {
            rows
        } else {
            rows + 1
        };
        for _ in 0..resulting_rows {
            capture.event(work).visit()?;
        }
        if epoch >= self.limits().tier_rows {
            for _ in 0..resulting_rows {
                capture.event(work).visit()?;
            }
        }
        capture.event(work).visit()?;
        let entry = Entry {
            row,
            source: Source::Conflict,
            hits: 0,
            unshared: 0,
            born,
            delivered: false,
        };
        let position = self.commit_used(entry, replaced, placement, growth, evicted);
        Ok(Retained::Added(position))
    }

    /// Every visit/allocation was admitted before entry; this is the one
    /// mutation boundary into the existing authoritative row vector.
    fn commit_used(
        &mut self,
        entry: Entry,
        replaced: &Words<u64>,
        placement: (Option<usize>, Option<usize>),
        growth: Option<Vec<Entry>>,
        evicted: u64,
    ) -> usize {
        let (first, victim) = placement;
        let rows = self.rows.len();
        self.born = entry.born;
        let position = if let Some(victim) = victim {
            self.rows[victim] = entry;
            self.evicted = evicted;
            victim
        } else if let Some(first) = first {
            self.rows[first] = entry;
            let mut position = 0;
            self.rows.retain(|_| {
                let keep = position == first || !replaced.contains(position);
                position += 1;
                keep
            });
            first
        } else if let Some(mut replacement) = growth {
            replacement.append(&mut self.rows);
            replacement.push(entry);
            self.rows = replacement;
            rows
        } else {
            // Existing capacity was checked before publication. No reserve,
            // fallible operation or control boundary remains after mutation.
            self.rows.push(entry);
            rows
        };
        self.settle();
        position
    }
}

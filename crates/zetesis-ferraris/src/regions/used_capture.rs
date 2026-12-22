//! Original-theory Used capture: fresh unlogged contradiction, then a second
//! fresh replay with complete reason hooks. One token spans both passes and
//! publication. A declined explanation never changes the caller's refutation.
//! Both passes read neutral counts through the token's first-touch tags,
//! admitted before the first reset and released when the logged closure ends.

use super::ledger::{Literals, UsedCapture};
use super::reason_hooks::{Facts, Logged, Probe};
use super::reasons::Refusal;
use super::{
    Count, Known, Meter, Narrower, NarrowingScratch, NarrowingState, NarrowingStatistics, Step,
    Theory,
};
use crate::PartialInterpretation;
use zetesis_algebra::{AnswerSetsSought, Failure, Quota};

#[cfg(test)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Trace {
    pub(super) cheap_completed: u64,
    pub(super) cheap_contradictions: u64,
    pub(super) logs_installed: u64,
    pub(super) logged_contradictions: u64,
    /// Actual admitted Meter differences, including an interrupted prefix.
    /// reset1, probe, allocation, reset2, logged closure, core, publication.
    pub(super) work: [u64; 7],
}

#[cfg(test)]
thread_local! { static TRACE: std::cell::Cell<Trace> = const { std::cell::Cell::new(Trace {
    cheap_completed: 0, cheap_contradictions: 0, logs_installed: 0,
    logged_contradictions: 0, work: [0; 7],
}) }; }

#[cfg(test)]
pub(super) fn take_trace() -> Trace {
    TRACE.replace(Trace::default())
}

#[cfg(test)]
fn note(update: impl FnOnce(&mut Trace)) {
    TRACE.with(|trace| {
        let mut next = trace.get();
        update(&mut next);
        trace.set(next);
    });
}

impl Narrower {
    pub(super) fn capture_used<W: Count, Q: Quota + ?Sized>(
        &self,
        theory: &Theory,
        region: &PartialInterpretation,
        known: &mut Known<W>,
        scratch: &mut NarrowingScratch,
        work: &mut Meter<'_, Q>,
        statistics: &mut NarrowingStatistics,
    ) -> Result<(), Failure<Q::Error>> {
        let Some(mut capture) = scratch
            .learning
            .current()
            .begin_used_capture(theory, &mut statistics.conflict_explanations)?
        else {
            return Ok(());
        };
        let saved_skip = scratch.learning.skip_capture;
        scratch.learning.skip_capture = true;
        let result = self.replay_used(theory, region, known, scratch, &mut capture, work);
        scratch.learning.skip_capture = saved_skip;
        #[cfg(test)]
        let before = work.charged();
        let result = scratch.learning.current().finish_used_capture(
            capture,
            result,
            work,
            &mut statistics.conflict_explanations,
        );
        #[cfg(test)]
        note(|trace| trace.work[6] += work.charged() - before);
        result
    }

    fn replay_used<W: Count, Q: Quota + ?Sized>(
        &self,
        theory: &Theory,
        region: &PartialInterpretation,
        known: &mut Known<W>,
        scratch: &mut NarrowingScratch,
        capture: &mut UsedCapture,
        work: &mut Meter<'_, Q>,
    ) -> Result<Option<Literals>, Refusal<Q::Error>> {
        if !self.probe_used(theory, region, known, scratch, capture, work)? {
            return Ok(None);
        }
        let mut replay_statistics = NarrowingStatistics::default();
        // Facts are only dense identities. They supply no assumed facts.
        let facts = Facts::new(
            self.parents.len(),
            theory.atom_count(),
            self.thresholds.rows.len(),
        )?;
        #[cfg(test)]
        let before = work.charged();
        let result = capture.allocate(facts.len(), work);
        #[cfg(test)]
        note(|trace| trace.work[2] += work.charged() - before);
        let mut workspace: super::ledger::UsedWorkspace = result?;
        #[cfg(test)]
        note(|trace| trace.logs_installed += 1);
        #[cfg(test)]
        let before = work.charged();
        let result = self.reset_capture(known, &mut scratch.common, capture, work);
        #[cfg(test)]
        note(|trace| trace.work[3] += work.charged() - before);
        result?;
        let logged = Logged {
            probe: capture.probe(),
            log: &mut workspace.log,
            facts,
        };
        #[cfg(test)]
        let before = work.charged();
        let result = self.close_used(
            theory,
            region,
            &mut NarrowingState::<W, AnswerSetsSought, _> {
                known: known.borrow(),
                lists: &mut scratch.common,
                learning: &mut scratch.learning,
                hooks: logged,
            },
            work,
            &mut replay_statistics,
        );
        #[cfg(test)]
        note(|trace| trace.work[4] += work.charged() - before);
        capture.release_initialized();
        if result? != Step::Contradiction {
            return Ok(None);
        }
        #[cfg(test)]
        note(|trace| trace.logged_contradictions += 1);
        #[cfg(test)]
        let before = work.charged();
        // Consuming workspace drops all event reason storage before the
        // ledger comparison/packing/growth transaction starts.
        let result = workspace.core(facts.contradiction(), region, capture, work);
        #[cfg(test)]
        note(|trace| trace.work[5] += work.charged() - before);
        result.map(Some)
    }

    fn probe_used<W: Count, Q: Quota + ?Sized>(
        &self,
        theory: &Theory,
        region: &PartialInterpretation,
        known: &mut Known<W>,
        scratch: &mut NarrowingScratch,
        capture: &mut UsedCapture,
        work: &mut Meter<'_, Q>,
    ) -> Result<bool, Refusal<Q::Error>> {
        // As with the existing minimization probe, these closure-local event
        // counters do not reinterpret the caller's production propagation or
        // support-explanation statistics. Actual work still uses its Meter.
        let mut replay_statistics = NarrowingStatistics::default();
        #[cfg(test)]
        let before = work.charged();
        let result = capture
            .admit_initialized(self.chains.len(), work)
            .and_then(|()| self.reset_capture(known, &mut scratch.common, capture, work));
        #[cfg(test)]
        note(|trace| trace.work[0] += work.charged() - before);
        result?;
        #[cfg(test)]
        let before = work.charged();
        let result = self.close_used(
            theory,
            region,
            &mut NarrowingState::<W, AnswerSetsSought, _> {
                known: known.borrow(),
                lists: &mut scratch.common,
                learning: &mut scratch.learning,
                hooks: capture.probe(),
            },
            work,
            &mut replay_statistics,
        );
        #[cfg(test)]
        note(|trace| trace.work[1] += work.charged() - before);
        let step = result?;
        #[cfg(test)]
        note(|trace| {
            trace.cheap_completed += 1;
            trace.cheap_contradictions += u64::from(step == Step::Contradiction);
        });
        Ok(step == Step::Contradiction)
    }

    /// Reset the abandoned knowledge and scratch for one replay pass under
    /// the capture's event, clearing the token's first-touch tags.
    fn reset_capture<W: Count, Q: Quota + ?Sized>(
        &self,
        known: &mut Known<W>,
        common: &mut super::CommonScratch,
        capture: &mut UsedCapture,
        work: &mut Meter<'_, Q>,
    ) -> Result<(), Refusal<Q::Error>> {
        let Probe {
            mut scope,
            initialized,
        } = capture.probe();
        self.reset_used(known, common, initialized, &mut scope.event(work))
    }
}

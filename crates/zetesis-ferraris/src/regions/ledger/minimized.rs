//! One source-owned Minimized attempt, spanning fresh probes and publication.

use super::{ConflictCore, Ledger, Literals, Proposed, Retained, Source};
use crate::regions::{NarrowingStatistics, minimized::Temporary};
use zetesis_algebra::{Failure, Meter, Quota};

pub(in crate::regions) struct MinimizedCapture {
    pub(in crate::regions) remaining: u64,
    pub(in crate::regions) temporary: Temporary,
    pub(in crate::regions) maximum_conditions: usize,
    source: Source,
    retained: u128,
}

impl Ledger {
    pub(in crate::regions) fn begin_minimized_capture(
        &mut self,
        bound: bool,
        counts: &mut NarrowingStatistics,
    ) -> Option<MinimizedCapture> {
        if self.limits().conflict_core != ConflictCore::Minimized
            || if bound {
                !self.can_capture_bound()
            } else {
                !self.can_capture_conflict()
            }
        {
            return None;
        }
        let limits = self.limits();
        let (source, remaining, maximum_conditions) = if bound {
            self.bound_attempts += 1;
            counts.bound_explanations.attempts += 1;
            (
                Source::Bound,
                std::mem::take(&mut self.bound_remaining),
                limits.bound_conditions,
            )
        } else {
            self.conflict_attempts += 1;
            counts.conflict_explanations.attempts += 1;
            (
                Source::Conflict,
                std::mem::take(&mut self.conflict_remaining),
                limits.conflict_conditions,
            )
        };
        Some(MinimizedCapture {
            remaining,
            temporary: Temporary::default(),
            maximum_conditions,
            source,
            retained: self.retained_bytes(),
        })
    }

    pub(in crate::regions) fn finish_minimized_capture<Q: Quota + ?Sized>(
        &mut self,
        mut capture: MinimizedCapture,
        result: Result<Option<Literals>, Failure<Q::Error>>,
        work: &mut Meter<'_, Q>,
        counts: &mut NarrowingStatistics,
    ) -> Result<(), Failure<Q::Error>> {
        // The scope has already subtracted discovery/probe work. Retention
        // spends the remaining source allowance through its existing reads.
        let result = match result {
            Ok(Some(literals)) => self.retain(
                Proposed {
                    literals,
                    source: capture.source,
                    hits: 0,
                    maximum_outputs: 1,
                },
                &mut capture.remaining,
                work,
                &mut capture.temporary.peak,
            ),
            Ok(None) => Ok(Retained::Declined),
            Err(error) => Err(error),
        };
        match capture.source {
            Source::Conflict => self.conflict_remaining = capture.remaining,
            Source::Bound => self.bound_remaining = capture.remaining,
            Source::Founded => unreachable!("Minimized has a conflict or bound source"),
        }
        self.peak_bytes = self
            .peak_bytes
            .max(capture.retained + capture.temporary.peak)
            .max(self.retained_bytes());
        let added = matches!(result?, Retained::Added(_));
        match capture.source {
            Source::Conflict if added => counts.conflict_explanations.certified += 1,
            Source::Conflict => counts.conflict_explanations.declined += 1,
            Source::Bound if added => counts.bound_explanations.certified += 1,
            Source::Bound => counts.bound_explanations.declined += 1,
            Source::Founded => unreachable!("Minimized has a conflict or bound source"),
        }
        Ok(())
    }
}

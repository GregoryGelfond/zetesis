//! Bounded complete observation records; original model identity stays outside.

pub(crate) mod record;

use std::ops::ControlFlow;
use std::time::{Duration, Instant};

use zetesis_algebra::{Cancellation, Stop};
use zetesis_core::Model;
use zetesis_objective::Score;
use zetesis_themelios::{
    OutputSelection, PreparedSelection,
    observation::{self, ObservationProgram},
};

use crate::{AnswerRenderer, AnswerView, PublicationStop, RunError};

/// After the search deadline has latched, publication of answers the search
/// already verified — an optimization's retained incumbents — uses this bound
/// instead of that expired token. Spelling a verified model is not search.
/// One second covers a large record and still stops, so the expired search
/// deadline cannot become an open-ended publication. One budget covers every
/// such record of the run.
const VERIFIED_INCUMBENT_PUBLICATION_BUDGET: Duration = Duration::from_secs(1);

pub(crate) struct Display<'a> {
    selection: &'a OutputSelection,
    observations: &'a ObservationProgram,
    limits: zetesis_themelios::observation::Limits,
    cancellation: &'a Cancellation,
    /// Armed once, when the search deadline is already latched.
    incumbent_publication: Option<Cancellation>,
    /// The selection prepared at the first answer and reused for the rest.
    prepared: Option<PreparedSelection<'a>>,
}
impl<'a> Display<'a> {
    pub(crate) fn new(
        selection: &'a OutputSelection,
        observations: &'a ObservationProgram,
        limits: zetesis_themelios::observation::Limits,
        cancellation: &'a Cancellation,
    ) -> Self {
        Self {
            selection,
            observations,
            limits,
            cancellation,
            incumbent_publication: None,
            prepared: None,
        }
    }

    /// Keep the search token until its deadline has latched. A latched deadline
    /// would otherwise stop publication before the first byte of an incumbent
    /// the search has already verified.
    fn arm_verified_incumbent_publication(&mut self) -> Result<(), RunError> {
        if self.incumbent_publication.is_some() {
            return Ok(());
        }
        if self.cancellation.polling().poll() != Err(Stop::Deadline) {
            return Ok(());
        }
        let Some(deadline) = Instant::now().checked_add(VERIFIED_INCUMBENT_PUBLICATION_BUDGET)
        else {
            return Err(RunError::PublicationStopped(Stop::Deadline));
        };
        self.incumbent_publication = Some(
            Cancellation::with_deadline(deadline)
                .map_err(|_| RunError::PublicationStopped(Stop::Deadline))?,
        );
        Ok(())
    }

    pub(crate) fn write(
        &mut self,
        renderer: &mut impl AnswerRenderer,
        number: usize,
        model: &Model,
        score: Option<&Score>,
    ) -> Result<ControlFlow<PublicationStop>, RunError> {
        match self.write_record(renderer, number, model, score) {
            Ok(()) => Ok(ControlFlow::Continue(())),
            Err(error) => PublicationStop::classify(error).map(ControlFlow::Break),
        }
    }

    fn write_record(
        &mut self,
        renderer: &mut impl AnswerRenderer,
        number: usize,
        model: &Model,
        score: Option<&Score>,
    ) -> Result<(), RunError> {
        self.arm_verified_incumbent_publication()?;
        // Own the token for this record. The search token is shared until its
        // deadline latches; the incumbent budget, once armed, is reused.
        let cancellation = self
            .incumbent_publication
            .clone()
            .unwrap_or_else(|| self.cancellation.clone());
        if self.prepared.is_none() {
            // Preparation only saves repeated work. A stopped preparation
            // leaves the selection unprepared; cancellation persists, so the
            // view below reports the stop in its usual publication phase.
            let prepared = observation::prepare_selection(
                self.selection,
                model.catalog().read(),
                self.limits,
                &cancellation,
            )
            .unwrap_or_else(|_| PreparedSelection::from(self.selection));
            self.prepared = Some(prepared);
        }
        let selection = self
            .prepared
            .as_ref()
            .expect("the selection is prepared at the first answer");
        let view = self
            .observations
            .view_prepared(model, selection, score, self.limits, &cancellation)
            .map_err(RunError::Observation)?;
        cancellation.poll().map_err(RunError::PublicationStopped)?;
        renderer.answer(
            AnswerView {
                number,
                model: &view,
                limits: self.limits,
                observations: !self.observations.is_empty(),
            },
            &cancellation,
        )
    }
}

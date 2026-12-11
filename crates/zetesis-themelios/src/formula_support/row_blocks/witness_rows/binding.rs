//! One coordinator-owned assignment replays an exact positive witness row.
//!
//! Workers return only source occurrence coordinates. This owner reuses the
//! existing row-column projection and canonical assignment import, never an
//! invented head, duplicate matcher or full copied frame per completion.

#[cfg(test)]
mod tests;

use zetesis_core::atom_registry::RowColumn;

use super::{
    Binding, Buffer, Computation, Context, FormulaFailure, GroundingWork, StorageLease,
    WitnessPlan, WitnessRow, owner,
};
use crate::ExpansionFailure;
use crate::formula_ir::LiteralIr;
use crate::formula_support::decided_negations_hold;
use crate::formula_support::evaluation::Evaluation;
use crate::formula_support::heads::row_column;
use crate::formula_support::integer_comparisons;
use crate::formula_support::row_blocks::prime::ResidualSkip;
pub(crate) struct RowBinding<'plan, 'source> {
    plan: &'plan WitnessPlan<'plan, 'source>,
    columns: Buffer<Option<RowColumn>>,
    values: Binding<'static>,
    _lease: StorageLease,
}

impl<'plan, 'source: 'plan> RowBinding<'plan, 'source> {
    pub(crate) fn new(
        plan: &'plan WitnessPlan<'plan, 'source>,
        row: &WitnessRow<'_, 'source>,
        context: Context<'_, &Computation<'_, '_>>,
    ) -> Result<Self, FormulaFailure> {
        let Context {
            computation,
            work:
                GroundingWork {
                    limits,
                    counters,
                    location,
                },
        } = context;
        check_row(plan, row, limits, counters, location)?;
        let mut lease = computation.lease();
        let header = size_of::<Self>()
            - size_of::<Buffer<Option<RowColumn>>>()
            - size_of::<Binding<'static>>();
        lease.observe(header, location)?;
        computation.storage_observed(&lease, 0, header, limits, counters, location)?;
        let mut columns = Buffer::new(computation, limits, counters, location)?;
        columns.reserve(
            plan.base.rule.variables,
            computation,
            limits,
            counters,
            location,
        )?;
        for variable in 0..plan.base.rule.variables {
            let column = row_column(variable, row, limits, counters, location)?;
            columns.push(column, computation, limits, counters, location)?;
        }
        let mut values = Binding::new(computation, limits, counters, location)?;
        values.extend_scope(
            plan.base.rule.variables,
            computation,
            limits,
            counters,
            location,
        )?;
        Ok(Self {
            plan,
            columns,
            values,
            _lease: lease,
        })
    }

    /// Every selected column is imported afresh. No inferred unchanged prefix
    /// licenses reuse of a slot after a refused or partially completed replay.
    pub(crate) fn read(
        &mut self,
        row: &WitnessRow<'_, 'source>,
        context: Context<'_, &Computation<'_, '_>>,
    ) -> Result<&Binding<'static>, FormulaFailure> {
        let Context {
            computation,
            work:
                GroundingWork {
                    limits,
                    counters,
                    location,
                },
        } = context;
        check_row(self.plan, row, limits, counters, location)?;
        for (variable, column) in self.columns.iter().enumerate() {
            counters.work(limits, location)?;
            let Some(column) = column else {
                continue;
            };
            let value = row
                .rows
                .get(column.input)
                .and_then(|source| source.value(column.column))
                .ok_or_else(|| owner(location))?;
            self.values
                .set_term_with(variable, value, computation.read(), location, || {
                    counters.work(limits, location)
                })?;
        }
        Ok(&self.values)
    }

    pub(crate) fn assignment(&self) -> &Binding<'static> {
        &self.values
    }

    /// Apply body binds, residual-suffix comparisons, and decided default
    /// negation to the restored assignment. `false` omits the row, matching a
    /// serial walk that rejected the same binding.
    pub(crate) fn replay_residuals(
        &mut self,
        skip: ResidualSkip,
        waiting: &[bool],
        decided: impl Iterator<Item = usize>,
        context: Context<'_, &mut Computation<'_, '_>>,
    ) -> Result<bool, FormulaFailure> {
        let Context {
            computation,
            work:
                GroundingWork {
                    limits,
                    counters,
                    location,
                },
        } = context;
        let rule = self.plan.base.rule;
        for (variable, column) in self.columns.iter().enumerate() {
            if column.is_none() {
                self.values.clear(variable, limits, counters, location)?;
            }
        }
        let mut evaluation = Evaluation::default();
        // Generated binds are appended after comparisons that read them, so
        // body order would read the target before the bind writes it. Those
        // comparisons are recorded here and applied after every bind. Every
        // other literal stays in this visit, charged where it always was, so
        // a rejecting comparison still stops before the literals that follow it.
        // `waiting` is a property of the rule, computed once for the plan.
        debug_assert_eq!(waiting.len(), rule.body.len());
        let mut deferred = Vec::new();
        for (index, literal) in rule.body.iter().enumerate() {
            if let LiteralIr::Compare(comparison) | LiteralIr::ArgumentCheck(comparison) = literal
                && skip.contains(index)
                && waiting[index]
            {
                deferred.push(comparison);
                continue;
            }
            counters.work(limits, location)?;
            match literal {
                LiteralIr::Bind { target, value } => {
                    match crate::formula_support::expression(
                        value,
                        &self.values,
                        computation,
                        limits,
                        counters,
                        location,
                    ) {
                        Ok(key) => {
                            self.values.set(*target, &key, limits, counters, location)?;
                        }
                        Err(FormulaFailure::Expansion(ExpansionFailure::Evaluation { .. })) => {
                            return Ok(false);
                        }
                        Err(error) => return Err(error),
                    }
                }
                LiteralIr::Compare(comparison) | LiteralIr::ArgumentCheck(comparison)
                    if skip.contains(index)
                        && !comparison_holds(
                            comparison,
                            &self.values,
                            &mut evaluation,
                            computation,
                            limits,
                            counters,
                            location,
                        )? =>
                {
                    return Ok(false);
                }
                _ => {}
            }
        }
        for comparison in deferred {
            counters.work(limits, location)?;
            if !comparison_holds(
                comparison,
                &self.values,
                &mut evaluation,
                computation,
                limits,
                counters,
                location,
            )? {
                return Ok(false);
            }
        }
        decided_negations_hold(rule, decided, &self.values, computation, limits, counters)
    }
}

/// One entry per body literal. A comparison is `true` when it reads a bind that
/// is still ahead of it; every other literal is `false`. The answer depends
/// only on the rule, so a plan computes it once and replays every row with it.
pub(super) fn waiting_residuals(body: &[LiteralIr]) -> Vec<bool> {
    body.iter()
        .enumerate()
        .map(|(index, literal)| match literal {
            LiteralIr::Compare(comparison) | LiteralIr::ArgumentCheck(comparison) => {
                comparison_waits(comparison, body, index)
            }
            _ => false,
        })
        .collect()
}

/// Whether `comparison` reads a variable a bind after `index` still has to write.
fn comparison_waits(
    comparison: &crate::formula_ir::Comparison,
    body: &[LiteralIr],
    index: usize,
) -> bool {
    let (operands, _) = comparison.operands();
    operands.iter().any(|expression| {
        expression.nodes.iter().any(|node| {
            let crate::formula_ir::Operation::Variable(slot) = node else {
                return false;
            };
            body.iter().skip(index.saturating_add(1)).any(
                |literal| matches!(literal, LiteralIr::Bind { target, .. } if *target == *slot),
            )
        })
    })
}

fn comparison_holds(
    comparison: &crate::formula_ir::Comparison,
    values: &Binding<'_>,
    evaluation: &mut Evaluation,
    computation: &mut Computation<'_, '_>,
    limits: &super::FormulaLimits,
    counters: &mut super::Counters,
    location: super::ProgramSite,
) -> Result<bool, FormulaFailure> {
    let decided = integer_comparisons::decide(
        comparison,
        values,
        Context::new(&*computation, limits, counters, location),
    )?;
    if let Some(holds) = decided {
        return Ok(holds);
    }
    match evaluation.source_comparison(
        comparison.operands(),
        values,
        Context::new(computation, limits, counters, location),
    ) {
        Ok(holds) => Ok(holds),
        Err(FormulaFailure::Expansion(ExpansionFailure::Evaluation { .. })) => Ok(false),
        Err(error) => Err(error),
    }
}

fn check_row(
    plan: &WitnessPlan<'_, '_>,
    row: &WitnessRow<'_, '_>,
    limits: &super::FormulaLimits,
    counters: &mut super::Counters,
    location: super::ProgramSite,
) -> Result<(), FormulaFailure> {
    counters.work(limits, location)?;
    if !std::ptr::eq(row.patterns, plan.base.plan.patterns.as_slice()) {
        return Err(owner(location));
    }
    counters.work(limits, location)?;
    if !std::ptr::eq(row.resolutions, plan.sources.slice()) {
        return Err(owner(location));
    }
    counters.work(limits, location)?;
    if !std::ptr::eq(row.support.relations(), plan.relations) {
        return Err(owner(location));
    }
    super::WitnessWidth {
        rows: row.rows.len(),
        unchanged: row.unchanged,
        expected: plan.base.plan.patterns.len(),
        first: false,
    }
    .require(location)?;
    Ok(())
}

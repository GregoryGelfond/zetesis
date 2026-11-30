//! CLI rendering of library-owned host measurements.

use crate::{
    GroundingMeasurement, GroundingOutcome, GroundingPhase, GroundingTimings, GroundingWork,
};
use std::io::{self, Write};

/// Shared field vocabulary for the human and JSON views of the same data.
pub(crate) fn work_fields(work: &GroundingWork) -> [(&'static str, Option<u64>); 55] {
    [
        ("support_construction_work", work.support_construction_work),
        ("support_production_work", work.support_production_work),
        ("support_join_work", work.support_join_work),
        (
            "support_key_insertion_work",
            work.support_key_insertion_work,
        ),
        ("support_head_work", work.support_head_work),
        ("support_order_work", work.support_order_work),
        ("support_wake_work", work.support_wake_work),
        ("support_publication_work", work.support_publication_work),
        ("support_rounds", work.support_rounds),
        ("support_producer_visits", work.support_producer_visits),
        ("support_rich_traversals", work.support_rich_traversals),
        ("support_unchanged_visits", work.support_unchanged_visits),
        ("support_deferred_visits", work.support_deferred_visits),
        (
            "support_snapshot_preparations",
            work.support_snapshot_preparations,
        ),
        ("local_plan_requests", work.local_plan_requests),
        ("local_plan_preparations", work.local_plan_preparations),
        ("local_plan_reuses", work.local_plan_reuses),
        ("support_atoms", work.support_atoms),
        ("support_index_entries", work.support_index_entries),
        ("join_probes", work.join_probes),
        ("join_rows", work.join_rows),
        ("indexed_probes", work.indexed_probes),
        ("table_inapplicable_probes", work.table_inapplicable_probes),
        ("table_preparations", work.table_preparations),
        ("table_reuses", work.table_reuses),
        ("table_probes", work.table_probes),
        ("table_rows", work.table_rows),
        ("table_prepare_work", work.table_prepare_work),
        ("table_query_work", work.table_query_work),
        ("table_index_bytes", work.table_index_bytes),
        ("support_peak_bytes", work.support_peak_bytes),
        ("domain_prepare_work", work.domain_prepare_work),
        ("domain_guard_rows", work.domain_guard_rows),
        ("domain_guard_checks", work.domain_guard_checks),
        ("domain_rejected_rows", work.domain_rejected_rows),
        ("domain_excluded_values", work.domain_excluded_values),
        ("binding_snapshots", work.binding_snapshots),
        ("expression_evaluations", work.expression_evaluations),
        ("expression_nodes", work.expression_nodes),
        ("integer_comparisons", work.integer_comparisons),
        (
            "integer_comparison_declines",
            work.integer_comparison_declines,
        ),
        ("numeric_index_builds", work.numeric_index_builds),
        ("numeric_index_declines", work.numeric_index_declines),
        ("numeric_index_extensions", work.numeric_index_extensions),
        ("range_probes", work.range_probes),
        ("range_probe_rows", work.range_probe_rows),
        ("expression_key_probes", work.expression_key_probes),
        ("expression_key_rows", work.expression_key_rows),
        ("row_atoms", work.row_atoms),
        ("row_atom_reuses", work.row_atom_reuses),
        ("atom_lookups", work.atom_lookups),
        ("atoms_inserted", work.atoms_inserted),
        ("node_lookups", work.node_lookups),
        ("nodes_inserted", work.nodes_inserted),
        ("roots", work.roots),
    ]
}

pub(crate) fn write(sink: &mut impl Write, timings: &GroundingTimings) -> io::Result<()> {
    writeln!(
        sink,
        "Grounding attribution: scope=eager_formula; clock=host-monotonic; schema=1"
    )?;
    for phase in GroundingPhase::ALL {
        write!(sink, "  grounding {}:", phase.label())?;
        if let Some(value) = timings.get(phase) {
            write_measurement(sink, value)?;
        } else {
            writeln!(sink, " unmeasured")?;
        }
    }
    writeln!(
        sink,
        "  grounding scope: counters=selected_work_populations; rule_work=joins_filters_emission_interleaved; overhead=included; relational_grounding=unmeasured; kernel_time=unmeasured"
    )
}

fn write_measurement(sink: &mut impl Write, value: &GroundingMeasurement) -> io::Result<()> {
    field(
        sink,
        "elapsed_ns",
        value.elapsed.map(|value| value.as_nanos()),
    )?;
    for outcome in GroundingOutcome::ALL {
        field(sink, outcome.label(), value.count(outcome).map(u128::from))?;
    }
    for (name, count) in work_fields(&value.work) {
        field(sink, name, count.map(u128::from))?;
    }
    writeln!(sink)
}

fn field(sink: &mut impl Write, name: &str, value: Option<u128>) -> io::Result<()> {
    match value {
        Some(value) => write!(sink, " {name}={value};"),
        None => write!(sink, " {name}=unavailable;"),
    }
}

#[cfg(test)]
mod tests;

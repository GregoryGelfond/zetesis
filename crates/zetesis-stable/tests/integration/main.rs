//! Integration tests of `zetesis-stable`, compiled as one test binary.

mod support;
mod batch_interruptions;
mod batches;
mod candidate_bounds;
mod certified;
mod completion;
mod engagement;
mod ferraris;
mod lookahead;
mod parallel_region_receipts;
mod parallel_regions;
mod parallel_stress;
mod partition;
mod partition_search;
mod producer_stress;
mod query_division;
mod phase_timing;
mod positive_certified;
mod positive_candidates;
mod reduct_reference;
mod reduct_regions;
mod refusal_contracts;
mod region_proposals;
mod regions;
mod restrictions;
mod semantic_receipts;
mod stopped_batches;
mod stratified_certified;

mod arithmetic_runtime;

//! Integration tests of `zetesis-validation`, compiled as one test binary.

mod support;
mod authored_examples;
mod authored_workloads;
mod bounded_files;
mod registry_contracts;
mod comparison_reports;
mod elenctic_floor;
mod example_corpus;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod matrix_schedule;
mod native_invocation;
mod native_json_answers;
mod native_json_stops;
mod performance_families;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod process_capture;
mod process_executable;
mod reported_answers;
mod scalability_limits;
mod series_cells;
mod series_view;
mod typed_workloads;
mod workload_admission;

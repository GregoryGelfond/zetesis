//! Integration tests of `zetesis-bench`, compiled as one test binary.

mod benchmark_commands;
mod benchmark_comparison;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod matrix_campaign;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod measure_clingo;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod measure_command;
mod measure_config;
mod measure_errors;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod measure_host;
mod measure_plan;
mod measure_reader;
mod measure_report;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod measure_runs;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod measure_seals;
mod measure_summary;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod performance_campaign;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod process_memory;
mod run_files;
mod scalability_commands;
mod support;

//! Integration tests of `zetesis-maintenance`, compiled as one test binary.

mod support;
mod authored_lints;
mod book_artifacts;
mod coverage_policy;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod coverage_workflow;
mod documentation_links;
mod executable_agreement;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod fixture_git;
mod ignored_tests;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod installer;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod process_capture;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod proof_capture;
mod proof_preservation;
mod proof_records;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod proofs_preserved_script;
mod reading_path;
mod source_inventory;
mod thread_boundary;

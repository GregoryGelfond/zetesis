//! Pure policy tests with independently authored protocol observations.
use std::{fmt::Write as _, path::Path};
use zetesis_backend::GpuApi;
use zetesis_maintenance::coverage::{self, Floor, Metadata, Mode, Observation, Physical, Tool};
use zetesis_validation::release::{Release, parse_floor_file};

const TABLE: &str = include_str!("../../src/coverage/physical-selection.txt");
const VULKAN_TABLE: &str = include_str!("../../src/coverage/physical-selection-vulkan.txt");
/// cargo-llvm-cov's committed floor, which admits the release it names.
const CARGO_LLVM_COV_FLOOR: &str = include_str!("../../../../validation/cargo-llvm-cov-version");
fn output(tests: &[String], library: bool) -> String {
    let mut value = String::new();
    for test in tests {
        writeln!(value, "test {test} ... adapter=fixture\nok").unwrap();
    }
    if library {
        value.push_str("test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s\n");
    }
    writeln!(value, "test result: ok. {} passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.01s", tests.len()).unwrap();
    value
}
#[test]
fn floors_admit_only_integer_percentages() {
    for value in ["", "NaN", "-1", "+1", "1.5", "101", "999", "９１"] {
        assert!(Floor::parse(value).is_err(), "{value}");
    }
    for value in ["0", "91", "100", "UNMEASURED"] {
        assert_eq!(Floor::parse(value).unwrap().label(), value);
    }
}
#[test]
fn unmeasured_floor_cannot_gate() {
    let floor = Floor::parse("UNMEASURED").unwrap();
    assert!(floor.admit(Mode::Gate).is_err());
    assert!(floor.admit(Mode::Baseline).is_ok());
}
#[test]
fn measured_floors_cannot_decrease() {
    for (old, new, expected) in [
        ("UNMEASURED", "91", true),
        ("91", "91", true),
        ("91", "92", true),
        ("91", "90", false),
        ("91", "UNMEASURED", false),
    ] {
        assert_eq!(
            coverage::ratchet(Floor::parse(old).unwrap(), Floor::parse(new).unwrap()).is_ok(),
            expected
        );
    }
}
#[test]
fn previous_identity_obeys_event_precedence() {
    let first = "a".repeat(40);
    let second = "b".repeat(40);
    for event in [
        serde_json::json!({"before":first}),
        serde_json::json!({"pull_request":{"base":{"sha":first}},"before":second}),
        serde_json::json!({"pull_request":{"base":{"sha":""}},"before":first}),
    ] {
        assert_eq!(
            coverage::previous_revision(&serde_json::to_vec(&event).unwrap()).unwrap(),
            Some(first.clone())
        );
    }
}
#[test]
fn absent_history_does_not_invent_a_commit() {
    for event in [
        b"{}".to_vec(),
        serde_json::to_vec(&serde_json::json!({"before":"0".repeat(40)})).unwrap(),
    ] {
        assert_eq!(coverage::previous_revision(&event).unwrap(), None);
    }
}
#[test]
fn malformed_history_is_refused() {
    for event in [
        r#"{"before":true}"#.to_owned(),
        r#"{"before":"bad"}"#.into(),
        r#"{"before":null,"before":""}"#.into(),
        format!(r#"{{"before":"{}"}}"#, "A".repeat(40)),
    ] {
        assert!(coverage::previous_revision(event.as_bytes()).is_err());
    }
}
#[test]
fn every_physical_target_requires_complete_individual_results() {
    for group in coverage::selection(TABLE).unwrap().groups {
        coverage::physical_result(&output(&group.tests, group.target_kind == "lib"), &group)
            .unwrap();
        for output in [
            String::new(),
            output(&group.tests[1..], group.target_kind == "lib"),
            output(&group.tests, group.target_kind == "lib").replace("\nok\n", "\nFAILED\n"),
            output(&group.tests, group.target_kind == "lib").replace("0 ignored", "1 ignored"),
        ] {
            assert!(coverage::physical_result(&output, &group).is_err());
        }
    }
}
#[test]
fn integration_selections_admit_other_packages_empty_binaries() {
    // `--test integration` across the workspace runs every package's
    // integration binary; only the owning package's reports matches.
    let groups = coverage::selection(TABLE).unwrap().groups;
    let group = groups
        .iter()
        .find(|group| group.target == "integration")
        .unwrap();
    coverage::physical_result(&output(&group.tests, true), group).unwrap();
    let twice = format!(
        "{}{}",
        output(&group.tests, true),
        output(&group.tests, false)
    );
    assert!(coverage::physical_result(&twice, group).is_err());
}
#[test]
fn physical_selection_is_a_fixed_contract() {
    for table in [
        TABLE.replacen("relation|integration|2|", "altered|integration|2|", 1),
        TABLE.replacen("solve-context|lib|3|", "cli-context|lib|3|", 1),
        TABLE.replacen(
            "language-consumers|integration|2|",
            "language-consumers|formula_gpu|2|",
            1,
        ),
        TABLE.replacen("context|integration|4|", "context|hardware_formula|4|", 1),
        TABLE.replace(
            "metal_aggregate_reductions_match_native_occurrences",
            "vulkan_aggregate_reductions_match_native_occurrences",
        ),
        TABLE
            .replace("cli-formula|integration|4|", "cli-formula|integration|3|")
            .replace(
                " formula_gpu::physical::ordinary_metal_table_joins_preserve_complete_answers",
                "",
            ),
        TABLE
            .replace(
                "session-resources|integration|14|",
                "session-resources|integration|13|",
            )
            .replace(
                " session_resources_gpu::metal_terminal_sessions_preserve_complete_families",
                "",
            ),
        TABLE.lines().take(10).collect::<Vec<_>>().join("\n"),
        TABLE.replace("metal_support_matches_exact_reduct_semantics", "unknown"),
        TABLE.lines().skip(1).collect::<Vec<_>>().join("\n"),
    ] {
        assert!(coverage::selection(&table).is_err());
    }
}
#[test]
fn library_groups_require_one_positive_summary() {
    for group in coverage::selection(TABLE)
        .unwrap()
        .groups
        .into_iter()
        .filter(|group| group.target_kind == "lib")
    {
        let mut observed = output(&group.tests, true);
        observed.push_str("test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s\n");
        assert!(coverage::physical_result(&observed, &group).is_err());
    }
}
#[test]
fn library_results_cannot_qualify_another_group() {
    let groups = coverage::selection(TABLE).unwrap().groups;
    let libraries: Vec<_> = groups
        .iter()
        .filter(|group| group.target_kind == "lib")
        .collect();
    assert_eq!(libraries.len(), 2);
    for (expected, observed) in [(libraries[0], libraries[1]), (libraries[1], libraries[0])] {
        assert!(coverage::physical_result(&output(&observed.tests, true), expected).is_err());
    }
}
#[test]
fn the_vulkan_selection_is_the_metal_selection_on_its_own_backend() {
    let metal = coverage::selection(TABLE).unwrap().groups;
    let vulkan = coverage::selection(VULKAN_TABLE).unwrap().groups;
    assert_eq!(metal.len(), vulkan.len());
    for (metal, vulkan) in metal.iter().zip(&vulkan) {
        assert_eq!(metal.group, vulkan.group);
        assert_eq!(metal.target, vulkan.target);
        assert_eq!(metal.expected_tests, vulkan.expected_tests);
        assert_eq!(metal.tests.len(), vulkan.tests.len());
        // Each backend's tests are its own; none stands in both selections.
        assert!(metal.tests.iter().all(|test| !vulkan.tests.contains(test)));
        assert!(vulkan.tests.iter().all(|test| test.contains("vulkan")));
    }
    // One row of the other backend is neither selection.
    let mixed = VULKAN_TABLE.replacen(
        VULKAN_TABLE.lines().next().unwrap(),
        TABLE.lines().next().unwrap(),
        1,
    );
    assert!(coverage::selection(&mixed).is_err());
}

#[test]
fn metal_selection_refuses_vulkan_substitution() {
    for (metal, vulkan) in [
        (
            "metal_relation_masks_match_typed_rows",
            "vulkan_relation_masks_match_typed_rows",
        ),
        (
            "metal_relation_refusals_preserve_prepared_view",
            "vulkan_relation_refusals_preserve_prepared_view",
        ),
        (
            "metal_formula_executes_while_relation_columns_remain_prepared",
            "vulkan_formula_executes_while_relation_columns_remain_prepared",
        ),
        (
            "formula_execution::tests::resource_tests::metal_formula_retains_the_supplied_context",
            "formula_execution::tests::resource_tests::vulkan_formula_retains_the_supplied_context",
        ),
        (
            "metal_resources_preserve_independent_sessions",
            "vulkan_resources_preserve_independent_sessions",
        ),
        (
            "metal_resource_policy_refusal_preserves_reuse",
            "vulkan_resource_policy_refusal_preserves_reuse",
        ),
        (
            "metal_resources_preserve_cpu_policies",
            "vulkan_resources_preserve_cpu_policies",
        ),
        (
            "metal_observer_failure_preserves_resource_reuse",
            "vulkan_observer_failure_preserves_resource_reuse",
        ),
        (
            "formula::device::tests::metal_profile_starts_fresh_formula_oracles",
            "formula::device::tests::vulkan_profile_starts_fresh_formula_oracles",
        ),
        (
            "formula::device::tests::metal_profiles_identify_exact_compilations",
            "formula::device::tests::vulkan_profiles_identify_exact_compilations",
        ),
        (
            "formula::device::tests::metal_profile_reuse_checks_context_lifecycle",
            "formula::device::tests::vulkan_profile_reuse_checks_context_lifecycle",
        ),
        (
            "metal_collection_refuses_a_foreign_context",
            "vulkan_collection_refuses_a_foreign_context",
        ),
        (
            "metal_resources_leave_a_cpu_collection_on_the_cpu",
            "vulkan_resources_leave_a_cpu_collection_on_the_cpu",
        ),
        (
            "formula_execution::tests::resource_tests::metal_formula_sessions_reuse_the_supplied_profile",
            "formula_execution::tests::resource_tests::vulkan_formula_sessions_reuse_the_supplied_profile",
        ),
        (
            "formula_execution::tests::resource_tests::metal_steady_enumeration_grows_candidate_slates",
            "formula_execution::tests::resource_tests::vulkan_steady_enumeration_grows_candidate_slates",
        ),
        (
            "metal_formula_profiles_preserve_independent_sessions",
            "vulkan_formula_profiles_preserve_independent_sessions",
        ),
        (
            "physical::metal_families_retain_scored_observations",
            "physical::vulkan_families_retain_scored_observations",
        ),
        (
            "physical::metal_optimum_ties_retain_full_answers",
            "physical::vulkan_optimum_ties_retain_full_answers",
        ),
    ] {
        let changed = TABLE.replacen(metal, vulkan, 1);
        assert_ne!(changed, TABLE);
        assert!(coverage::selection(&changed).is_err());
    }
}

/// The floor that `text`, a floor file's content, holds; a release alone is
/// one.
fn floor_of(text: &str) -> Release {
    parse_floor_file(text).unwrap_or_else(|error| panic!("{text:?}: {error}"))
}

fn committed_floor() -> Release {
    floor_of(CARGO_LLVM_COV_FLOOR)
}

/// The banner of the committed floor's own release.
fn floor_banner() -> String {
    format!("cargo-llvm-cov {}", committed_floor())
}

fn metadata(
    version: &str,
    physical: bool,
) -> Result<serde_json::Value, zetesis_maintenance::Error> {
    metadata_with_cargo(version, physical, &floor_banner())
}

fn metadata_with_cargo(
    version: &str,
    physical: bool,
    cargo_llvm_cov: &str,
) -> Result<serde_json::Value, zetesis_maintenance::Error> {
    let metal = Physical {
        api: GpuApi::Metal,
        table: TABLE,
    };
    metadata_over(version, physical.then_some(metal), cargo_llvm_cov)
}

fn metadata_over(
    version: &str,
    physical: Option<Physical<'_>>,
    cargo_llvm_cov: &str,
) -> Result<serde_json::Value, zetesis_maintenance::Error> {
    metadata_under(committed_floor(), version, physical, cargo_llvm_cov)
}

/// The metadata under cargo-llvm-cov's `floor` of a run that observed
/// `cargo_llvm_cov`.
fn metadata_under(
    cargo_llvm_cov_floor: Release,
    version: &str,
    physical: Option<Physical<'_>>,
    cargo_llvm_cov: &str,
) -> Result<serde_json::Value, zetesis_maintenance::Error> {
    let digest = "a".repeat(64);
    let tool = Tool {
        path: Path::new("/fixture/llvm"),
        sha256: &digest,
        version,
    };
    coverage::metadata(Metadata {
        mode: Mode::Gate,
        floor: "91",
        filter: coverage::SUPPORT_SOURCES,
        physical,
        cargo_llvm_cov_floor,
        observation: Observation {
            rustc: "rustc 1.100.1\nhost: fixture\nLLVM version: 22.1.6",
            cargo_llvm_cov,
            llvm_cov: tool,
            llvm_profdata: tool,
        },
    })
}

#[test]
fn metadata_refuses_a_filter_other_than_the_support_sources() {
    let digest = "a".repeat(64);
    let tool = Tool {
        path: Path::new("/fixture/llvm"),
        sha256: &digest,
        version: "LLVM version 22.1.6",
    };
    let banner = floor_banner();
    for filter in ["", "/crates/zetesis-test-support/", "/crates/"] {
        let refused = coverage::metadata(Metadata {
            mode: Mode::Gate,
            floor: "91",
            filter,
            physical: None,
            cargo_llvm_cov_floor: committed_floor(),
            observation: Observation {
                rustc: "rustc 1.100.1\nhost: fixture\nLLVM version: 22.1.6",
                cargo_llvm_cov: &banner,
                llvm_cov: tool,
                llvm_profdata: tool,
            },
        });
        assert!(refused.is_err(), "{filter}");
    }
}

#[test]
fn llvm_version_requires_the_pinned_build() {
    for version in ["22.1.6", "22.1.6-rust-1.100.1-stable"] {
        metadata(&format!("LLVM version {version}"), false).unwrap();
    }
    for version in [
        "22.1.5",
        "22.1.5-rust-1.100.1-stable",
        "22.1.6-rust-1.96.0-stable",
        "22.1.6-rust-1.100.1-nightly",
        "22.1.6-custom",
        "22.1.6-rust-1.100.1-stable-extra",
        "22.1.6 trailing text",
    ] {
        assert!(metadata(&format!("LLVM version {version}"), false).is_err());
    }
}
#[test]
fn physical_metadata_keeps_floor_populations_separate() {
    let record = metadata("LLVM version 22.1.6", true).unwrap();
    assert_eq!(record["committed_floor"], "91");
    assert_eq!(record["primary"], "workspace --all-features");
    assert_eq!(record["profiles_merged"], false);
    assert_eq!(
        record["supplemental"],
        "--package zetesis-cli --package zetesis-solve --package zetesis-engine --package zetesis --no-default-features"
    );
    assert_eq!(
        record["floor_profiles"],
        serde_json::json!(["workspace", "cli-cpu"])
    );
    assert_eq!(record["expected_physical_tests"], 59);
    assert_eq!(record["physical_test_groups"].as_array().unwrap().len(), 11);
    assert_eq!(
        record["project_added_filename_filters"],
        serde_json::json!([coverage::SUPPORT_SOURCES])
    );
}

#[test]
fn physical_metadata_retains_the_reviewed_schedule() {
    let record = metadata("LLVM version 22.1.6", true).unwrap();
    let groups = record["physical_test_groups"].as_array().unwrap();
    let identities: Vec<_> = groups
        .iter()
        .map(|group| {
            serde_json::json!([
                group["group"],
                group["target_kind"],
                group["target"],
                group["expected_tests"]
            ])
        })
        .collect();
    assert_eq!(
        identities,
        serde_json::json!([
            ["wgpu-lib", "lib", "workspace libraries", 15],
            ["tight", "test", "integration", 5],
            ["formula", "test", "integration", 3],
            ["aggregate", "test", "integration", 3],
            ["cli-formula", "test", "integration", 4],
            ["world-views", "test", "integration", 4],
            ["relation", "test", "integration", 2],
            ["context", "test", "integration", 4],
            ["solve-context", "lib", "workspace libraries", 3],
            ["session-resources", "test", "integration", 14],
            ["language-consumers", "test", "integration", 2]
        ])
        .as_array()
        .unwrap()
        .as_slice()
    );
    let language_tests = serde_json::json!([
        "language_consumers::physical::metal_families_retain_scored_observations",
        "language_consumers::physical::metal_optimum_ties_retain_full_answers"
    ]);
    assert_eq!(groups[10]["tests"], language_tests);
    let tests = record["physical_tests"].as_array().unwrap();
    assert_eq!(tests.len(), 59);
    let formula_tests = serde_json::json!([
        "formula_gpu::physical::ordinary_metal_formula_batches_match_complete_cpu_models_costs_and_displays",
        "formula_gpu::physical::ordinary_metal_formula_limits_preserve_partial_coverage_and_writer_errors",
        "formula_gpu::physical::ordinary_metal_table_joins_preserve_complete_answers",
        "formula_gpu::physical::ordinary_metal_series_families_match_cpu_through_the_batched_completion"
    ]);
    assert_eq!(groups[4]["tests"], formula_tests);
    let session_tests = serde_json::json!([
        "session_resources_gpu::metal_resources_preserve_independent_sessions",
        "session_resources_gpu::metal_resource_policy_refusal_preserves_reuse",
        "session_resources_gpu::metal_resources_preserve_cpu_policies",
        "session_resources_gpu::metal_observer_failure_preserves_resource_reuse",
        "session_resources_gpu::metal_formula_profiles_preserve_independent_sessions",
        "session_resources_gpu::metal_tight_sessions_preserve_complete_families",
        "session_resources_gpu::metal_general_formulas_keep_device_execution",
        "session_resources_gpu::metal_tight_refusal_preserves_pending_coverage",
        "session_resources_gpu::metal_terminal_sessions_preserve_complete_families",
        "session_resources_gpu::metal_enumeration_looks_ahead_with_the_same_family",
        "hybrid_gpu::metal_hybrid_preserves_complete_scored_families",
        "hybrid_gpu::metal_hybrid_source_failure_preserves_pending_acceptance",
        "hybrid_gpu::metal_hybrid_cancellation_stops_queued_core_models",
        "hybrid_gpu::metal_hybrid_reconstructs_only_accepted_answers"
    ]);
    assert_eq!(groups[9]["tests"], session_tests);
    let grouped_tests: Vec<_> = groups
        .iter()
        .flat_map(|group| group["tests"].as_array().unwrap().iter())
        .collect();
    assert_eq!(tests.iter().collect::<Vec<_>>(), grouped_tests);
    let scope = record["physical_scope"].as_str().unwrap();
    assert!(scope.starts_with("59 exact Metal tests: "));
    assert!(scope.contains("complete tight families, the general device route for non-tight theories, and tight work refusal before dispatch"));
    assert!(scope.contains("completed-support table joins with actual GPU candidates and complete CPU/Metal answer families"));
    assert!(scope.contains("ordinary formula CLI paths with partial coverage and writer errors"));
    // The removed closure route left no device tests behind.
    assert!(!scope.contains("closure"));
    assert!(scope.contains("grows its adaptive candidate slates during steady enumeration"));
    assert!(
        scope.contains(
            "combined language-consumer families with scored observations and optimum ties"
        )
    );
    assert!(scope.ends_with("Unlisted tests and Vulkan are not selected."));
}
#[test]
fn portable_metadata_makes_no_physical_claim() {
    let record = metadata("LLVM version 22.1.6", false).unwrap();
    assert_eq!(record["expected_physical_tests"], 0);
    assert!(record["physical_scope"].is_null());
}

#[test]
fn coverage_inputs_enforce_their_byte_ceiling() {
    let oversized = " ".repeat(coverage::MAX_INPUT_BYTES + 1);
    assert!(matches!(
        coverage::previous_revision(oversized.as_bytes()),
        Err(zetesis_maintenance::Error::Limit { .. })
    ));
    let group = coverage::selection(TABLE).unwrap().groups.remove(0);
    assert!(matches!(
        coverage::physical_result(&oversized, &group),
        Err(zetesis_maintenance::Error::Limit { .. })
    ));
    assert!(matches!(
        metadata(&oversized, false),
        Err(zetesis_maintenance::Error::Limit { .. })
    ));
}

#[test]
fn unknown_test_boundaries_cannot_hide_missing_outcomes() {
    let group = coverage::selection(TABLE).unwrap().groups.remove(0);
    let output = output(&group.tests, true).replacen(
        "adapter=fixture\nok",
        "adapter=fixture\ntest malformed boundary\nok",
        1,
    );
    assert!(coverage::physical_result(&output, &group).is_err());
}

/// The metadata under cargo-llvm-cov's `floor` of a run whose
/// `cargo llvm-cov --version` printed `banner`.
fn admission(floor: &str, banner: &str) -> Result<serde_json::Value, zetesis_maintenance::Error> {
    metadata_under(floor_of(floor), "LLVM version 22.1.6", None, banner)
}

/// The metadata under cargo-llvm-cov's `floor` refused `banner` by that floor,
/// not by another of its checks.
fn assert_refused(floor: &str, banner: &str) {
    match admission(floor, banner) {
        Ok(_) => panic!("floor {floor} admitted {banner:?}"),
        Err(error) => assert!(
            error
                .to_string()
                .starts_with("coverage requires cargo-llvm-cov "),
            "floor {floor}, banner {banner:?}: {error}"
        ),
    }
}

/// The floor itself, a later patch and a later minor release are admitted.
#[test]
fn a_cargo_llvm_cov_floor_admits_a_release_at_or_after_it() {
    for found in ["0.8.7", "0.8.8", "0.9.3"] {
        let banner = format!("cargo-llvm-cov {found}");
        if let Err(error) = admission("0.8.7", &banner) {
            panic!("{found}: {error}");
        }
    }
}

/// The last pair shows that the request's floor decides, not a release the
/// check keeps of its own.
#[test]
fn a_cargo_llvm_cov_floor_refuses_an_earlier_release() {
    for (floor, found) in [("0.8.7", "0.8.6"), ("0.8.7", "0.7.9"), ("0.8.8", "0.8.7")] {
        assert_refused(floor, &format!("cargo-llvm-cov {found}"));
    }
}

/// A later major release may change the populations the reports measure.
#[test]
fn a_cargo_llvm_cov_floor_refuses_a_later_major_release() {
    assert_refused("0.8.7", "cargo-llvm-cov 1.0.0");
}

#[test]
fn a_banner_that_names_no_cargo_llvm_cov_release_is_refused() {
    for banner in [
        "",
        "0.9.3",
        "cargo-llvm-cov",
        "cargo-llvm-cov 0.9",
        "cargo-llvm-cov v0.9.3",
        "cargo-llvm 0.9.3",
    ] {
        assert_refused("0.8.7", banner);
    }
}

#[test]
fn a_banner_with_text_after_its_release_is_refused() {
    for banner in [
        "cargo-llvm-cov 0.9.3 extra",
        "cargo-llvm-cov 0.9.3\nextra",
        "cargo-llvm-cov 0.9.3-beta",
    ] {
        assert_refused("0.8.7", banner);
    }
}

/// cargo-llvm-cov ends its one line with a newline, as 0.8.7 and 0.9.3 do.
#[test]
fn a_banner_ending_in_one_newline_is_admitted() {
    if let Err(error) = admission("0.8.7", "cargo-llvm-cov 0.9.3\n") {
        panic!("{error}");
    }
}

#[test]
fn a_banner_after_white_space_is_refused() {
    assert_refused("0.8.7", " cargo-llvm-cov 0.9.3");
}

#[test]
fn a_banner_followed_by_a_space_is_refused() {
    assert_refused("0.8.7", "cargo-llvm-cov 0.9.3 ");
}

#[test]
fn a_banner_followed_by_a_tab_is_refused() {
    assert_refused("0.8.7", "cargo-llvm-cov 0.9.3\t");
}

/// The banner is one line, so only one newline ends it.
#[test]
fn a_banner_ending_in_two_newlines_is_refused() {
    assert_refused("0.8.7", "cargo-llvm-cov 0.9.3\n\n");
}

/// No release ends its line with a carriage return.
#[test]
fn a_banner_ending_in_a_carriage_return_is_refused() {
    assert_refused("0.8.7", "cargo-llvm-cov 0.9.3\r\n");
}

/// Leading zeros count; without the bound, each would be admitted as 0.9.3.
#[test]
fn a_cargo_llvm_cov_number_of_more_than_18_digits_is_refused() {
    for banner in [
        "cargo-llvm-cov 0.0000000000000000009.3",
        "cargo-llvm-cov 0.9.0000000000000000003",
    ] {
        assert_refused("0.8.7", banner);
    }
}

/// The floor admits more than one release, so the record names the one that
/// ran, and the default filters as that release defines them.
#[test]
fn the_record_names_the_cargo_llvm_cov_release_found() {
    let record = admission("0.8.7", "cargo-llvm-cov 0.9.3\n").unwrap();
    assert_eq!(record["cargo_llvm_cov"], "0.9.3");
    assert_eq!(record["cargo_llvm_cov_observation"], "cargo-llvm-cov 0.9.3");
    assert_eq!(
        record["default_filename_filters"],
        "cargo-llvm-cov 0.9.3 src/report.rs::ignore_filename_regex"
    );
}

#[test]
fn a_cargo_llvm_cov_refusal_names_the_floor_and_the_banner() {
    let error = admission("0.8.7", "cargo-llvm-cov 0.8.6").unwrap_err();
    assert_eq!(
        error.to_string(),
        "coverage requires cargo-llvm-cov 0.8.7 or a later 0.x release; \
         found \"cargo-llvm-cov 0.8.6\""
    );
}

#[test]
fn a_selection_names_the_backend_of_its_table() {
    assert_eq!(
        coverage::selection(TABLE).unwrap().api,
        zetesis_backend::GpuApi::Metal
    );
    assert_eq!(
        coverage::selection(VULKAN_TABLE).unwrap().api,
        zetesis_backend::GpuApi::Vulkan
    );
}

#[test]
fn a_physical_stage_refuses_another_backends_selection() {
    // Each stage records its own backend's reviewed selection; another
    // backend's table would be recorded as this backend's tests.
    for (api, table) in [(GpuApi::Metal, VULKAN_TABLE), (GpuApi::Vulkan, TABLE)] {
        let physical = Physical { api, table };
        assert!(
            metadata_over("LLVM version 22.1.6", Some(physical), &floor_banner()).is_err(),
            "{api:?}"
        );
    }
}

#[test]
fn each_physical_stage_names_its_backend() {
    for (api, table) in [(GpuApi::Metal, TABLE), (GpuApi::Vulkan, VULKAN_TABLE)] {
        let physical = Physical { api, table };
        let record = metadata_over("LLVM version 22.1.6", Some(physical), &floor_banner()).unwrap();
        let label = api.label();
        assert_eq!(record["workspace_execution"], format!("portable+{label}"));
        assert_eq!(
            record["workspace_stages"],
            serde_json::json!(["portable", label])
        );
        assert_eq!(record["expected_physical_tests"], 59);
        let scope = record["physical_scope"].as_str().unwrap();
        assert!(scope.starts_with(&format!("59 exact {} tests: ", api.name())));
        assert!(scope.contains(&format!("complete CPU/{} answer families", api.name())));
    }
}

/// The workflow that runs the coverage gate.
const WORKFLOW: &str = include_str!("../../../../.github/workflows/checks.yml");
/// The tool setup guide.
const GUIDE: &str = include_str!("../../../../docs/book/reference/validation.md");
/// The contributor guide.
const CONTRIBUTING: &str = include_str!("../../../../CONTRIBUTING.md");

/// The release between `prefix` and `suffix` on the one line of `text` that
/// holds them, its white space trimmed.
fn installed_release(text: &str, prefix: &str, suffix: &str) -> Release {
    let found: Vec<&str> = text
        .lines()
        .filter_map(|line| line.trim().strip_prefix(prefix)?.strip_suffix(suffix))
        .collect();
    assert_eq!(found.len(), 1, "{prefix}RELEASE{suffix}: {found:?}");
    found[0]
        .parse()
        .unwrap_or_else(|error| panic!("{prefix}{}{suffix}: {error}", found[0]))
}

/// The workflow and the tool setup guide each install one release.
#[test]
fn each_install_of_cargo_llvm_cov_is_of_a_release_the_floor_admits() {
    for (text, prefix, suffix) in [
        (WORKFLOW, "tool: cargo-llvm-cov@", ""),
        (
            GUIDE,
            "cargo +1.100.1 install --locked --version '=",
            "' cargo-llvm-cov",
        ),
    ] {
        let installed = installed_release(text, prefix, suffix);
        assert!(
            committed_floor().admits(installed),
            "{prefix}{installed}{suffix}"
        );
    }
}

#[test]
fn the_tool_setup_names_the_cargo_llvm_cov_floor() {
    let floor = committed_floor();
    let sentence = format!(
        "Coverage requires cargo-llvm-cov {floor} or a later {}.x release",
        floor.major()
    );
    assert!(GUIDE.contains(&sentence), "{sentence}");
}

#[test]
fn contributing_names_the_cargo_llvm_cov_floor() {
    let sentence = format!(
        "Coverage requires cargo-llvm-cov {}, the floor in",
        committed_floor()
    );
    assert!(CONTRIBUTING.contains(&sentence), "{sentence}");
}

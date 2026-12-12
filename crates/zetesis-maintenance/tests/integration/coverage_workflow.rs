//! Real shell orchestration with synthetic compilers and physical-test output.
use crate::support::process as subprocess;
use subprocess::{Command, Output};
mod fixture;
use fixture::{BACKENDS, Fixture, groups_of, table_path, vulkan_groups};
use std::fs;

#[test]
fn portable_profiles_keep_the_exact_separate_schedule() {
    let f = Fixture::new();
    let result = f.coverage("gate", None, &[]);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    f.assert_complete_schedule("gate", None, "91");
}
#[test]
fn physical_profiles_keep_the_exact_separate_schedule() {
    for backend in BACKENDS {
        let f = Fixture::new();
        let result = f.coverage("gate", Some(backend), &[]);
        assert!(
            result.status.success(),
            "{backend}: {}",
            String::from_utf8_lossy(&result.stderr)
        );
        f.assert_complete_schedule("gate", Some(backend), "91");
    }
}
#[test]
fn baseline_measurements_never_apply_a_floor() {
    for backend in [None, Some("metal"), Some("vulkan")] {
        let f = Fixture::new();
        f.write("scripts/coverage-floor.txt", b"UNMEASURED\n");
        let result = f.coverage("baseline", backend, &[]);
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        f.assert_complete_schedule("baseline", backend, "UNMEASURED");
    }
}
#[test]
fn incomplete_tool_versions_cannot_reuse_success() {
    for (key, value) in [
        ("COVERAGE_TEST_CARGO_VERSION", "cargo-llvm-cov 0.8.6"),
        ("COVERAGE_TEST_LLVM_VERSION", "22.1.5"),
    ] {
        let f = Fixture::new();
        let result = f.coverage("gate", None, &[(key, value)]);
        f.assert_preflight_failure(&result);
    }
}
#[test]
fn invalid_floor_cannot_reuse_success() {
    for (mode, floor) in [("gate", "UNMEASURED"), ("baseline", "NaN")] {
        let f = Fixture::new();
        f.write("scripts/coverage-floor.txt", floor.as_bytes());
        let result = f.coverage(mode, None, &[]);
        f.assert_preflight_failure(&result);
    }
}
#[test]
fn llvm_overrides_require_both_tools() {
    for key in ["LLVM_COV", "LLVM_PROFDATA"] {
        let f = Fixture::new();
        let result = f.coverage("gate", None, &[(key, "/missing")]);
        f.assert_preflight_failure(&result);
    }
}
#[test]
fn paired_llvm_overrides_preserve_schedule() {
    let f = Fixture::new();
    let cov = f.root().join("sysroot/lib/rustlib/fake-host/bin/llvm-cov");
    let prof = f
        .root()
        .join("sysroot/lib/rustlib/fake-host/bin/llvm-profdata");
    let result = f.coverage(
        "gate",
        None,
        &[
            ("LLVM_COV", cov.to_str().unwrap()),
            ("LLVM_PROFDATA", prof.to_str().unwrap()),
        ],
    );
    assert!(result.status.success());
    f.assert_complete_schedule("gate", None, "91");
}
#[test]
fn bundled_llvm_versions_preserve_schedule() {
    let f = Fixture::new();
    let result = f.coverage(
        "gate",
        None,
        &[("COVERAGE_TEST_LLVM_VERSION", "22.1.6-rust-1.97.1-stable")],
    );
    assert!(result.status.success());
    f.assert_complete_schedule("gate", None, "91");
}
#[test]
fn omitted_physical_group_prevents_instrumentation() {
    for backend in BACKENDS {
        for group in [
            "tight",
            "relation",
            "context",
            "solve-context",
            "session-resources",
            "language-consumers",
            "cli-formula",
        ] {
            let f = Fixture::new();
            let row = groups_of(backend)
                .into_iter()
                .find(|fields| fields[0] == group)
                .unwrap()
                .join("|");
            // Remove the record from the reviewed table the stage reads,
            // including when the omitted group is the final row.
            let original = f.read(table_path(backend));
            let table = original.replacen(&format!("{row}\n"), "", 1);
            assert_ne!(table, original);
            f.write(table_path(backend), table.as_bytes());
            let result = f.coverage("gate", Some(backend), &[]);
            f.assert_preflight_failure(&result);
        }
    }
}
#[test]
fn a_stage_reading_another_backends_table_is_refused() {
    for (backend, other) in [("metal", "vulkan"), ("vulkan", "metal")] {
        let f = Fixture::new();
        let foreign = f.read(table_path(other));
        f.write(table_path(backend), foreign.as_bytes());
        let result = f.coverage("gate", Some(backend), &[]);
        f.assert_preflight_failure(&result);
    }
}
#[test]
fn every_physical_group_rejects_zero_matches() {
    for backend in BACKENDS {
        for fields in groups_of(backend) {
            let f = Fixture::new();
            let result = f.coverage(
                "gate",
                Some(backend),
                &[
                    ("COVERAGE_TEST_PHYSICAL", "empty"),
                    ("COVERAGE_TEST_PHYSICAL_GROUP", fields[0]),
                ],
            );
            assert!(!result.status.success());
            f.assert_physical_failure(backend, fields[0]);
        }
    }
}
#[test]
fn altered_physical_records_prevent_completion() {
    for mode in [
        "missing",
        "wrong-name",
        "duplicate-name",
        "ignored",
        "unreported",
        "missing-outcome",
        "failed-outcome",
        "extra-summary",
        "failed-summary",
    ] {
        for backend in BACKENDS {
            let f = Fixture::new();
            let result = f.coverage("gate", Some(backend), &[("COVERAGE_TEST_PHYSICAL", mode)]);
            assert!(!result.status.success(), "{backend} {mode}");
            f.assert_physical_failure(backend, "wgpu-lib");
        }
    }
}
#[test]
fn failed_physical_execution_preserves_its_exit_code() {
    for group in [
        "wgpu-lib",
        "relation",
        "solve-context",
        "session-resources",
        "language-consumers",
        "cli-formula",
    ] {
        for backend in BACKENDS {
            let f = Fixture::new();
            let result = f.coverage(
                "gate",
                Some(backend),
                &[
                    ("COVERAGE_TEST_PHYSICAL", "failed"),
                    ("COVERAGE_TEST_PHYSICAL_GROUP", group),
                ],
            );
            assert_eq!(result.status.code(), Some(37));
            f.assert_physical_failure(backend, group);
        }
    }
}
#[test]
fn every_instrumentation_failure_keeps_status_incomplete() {
    for phase in [
        "clean",
        "test",
        "json",
        "html",
        "build-cli-cpu:test",
        "gate",
        "build-cli-cpu:gate",
    ] {
        let f = Fixture::new();
        let result = f.coverage("gate", None, &[("COVERAGE_TEST_FAIL", phase)]);
        assert_eq!(result.status.code(), Some(37));
        f.assert_status("incomplete");
    }
}
#[test]
fn final_output_failure_keeps_coverage_incomplete() {
    for mode in ["gate", "baseline"] {
        let f = Fixture::new();
        let script = f.read("scripts/coverage.sh");
        let completion =
            "printf 'Coverage %s completed; reports: %s\\n' \"$mode\" \"$coverage_dir\"";
        assert_eq!(script.matches(completion).count(), 1);
        // Earlier tool output succeeds; only the final progress write loses stdout.
        f.write(
            "scripts/coverage.sh",
            script
                .replacen(completion, &format!("exec 1>&-\n{completion}"), 1)
                .as_bytes(),
        );
        let result = f.coverage(mode, None, &[]);
        assert!(!result.status.success());
        f.assert_status("incomplete");
        for profile in ["workspace", "cli-cpu"] {
            for report in ["coverage.json", "html/index.html"] {
                assert!(
                    f.root()
                        .join(format!("target/coverage/{profile}/{report}"))
                        .is_file()
                );
            }
        }
    }
}
#[test]
fn concurrent_run_preserves_the_existing_owner() {
    let f = Fixture::new();
    fs::create_dir(f.root().join("target/coverage/.lock")).unwrap();
    let result = f.coverage("gate", None, &[]);
    assert_eq!(result.status.code(), Some(2));
    assert_eq!(f.read("target/coverage/status.txt"), "gate-passed\n");
    assert!(f.root().join("target/coverage/.lock").is_dir());
    assert!(f.calls().is_empty());
}
#[test]
fn invalid_coverage_arguments_are_refused() {
    for args in [
        vec!["bad"],
        vec!["gate", "--bad"],
        vec!["gate", ""],
        vec!["gate", "--metal", "extra"],
        vec!["gate", "--vulkan", "extra"],
        vec!["gate", "--cpu"],
    ] {
        let f = Fixture::new();
        let result = f.command("scripts/coverage.sh").args(args).bounded_output();
        assert_eq!(result.status.code(), Some(2));
    }
}
#[test]
fn invalid_check_arguments_are_refused() {
    for args in [
        vec!["portable", "--metal"],
        vec!["portable", "--vulkan"],
        vec!["full", "--metal"],
        vec!["coverage", "--bad"],
        vec!["coverage", ""],
        vec!["coverage", "--metal", "extra"],
        vec!["coverage", "--vulkan", "extra"],
    ] {
        let f = Fixture::new();
        let result = f.command("scripts/check.sh").args(args).bounded_output();
        assert_eq!(result.status.code(), Some(2));
    }
}
#[test]
fn optional_coverage_gate_forwards_failure() {
    for backend in ["--metal", "--vulkan"] {
        let f = Fixture::new();
        f.write(
            "scripts/coverage.sh",
            b"#!/bin/sh\nprintf '<%s>\\n' \"$@\"\nexit 37\n",
        );
        let result = f
            .command("scripts/check.sh")
            .args(["coverage", backend])
            .bounded_output();
        assert_eq!(result.status.code(), Some(37));
        assert_eq!(result.stdout, format!("<gate>\n<{backend}>\n").as_bytes());
    }
}
#[test]
fn record_gate_follows_actual_lean_commands() {
    for mode in ["proofs", "full"] {
        for failure in ["", "build", "audit", "record"] {
            let f = Fixture::new();
            f.tool("bin/maintenance", "maintenance");
            f.tool("scripts/coverage.sh", "coverage.sh");
            f.tool("scripts/validate.sh", "validate.sh");
            let result = f
                .command("scripts/check.sh")
                .arg(mode)
                .env("ZETESIS_MAINTENANCE", f.root().join("bin/maintenance"))
                .env("CHECK_TEST_TRACE", f.root().join("trace"))
                .env("CHECK_TEST_FAILURE", failure)
                .bounded_output();
            assert_eq!(
                result.status.code(),
                Some(if failure.is_empty() { 0 } else { 23 }),
                "{}",
                String::from_utf8_lossy(&result.stderr)
            );
            let trace = f.read("trace");
            let lines: Vec<_> = trace.lines().collect();
            let gate = "maintenance proof-record --live-audit ";
            if matches!(failure, "build" | "audit") {
                assert!(!lines.iter().any(|line| line.starts_with(gate)));
            } else {
                let index = lines
                    .iter()
                    .position(|line| line.starts_with(gate))
                    .unwrap_or_else(|| {
                        panic!("{mode}/{failure}: missing record command in {trace}")
                    });
                assert_eq!(
                    lines.iter().filter(|line| line.starts_with(gate)).count(),
                    1
                );
                assert_eq!(
                    lines[index - 1],
                    "lake env lean -DautoImplicit=false -DwarningAsError=true Audit.lean"
                );
                if mode == "full" && failure.is_empty() {
                    assert!(
                        lines
                            .iter()
                            .position(|line| line.starts_with("coverage.sh"))
                            .unwrap()
                            > index
                    );
                } else {
                    assert!(!lines.iter().any(|line| line.starts_with("coverage.sh")));
                }
            }
        }
    }
}

#[test]
fn book_checks_retain_the_repository_toolchain() {
    let fixture = Fixture::new();
    let result = fixture
        .command("scripts/check.sh")
        .arg("book")
        .env_remove("RUSTUP_TOOLCHAIN")
        .env("CHECK_TEST_BOOK_TOOLCHAIN", "1.97.1-fake-host")
        .env("CHECK_TEST_TRACE", fixture.root().join("trace"))
        .bounded_output();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(fixture.read("trace").contains("mdbook test --library-path"));
}

#[test]
fn portable_test_campaigns_collect_target_failures() {
    let fixture = Fixture::new();
    let result = fixture
        .command("scripts/check.sh")
        .arg("portable")
        .env("CHECK_TEST_TRACE", fixture.root().join("trace"))
        .bounded_output();
    assert!(result.status.success());
    let trace = fixture.read("trace");
    let campaigns: Vec<_> = trace
        .lines()
        .filter(|line| line.starts_with("cargo test "))
        .collect();
    // Three workspace campaigns (every feature, CPU-only and the default
    // install's front), then tests and doctests for each of the two maintained
    // standalone packages.
    assert_eq!(campaigns.len(), 7);
    assert!(campaigns.iter().all(|line| line.contains("--no-fail-fast")));
    assert!(
        campaigns
            .iter()
            .any(|line| line.contains("--no-default-features --features front"))
    );
}

fn workflow_block() -> String {
    let workflow = include_str!("../../../../.github/workflows/checks.yml");
    let lines: Vec<_> = workflow.lines().collect();
    let matches: Vec<_> = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| line.trim() == "- name: Preserve the committed floor")
        .collect();
    assert_eq!(matches.len(), 1);
    let index = matches[0].0 + 1;
    assert_eq!(lines[index].trim(), "run: |");
    let mut block = String::new();
    for line in &lines[index + 1..] {
        if !line.trim().is_empty() && !line.starts_with("          ") {
            break;
        }
        block.push_str(line.strip_prefix("          ").unwrap_or(line));
        block.push('\n');
    }
    assert!(!block.trim().is_empty());
    block
}
fn git(f: &Fixture, arguments: &[&str]) -> Output {
    let hooks = f.root().join("empty-hooks");
    fs::create_dir_all(&hooks).unwrap();
    let result = Command::new("git")
        .current_dir(f.root())
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .args([
            "-c",
            &format!("core.hooksPath={}", hooks.display()),
            "-c",
            "commit.gpgsign=false",
            "-c",
            "user.name=Coverage Test",
            "-c",
            "user.email=coverage@example.invalid",
        ])
        .args(arguments)
        .bounded_output();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    result
}
#[test]
fn workflow_ratchet_preserves_the_committed_floor() {
    let block = workflow_block();
    for (previous, current, success) in [
        (None, "91", true),
        (Some("UNMEASURED"), "91", true),
        (Some("91"), "91", true),
        (Some("91"), "92", true),
        (Some("91"), "90", false),
        (Some("91"), "UNMEASURED", false),
        (Some("91"), "garbage", false),
    ] {
        let f = Fixture::new();
        git(&f, &["init", "-q", "--template="]);
        f.write("initial", b"local fixture\n");
        if let Some(floor) = previous {
            f.write("scripts/coverage-floor.txt", floor.as_bytes());
        } else {
            fs::remove_file(f.root().join("scripts/coverage-floor.txt")).unwrap();
        }
        git(&f, &["add", "initial", "scripts"]);
        git(&f, &["commit", "-qm", "local coverage-floor fixture"]);
        let commit = String::from_utf8(git(&f, &["rev-parse", "HEAD"]).stdout).unwrap();
        f.write("scripts/coverage-floor.txt", current.as_bytes());
        for event in [
            serde_json::json!({"before":commit.trim()}),
            serde_json::json!({"pull_request":{"base":{"sha":commit.trim()}}}),
        ] {
            f.write("event.json", event.to_string().as_bytes());
            let result = f
                .command("-c")
                .arg(&block)
                .env("GITHUB_EVENT_PATH", f.root().join("event.json"))
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .bounded_output();
            assert_eq!(
                result.status.success(),
                success,
                "{}",
                String::from_utf8_lossy(&result.stderr)
            );
            assert_eq!(f.read("scripts/coverage-floor.txt"), current);
        }
    }
}
#[test]
fn unreadable_existing_history_cannot_count_as_adoption() {
    let f = Fixture::new();
    f.write(
        "event.json",
        serde_json::json!({"before":"a".repeat(40)})
            .to_string()
            .as_bytes(),
    );
    f.write("bin/git",b"#!/bin/sh\ncase \"$1\" in show) exit 17;; ls-tree) printf 'tracked floor\\n';; *) exit 19;; esac\n");
    f.executable("bin/git");
    let result = f
        .command("scripts/coverage-ratchet.sh")
        .env("GITHUB_EVENT_PATH", f.root().join("event.json"))
        .bounded_output();
    assert!(!result.status.success());
}
#[test]
fn failed_history_lookup_cannot_count_as_adoption() {
    let f = Fixture::new();
    f.write(
        "event.json",
        serde_json::json!({"before":"a".repeat(40)})
            .to_string()
            .as_bytes(),
    );
    f.write("bin/git", b"#!/bin/sh\nexit 17\n");
    f.executable("bin/git");
    let result = f
        .command("scripts/coverage-ratchet.sh")
        .env("GITHUB_EVENT_PATH", f.root().join("event.json"))
        .bounded_output();
    assert_eq!(result.status.code(), Some(17));
}
#[test]
fn mock_report_parser_refuses_unsupported_feature_flags() {
    for arguments in [
        vec!["--all-features"],
        vec!["--no-default-features"],
        vec!["--features", "gpu"],
        vec!["--workspace"],
    ] {
        let result = Command::new(env!("CARGO_BIN_EXE_zetesis-maintenance-fixture"))
            .args(["cargo", "+1.97.1", "llvm-cov", "report"])
            .args(arguments)
            .bounded_output();
        assert!(!result.status.success());
        assert!(String::from_utf8_lossy(&result.stderr).contains("invalid mock report option"));
    }
}

#[test]
fn oracle_campaigns_continue_after_independent_failures() {
    const CAMPAIGNS: usize = 15;
    for (failed, failed_positions) in [
        ("", &[][..]),
        ("arithmetic_validation", &[1][..]),
        ("arithmetic_validation,formula", &[1, CAMPAIGNS][..]),
        ("projected_reference", &[3][..]),
    ] {
        let fixture = Fixture::new();
        fixture.tool("bin/maintenance", "maintenance");
        let result = fixture
            .command("scripts/check.sh")
            .arg("oracle")
            .env("CHECK_TEST_TRACE", fixture.root().join("trace"))
            .env("CHECK_TEST_ORACLE_FAILURE", failed)
            .env(
                "ZETESIS_MAINTENANCE",
                fixture.root().join("bin/maintenance"),
            )
            .bounded_output();
        assert_eq!(
            result.status.code(),
            Some(if failed.is_empty() { 0 } else { 23 })
        );
        let trace = fixture.read("trace");
        let campaigns: Vec<_> = trace
            .lines()
            .filter(|line| line.starts_with("cargo test "))
            .collect();
        assert_eq!(campaigns.len(), CAMPAIGNS);
        assert!(campaigns.iter().all(|line| line.contains("--no-fail-fast")));
        assert!(campaigns.iter().all(|line| line.contains("--show-output")));
        assert!(campaigns.iter().all(|line| !line.contains("--nocapture")));
        assert!(campaigns[0].contains(" conditional_heads:: "));
        assert!(
            campaigns[2]
                .contains("--test integration -- --ignored --show-output projected_reference::")
        );
        let records: Vec<_> = fs::read_dir(fixture.root().join("target/oracle-checks"))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect();
        assert_eq!(records.len(), 1);
        for index in 1..=CAMPAIGNS {
            let expected = if failed_positions.contains(&index) {
                "23\n"
            } else {
                "0\n"
            };
            assert_eq!(
                fs::read_to_string(records[0].join(format!("{index}.exit"))).unwrap(),
                expected
            );
            let arguments = fs::read_to_string(records[0].join(format!("{index}.argv"))).unwrap();
            assert_eq!(
                arguments.lines().collect::<Vec<_>>().join(" "),
                campaigns[index - 1]
            );
            assert!(records[0].join(format!("{index}.log")).is_file());
        }
        // Every run is checked against the campaigns' selection, failed or not.
        let records_argument = format!("--records {}", records[0].display());
        assert!(
            trace
                .lines()
                .any(|line| line.starts_with("maintenance oracle-runs --root . ")
                    && line.ends_with(&records_argument))
        );
        assert_eq!(
            fs::read_to_string(records[0].join("runs.exit")).unwrap(),
            "0\n"
        );
        assert_eq!(
            fs::read_to_string(records[0].join("status.txt")).unwrap(),
            if failed.is_empty() {
                "passed\n"
            } else {
                "failed\n"
            }
        );
    }
}

#[test]
fn a_run_its_selection_refuses_fails_the_oracle_gate() {
    let fixture = Fixture::new();
    fixture.tool("bin/maintenance", "maintenance");
    let result = fixture
        .command("scripts/check.sh")
        .arg("oracle")
        .env("CHECK_TEST_TRACE", fixture.root().join("trace"))
        .env("CHECK_TEST_FAILURE", "oracle-runs")
        .env(
            "ZETESIS_MAINTENANCE",
            fixture.root().join("bin/maintenance"),
        )
        .bounded_output();
    assert_eq!(result.status.code(), Some(23));
    let records: Vec<_> = fs::read_dir(fixture.root().join("target/oracle-checks"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    assert_eq!(records.len(), 1);
    assert_eq!(
        fs::read_to_string(records[0].join("runs.exit")).unwrap(),
        "23\n"
    );
    assert_eq!(
        fs::read_to_string(records[0].join("status.txt")).unwrap(),
        "failed\n"
    );
}

#[test]
fn oracle_setup_refusal_prevents_test_execution() {
    for defect in [
        "missing",
        "relative",
        "foreign",
        "absent-path",
        "nonexecutable",
        "version",
        "execution",
    ] {
        let fixture = Fixture::new();
        let mut command = fixture.command("scripts/check.sh");
        command
            .arg("oracle")
            .env("CHECK_TEST_TRACE", fixture.root().join("trace"));
        match defect {
            "missing" => {
                command.env_remove("CLINGO");
            }
            "relative" => {
                command.env("CLINGO", "bin/clingo");
            }
            "foreign" => {
                fixture.tool("other/clingo", "clingo");
                command.env("CLINGO", fixture.root().join("other/clingo"));
            }
            "absent-path" => {
                fixture.tool("other/clingo", "clingo");
                fs::remove_file(fixture.root().join("bin/clingo")).unwrap();
                command.env("PATH", fixture.root().join("bin"));
                command.env("CLINGO", fixture.root().join("other/clingo"));
            }
            "nonexecutable" => {
                use std::os::unix::fs::PermissionsExt;
                fs::set_permissions(
                    fixture.root().join("bin/clingo"),
                    fs::Permissions::from_mode(0o600),
                )
                .unwrap();
            }
            "version" => {
                command.env("CHECK_TEST_CLINGO_VERSION", "5.8.1");
            }
            "execution" => {
                command.env("CHECK_TEST_CLINGO_FAILURE", "version");
            }
            _ => unreachable!(),
        }
        let result = command.bounded_output();
        assert_eq!(result.status.code(), Some(2), "{defect}");
        let trace = fs::read_to_string(fixture.root().join("trace")).unwrap_or_default();
        assert!(!trace.contains("cargo test "), "{defect}: {trace}");
        assert!(!fixture.root().join("target/oracle-checks").exists());
    }
}

#[test]
fn oracle_version_refusal_names_the_pinned_release() {
    let fixture = Fixture::new();
    let pin = fixture.read("validation/clingo-version");
    let result = fixture
        .command("scripts/check.sh")
        .arg("oracle")
        .env("CHECK_TEST_TRACE", fixture.root().join("trace"))
        .env("CHECK_TEST_CLINGO_VERSION", "0.0.0")
        .bounded_output();
    assert_eq!(result.status.code(), Some(2));
    let expected = format!("Oracle checks require clingo {pin}; found clingo version 0.0.0\n");
    assert_eq!(String::from_utf8_lossy(&result.stderr), expected);
}

/// The gate reads its release from the pin file: a script that read the file
/// and then compared against a release of its own would refuse here.
#[test]
fn the_oracle_gate_accepts_the_release_its_pin_file_names() {
    let fixture = Fixture::new();
    fixture.write("validation/clingo-version", b"9.9.9");
    fixture.tool("bin/maintenance", "maintenance");
    let result = fixture
        .command("scripts/check.sh")
        .arg("oracle")
        .env("CHECK_TEST_TRACE", fixture.root().join("trace"))
        .env("CHECK_TEST_CLINGO_VERSION", "9.9.9")
        .env(
            "ZETESIS_MAINTENANCE",
            fixture.root().join("bin/maintenance"),
        )
        .bounded_output();
    assert_eq!(
        result.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(fixture.read("trace").contains("cargo test "));
}

/// A gate that accepted the repository's release beside the pin file's would
/// pass here.
#[test]
fn the_oracle_gate_refuses_a_release_its_pin_file_does_not_name() {
    let fixture = Fixture::new();
    let repository_pin = fixture.read("validation/clingo-version");
    fixture.write("validation/clingo-version", b"9.9.9");
    let result = fixture
        .command("scripts/check.sh")
        .arg("oracle")
        .env("CHECK_TEST_TRACE", fixture.root().join("trace"))
        .env("CHECK_TEST_CLINGO_VERSION", &repository_pin)
        .bounded_output();
    assert_eq!(result.status.code(), Some(2));
    let expected =
        format!("Oracle checks require clingo 9.9.9; found clingo version {repository_pin}\n");
    assert_eq!(String::from_utf8_lossy(&result.stderr), expected);
    let trace = fs::read_to_string(fixture.root().join("trace")).unwrap_or_default();
    assert!(!trace.contains("cargo test "), "{trace}");
    assert!(!fixture.root().join("target/oracle-checks").exists());
}

#[test]
fn a_missing_pin_file_stops_the_oracle_gate() {
    let fixture = Fixture::new();
    fs::remove_file(fixture.root().join("validation/clingo-version")).unwrap();
    let result = fixture
        .command("scripts/check.sh")
        .arg("oracle")
        .env("CHECK_TEST_TRACE", fixture.root().join("trace"))
        .bounded_output();
    assert_eq!(result.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&result.stderr)
            .ends_with("Oracle checks cannot read validation/clingo-version.\n")
    );
    let trace = fs::read_to_string(fixture.root().join("trace")).unwrap_or_default();
    assert!(!trace.contains("cargo test "), "{trace}");
    assert!(!fixture.root().join("target/oracle-checks").exists());
}

#[test]
fn maintenance_selects_the_repository_toolchain() {
    let fixture = Fixture::new();
    let foreign = tempfile::tempdir().unwrap();
    let script = fixture.root().join("scripts/maintenance.sh");
    let result = fixture
        .command(script.to_str().unwrap())
        .arg("proof-record")
        .current_dir(foreign.path())
        .env_remove("ZETESIS_MAINTENANCE")
        .env("RUSTUP_TOOLCHAIN", "foreign-toolchain")
        .env("CHECK_TEST_TRACE", fixture.root().join("trace"))
        .env("CHECK_TEST_EXPECT_DIRECTORY", fixture.root())
        .bounded_output();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let expected = format!(
        "cargo +1.97.1 run --quiet --locked --manifest-path {} --package zetesis-maintenance --bin zetesis-maintenance -- proof-record\n",
        fixture.root().join("Cargo.toml").display()
    );
    assert_eq!(fixture.read("trace"), expected);
}

#[test]
fn book_rustdoc_receives_only_current_artifacts() {
    let fixture = Fixture::new();
    let stale = "target/debug/deps/libzetesis_solve-stale.rlib";
    fixture.write(stale, b"stale");
    let result = fixture
        .command("scripts/check.sh")
        .arg("book")
        .env("CHECK_TEST_TRACE", fixture.root().join("trace"))
        .env("CHECK_TEST_BOOK_ARTIFACTS", "verify")
        .bounded_output();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(fixture.read(stale), "stale");
    let trace = fixture.read("trace");
    assert!(trace.contains("--target-dir target --message-format=json-render-diagnostics"));
    assert!(trace.contains("mdbook test --library-path"));
    for entry in fs::read_dir(fixture.root().join("target/book-views")).unwrap() {
        let view = entry.unwrap().path();
        assert!(view.join("artifacts.jsonl").is_file());
        assert!(!view.join("libraries").exists());
    }
}

#[test]
fn coverage_retains_both_independent_floor_failures() {
    for (failed, workspace, cpu) in [
        ("build-workspace:gate", 37, 0),
        ("build-cli-cpu:gate", 0, 37),
        ("gate", 37, 37),
    ] {
        let fixture = Fixture::new();
        let result = fixture.coverage("gate", None, &[("COVERAGE_TEST_FAIL", failed)]);
        assert_eq!(result.status.code(), Some(37));
        fixture.assert_status("incomplete");
        assert_eq!(
            fixture.read("target/coverage/floors.tsv"),
            format!("workspace\t{workspace}\ncli-cpu\t{cpu}\n")
        );
        let calls = fixture.calls();
        let floors: Vec<_> = calls
            .iter()
            .filter(|call| {
                call["args"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|arg| arg == "--fail-under-lines")
            })
            .collect();
        assert_eq!(floors.len(), 2);
        assert_eq!(floors[0]["profile"], "build-workspace");
        assert_eq!(floors[1]["profile"], "build-cli-cpu");
        for entry in floors {
            assert_eq!(entry["args"].as_array().unwrap().last().unwrap(), "91");
        }
    }
}

#[test]
fn live_audit_stderr_prevents_record_acceptance() {
    let fixture = Fixture::new();
    fixture.tool("bin/maintenance", "maintenance");
    let result = fixture
        .command("scripts/check.sh")
        .arg("proofs")
        .env(
            "ZETESIS_MAINTENANCE",
            fixture.root().join("bin/maintenance"),
        )
        .env("CHECK_TEST_TRACE", fixture.root().join("trace"))
        .env("CHECK_TEST_AUDIT_STDERR", "present")
        .bounded_output();
    assert_eq!(result.status.code(), Some(2));
    assert!(!fixture.read("trace").contains("maintenance proof-record"));
    assert!(String::from_utf8_lossy(&result.stdout).contains("synthetic unexpected Audit stderr"));
}

#[test]
fn invalid_hardware_arguments_are_refused() {
    for args in [vec!["--bad"], vec!["--metal", "extra"], vec!["vulkan"]] {
        let f = Fixture::new();
        let result = f.command("scripts/hardware.sh").args(args).bounded_output();
        assert_eq!(result.status.code(), Some(2));
    }
}

#[test]
fn hardware_qualification_publishes_each_groups_status() {
    let f = Fixture::new();
    let result = f
        .command("scripts/hardware.sh")
        .arg("--vulkan")
        .bounded_output();
    assert_eq!(result.status.code(), Some(0));
    assert_eq!(f.read("target/hardware/vulkan-status.txt"), "passed\n");
    for fields in vulkan_groups() {
        assert_eq!(
            f.read(&format!("target/hardware/vulkan-{}-status.txt", fields[0])),
            "passed\n"
        );
    }
}

#[test]
fn a_failed_hardware_group_keeps_the_qualification_incomplete() {
    // The groups before the failing one passed and are so recorded; the
    // failing one, the ones after it and the whole stay incomplete, and the
    // gate exits with the group's own code.
    let f = Fixture::new();
    let result = f
        .command("scripts/hardware.sh")
        .arg("--vulkan")
        .env("COVERAGE_TEST_PHYSICAL", "failed")
        .env("COVERAGE_TEST_PHYSICAL_GROUP", "relation")
        .bounded_output();
    assert_eq!(result.status.code(), Some(37));
    assert_eq!(f.read("target/hardware/vulkan-status.txt"), "incomplete\n");
    let mut failed = false;
    for fields in vulkan_groups() {
        failed |= fields[0] == "relation";
        let status = if failed { "incomplete\n" } else { "passed\n" };
        assert_eq!(
            f.read(&format!("target/hardware/vulkan-{}-status.txt", fields[0])),
            status,
            "{}",
            fields[0]
        );
    }
}

/// A gate that ran without checking elenctic's release would pass here.
#[test]
fn the_oracle_gate_refuses_an_elenctic_its_pin_file_does_not_name() {
    let fixture = Fixture::new();
    fixture.write("validation/elenctic-version", b"9.9.9");
    let result = fixture
        .command("scripts/check.sh")
        .arg("oracle")
        .env("CHECK_TEST_TRACE", fixture.root().join("trace"))
        .bounded_output();
    assert_eq!(result.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&result.stderr)
            .starts_with("Oracle checks require elenctic 9.9.9 with clingo "),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let trace = fs::read_to_string(fixture.root().join("trace")).unwrap_or_default();
    assert!(!trace.contains("cargo test "), "{trace}");
    assert!(!fixture.root().join("target/oracle-checks").exists());
}

//! Process-level failures cannot masquerade as a qualified corpus campaign.

use std::process::Command;

use serde_json::Value;
use zetesis_test_support::repository::root as repository;

fn command() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_zetesis-validate"));
    command.arg("--repo").arg(repository());
    command
}

#[test]
fn invalid_process_limits_and_missing_corpus_are_setup_errors() {
    for (flag, value) in [("--timeout-ms", "0"), ("--max-output-bytes", "0")] {
        let output = command().args([flag, value]).output().unwrap();
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
        assert!(
            String::from_utf8(output.stderr)
                .unwrap()
                .contains("ceilings must be positive")
        );
    }
    let directory = tempfile::tempdir().unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_zetesis-validate"))
        .arg("--repo")
        .arg(directory.path())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("corpus/batches/correctness.json")
    );
}

fn failed_campaign(reference_only: bool, report: Option<&std::path::Path>) -> std::process::Output {
    let directory = tempfile::tempdir().unwrap();
    let mut command = command();
    command
        .arg("--clingo")
        .arg(directory.path().join("absent-reference"));
    command
        .arg("--zetesis")
        .arg(directory.path().join("absent-native"));
    if reference_only {
        command.arg("--reference-only");
    }
    if let Some(path) = report {
        command.arg("--report").arg(path);
    }
    command.output().unwrap()
}

fn check_failed_report(report: &Value, mode: &str) {
    assert_eq!(report["case_count"], 94);
    assert_eq!(report["native_resource_policy"], "ordinary");
    assert_eq!(report["native_threads"], 1);
    assert!(report["native_memory_bytes"].is_null());
    assert_eq!(report["mode"], mode);
    assert_eq!(report["requested_mode_passed"], false);
    assert_eq!(report["full_native_target_passed"], false);
    assert_eq!(report["status_counts"]["reference_invocation_error"], 94);
    assert!(
        report["cases"]
            .as_array()
            .unwrap()
            .iter()
            .all(|case| case.get("native_process").is_none())
    );
}

#[test]
fn failed_campaign_keeps_machine_readable_evidence_and_failure_exit() {
    let output = failed_campaign(false, None);
    assert_eq!(output.status.code(), Some(1));
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    check_failed_report(&report, "native_full_target");
    assert!(output.stdout.ends_with(b"\n"));

    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("failure.json");
    let output = failed_campaign(true, Some(&path));
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    let report: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    check_failed_report(&report, "reference_only");
}

#[test]
fn report_write_failure_is_distinct_from_an_incomplete_campaign() {
    let directory = tempfile::tempdir().unwrap();
    let output = failed_campaign(false, Some(directory.path()));
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    let diagnostics = String::from_utf8(output.stderr).unwrap();
    assert!(diagnostics.contains("zetesis-validate: report "));
    assert!(directory.path().is_dir());
}

#[test]
fn native_hardware_options_are_user_visible_and_reject_invalid_values() {
    let help = command().arg("--help").output().unwrap();
    assert!(help.status.success());
    let help = String::from_utf8(help.stdout).unwrap();
    for flag in [
        "--native-backend",
        "--threads",
        "--native-stats",
        "--memory",
        "--time-limit",
    ] {
        assert!(help.contains(flag));
    }
    for (flag, value) in [
        ("--threads", "0"),
        ("--native-backend", "cuda"),
        ("--time-limit", "0"),
        ("--memory", "-1"),
        ("--memory", "18446744073709551616"),
    ] {
        let output = command().args([flag, value]).output().unwrap();
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
        assert!(
            String::from_utf8(output.stderr)
                .unwrap()
                .contains(if value == "-1" {
                    "unexpected argument"
                } else {
                    "invalid value"
                })
        );
    }
    let directory = tempfile::tempdir().unwrap();
    let output = command()
        .args([
            "--native-backend",
            "metal",
            "--native-oracle",
            "countermodel",
            "--threads",
            "4",
            "--memory",
            "0",
        ])
        .arg("--clingo")
        .arg(directory.path().join("absent-reference"))
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["native_backend"], "metal");
    assert_eq!(report["native_threads"], 4);
    assert_eq!(report["native_memory_bytes"], 0);
    assert_eq!(report["physical_formula_route_required"], true);
    assert_eq!(report["effective_native_stats"], true);
    assert_eq!(report["full_physical_formula_route_passed"], false);
    assert_eq!(report["full_native_answer_parity_passed"], false);
}

fn corpus_command() -> Command {
    Command::new(env!("CARGO_BIN_EXE_zetesis-corpus"))
}

#[test]
fn default_campaign_reports_its_batch_and_each_contract() {
    let output = failed_campaign(true, None);
    assert_eq!(output.status.code(), Some(1));
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    let expected = zetesis_validation::examples::load(
        &repository(),
        zetesis_validation::examples::CORRECTNESS,
        zetesis_validation::examples::Limits::default(),
    )
    .unwrap();
    assert_eq!(report["batch"], "correctness");
    assert_eq!(report["batch_sha256"], expected.batch_sha256());
    assert_eq!(report["index_sha256"], expected.index_sha256());
    for (actual, case) in report["cases"]
        .as_array()
        .unwrap()
        .iter()
        .zip(expected.cases())
    {
        assert_eq!(actual["path"], case.path());
        assert_eq!(actual["sha256"], case.source_sha256());
        assert_eq!(
            actual["contract"],
            serde_json::to_value(case.contract()).unwrap()
        );
        assert!(actual.get("reference_answer").is_none());
    }
}

#[test]
fn corpus_check_reports_what_it_verified() {
    let output = corpus_command()
        .arg("check")
        .arg(repository())
        .output()
        .unwrap();
    assert!(output.status.success());
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["integrity"], "verified");
    assert_eq!(report["entries"], 160);
    assert_eq!(report["files"], 174);
    assert_eq!(report["retired"], 98);
}

#[test]
fn a_refused_corpus_emits_no_verified_report() {
    let directory = tempfile::tempdir().unwrap();
    let program = "corpus/standalone/parity/variant-01.lp";
    let path = directory.path().join(program);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, "% @expect sat\np.\n").unwrap();
    // An empty registry, so that the unregistered program is what is refused.
    let index = r#"{"schema_version": 5, "entries": [], "included": [], "retired": []}"#;
    std::fs::write(directory.path().join("corpus/index.json"), index).unwrap();
    let output = corpus_command()
        .arg("check")
        .arg(directory.path())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8(output.stderr).unwrap().contains(program));
}

#[test]
fn removed_solver_internal_controls_are_rejected() {
    for flag in [
        "--native-batch-size",
        "--native-completion-workers",
        "--native-max-completion-scratch-bytes",
    ] {
        let output = command().args([flag, "1"]).output().unwrap();
        assert_eq!(output.status.code(), Some(2), "{flag}");
        assert!(output.stdout.is_empty());
        assert!(
            String::from_utf8(output.stderr)
                .unwrap()
                .contains("unexpected argument"),
            "{flag}"
        );
    }
}

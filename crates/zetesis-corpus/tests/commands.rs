//! The `zetesis-corpus` commands as a user runs them: exit status and the
//! report each writes.

mod common;

use std::process::Command;

use serde_json::Value;
use zetesis_test_support::repository::root as repository;

use common::repository_of;

fn corpus_command() -> Command {
    Command::new(env!("CARGO_BIN_EXE_zetesis-corpus"))
}

/// Run `zetesis-corpus check` on `directory`.
fn checked(directory: &std::path::Path) -> std::process::Output {
    corpus_command()
        .arg("check")
        .arg(directory)
        .output()
        .unwrap()
}

#[test]
fn corpus_check_reports_what_it_verified() {
    let output = checked(&repository());
    assert!(output.status.success());
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["integrity"], "verified");
    assert_eq!(report["entries"], 492);
    assert_eq!(report["files"], 609);
    assert_eq!(report["retired"], 114);
}

const COMPREHENSIVE: &str = "corpus/batches/comprehensive.json";

/// Rewrite the batch `comprehensive` of `directory` to list only `ids`.
fn list_in_comprehensive(directory: &std::path::Path, ids: &[&str]) {
    let path = directory.join(COMPREHENSIVE);
    let mut batch: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    batch["ids"] = serde_json::json!(ids);
    std::fs::write(path, batch.to_string()).unwrap();
}

/// The exit status and standard error of a `check` that writes no report.
fn refusal(directory: &std::path::Path) -> (Option<i32>, String) {
    let output = checked(directory);
    assert_eq!(output.stdout, [] as [u8; 0]);
    (
        output.status.code(),
        String::from_utf8(output.stderr).unwrap(),
    )
}

#[test]
fn check_refuses_and_names_a_live_id_missing_from_comprehensive() {
    let directory = repository_of(&[("a", "% @expect sat\np.\n"), ("b", "% @expect sat\nq.\n")]);
    list_in_comprehensive(directory.path(), &["t/a"]);
    let (status, stderr) = refusal(directory.path());
    assert_eq!(status, Some(2));
    // Only the id at fault is named, and nothing is counted beyond it.
    assert_eq!(
        stderr,
        "zetesis-corpus: corpus/batches/comprehensive.json does not list t/b; \
         it must list every live id\n"
    );
}

#[test]
fn check_refuses_a_corpus_without_the_comprehensive_batch() {
    let directory = repository_of(&[("a", "% @expect sat\np.\n")]);
    std::fs::remove_file(directory.path().join(COMPREHENSIVE)).unwrap();
    let (status, stderr) = refusal(directory.path());
    assert_eq!(status, Some(2));
    assert!(stderr.contains(COMPREHENSIVE), "{stderr}");
    assert!(stderr.contains("absent; it must list"), "{stderr}");
}

#[test]
fn check_names_ten_missing_ids_and_counts_the_rest() {
    let names: Vec<String> = (0..12).map(|n| format!("p{n:02}")).collect();
    let programs: Vec<(&str, &str)> = names
        .iter()
        .map(|name| (name.as_str(), "% @expect sat\np.\n"))
        .collect();
    let directory = repository_of(&programs);
    list_in_comprehensive(directory.path(), &[]);
    let (status, stderr) = refusal(directory.path());
    assert_eq!(status, Some(2));
    let first_ten: Vec<String> = names[..10].iter().map(|name| format!("t/{name}")).collect();
    assert_eq!(
        stderr,
        format!(
            "zetesis-corpus: {COMPREHENSIVE} does not list {} and 2 more; \
             it must list every live id\n",
            first_ten.join(", ")
        )
    );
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
    let output = checked(directory.path());
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(output.stdout, [] as [u8; 0]);
    assert!(String::from_utf8(output.stderr).unwrap().contains(program));
}

/// Run `zetesis-corpus test b --json` in `directory`: exit status and report.
fn test_batch(directory: &std::path::Path) -> (Option<i32>, Value) {
    let output = corpus_command()
        .args(["test", "b", "--json", "--root"])
        .arg(directory)
        .output()
        .unwrap();
    let report = serde_json::from_slice(&output.stdout).unwrap_or(Value::Null);
    (output.status.code(), report)
}

#[test]
fn a_batch_whose_claims_hold_passes() {
    let directory = repository_of(&[("a", "% @expect sat\n% @count 2\n{p}.\n")]);
    let (status, report) = test_batch(directory.path());
    assert_eq!(status, Some(0));
    assert_eq!(report["schema"], "zetesis-corpus-test");
    assert_eq!(report["passed"], true);
    assert_eq!(report["cases"][0]["outcome"], "passed");
    assert_eq!(report["cases"][0]["families"][0]["answer_sets"], 2);
}

#[test]
fn a_claim_that_does_not_hold_fails_the_run() {
    let directory = repository_of(&[
        ("a", "% @expect sat\n{p}.\n"),
        ("b", "% @expect sat\n% @count 3\n{p}.\n"),
    ]);
    let (status, report) = test_batch(directory.path());
    assert_eq!(status, Some(1));
    assert_eq!(report["passed"], false);
    assert_eq!(report["cases"][0]["outcome"], "passed");
    let failed = &report["cases"][1];
    assert_eq!(failed["outcome"], "failed");
    assert_eq!(
        failed["detail"],
        serde_json::json!({"line": 2, "expected": "3", "found": "2"})
    );
}

#[test]
fn a_scenario_selects_the_answer_sets_that_agree_with_it() {
    let text = "% @expect sat\n% @count 1 assuming { p }\n% @count 1 assuming { not p }\n{p}.\n";
    let directory = repository_of(&[("a", text)]);
    let (status, report) = test_batch(directory.path());
    assert_eq!(status, Some(0), "{report}");
    let scenarios: Vec<&Value> = report["cases"][0]["families"]
        .as_array()
        .unwrap()
        .iter()
        .map(|family| &family["scenario"])
        .collect();
    assert_eq!(
        scenarios,
        [
            &serde_json::json!([]),
            &serde_json::json!(["p"]),
            &serde_json::json!(["not p"])
        ]
    );
}

#[test]
fn a_clingcon_contract_is_refused() {
    let text = "% @expect sat\n% @elenctic solver clingcon\np.\n";
    let directory = repository_of(&[("a", text)]);
    let (status, report) = test_batch(directory.path());
    assert_eq!(status, Some(1));
    assert_eq!(report["cases"][0]["outcome"], "refused");
}

#[test]
fn an_existing_report_file_is_not_overwritten() {
    let directory = repository_of(&[("a", "% @expect sat\np.\n")]);
    let report = directory.path().join("report.json");
    std::fs::write(&report, "kept").unwrap();
    let output = corpus_command()
        .args(["test", "b", "--root"])
        .arg(directory.path())
        .arg("--report")
        .arg(&report)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(output.stdout, [] as [u8; 0]);
    assert_eq!(std::fs::read_to_string(&report).unwrap(), "kept");
}

#[test]
fn the_report_file_holds_the_json_report() {
    let directory = repository_of(&[("a", "% @expect sat\np.\n")]);
    let report = directory.path().join("report.json");
    let output = corpus_command()
        .args(["test", "b", "--root"])
        .arg(directory.path())
        .arg("--report")
        .arg(&report)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0));
    let written: Value = serde_json::from_slice(&std::fs::read(&report).unwrap()).unwrap();
    assert_eq!(written["cases"][0]["id"], "t/a");
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .contains("1 passed")
    );
}

#[test]
fn a_misread_contract_is_that_case_s_error() {
    let directory = repository_of(&[("a", "% @expect maybe\np.\n"), ("b", "% @expect sat\np.\n")]);
    let (status, report) = test_batch(directory.path());
    assert_eq!(status, Some(1));
    assert_eq!(report["cases"][0]["outcome"], "error");
    assert_eq!(report["cases"][1]["outcome"], "passed");
}

#[test]
fn a_program_zetesis_refuses_is_refused() {
    // A theory atom has no meaning without a theory: admission refuses it.
    let directory = repository_of(&[("a", "% @expect sat\n&diff { x - y } <= 3.\n")]);
    let (status, report) = test_batch(directory.path());
    assert_eq!(status, Some(1));
    assert_eq!(report["cases"][0]["outcome"], "refused", "{report}");
}

/// Run `zetesis-corpus check` on `directory`: its exit status.
fn check(directory: &std::path::Path) -> Option<i32> {
    checked(directory).status.code()
}

#[test]
fn check_reads_every_elenctic_claim() {
    let text =
        "% @expect sat\n% @count 1 assuming { p }\n% @query yes { q } assuming { p }\n{p}. q.\n";
    let directory = repository_of(&[("a", text)]);
    assert_eq!(check(directory.path()), Some(0));
}

#[test]
fn check_refuses_a_misread_contract() {
    let directory = repository_of(&[("a", "% @expect maybe\np.\n")]);
    assert_eq!(check(directory.path()), Some(2));
}

#[test]
fn check_refuses_a_program_without_a_contract() {
    let directory = repository_of(&[("a", "p.\n")]);
    assert_eq!(check(directory.path()), Some(2));
}

#[test]
fn a_deadline_beyond_the_clock_is_refused_before_any_case() {
    let directory = repository_of(&[("a", "% @expect sat\n{p}.\n")]);
    let batch = serde_json::json!({
        "schema_version": 2, "description": "a test batch",
        "profile": {"deadline_seconds": u64::MAX, "answer_bytes": 1_048_576},
        "ids": ["t/a"]
    });
    let path = directory.path().join("corpus/batches/b.json");
    std::fs::write(path, batch.to_string()).unwrap();
    let output = corpus_command()
        .args(["test", "b", "--root"])
        .arg(directory.path())
        .output()
        .unwrap();
    // A refusal, not a panic (101), and no case is reported.
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("deadline"));
    assert_eq!(output.stdout, [] as [u8; 0]);
}

#[test]
fn a_refused_batch_leaves_no_report_file() {
    // A mistyped batch must not leave a file that blocks the corrected run.
    let directory = repository_of(&[("a", "% @expect sat\np.\n")]);
    let report = directory.path().join("report.json");
    let run = |batch: &str| {
        corpus_command()
            .args(["test", batch, "--root"])
            .arg(directory.path())
            .arg("--report")
            .arg(&report)
            .output()
            .unwrap()
    };
    assert_eq!(run("mistyped").status.code(), Some(2));
    assert!(!report.exists());
    assert_eq!(run("b").status.code(), Some(0));
    assert!(report.exists());
}

/// Pigeonhole, 20 into 19: unsatisfiable, and far slower to prove than the
/// time an interrupt takes to arrive.
/// A case that keeps the solver busy for seconds (about 4.5 s in a debug
/// build): it enumerates 2^18 answer sets, each with an empty display.
/// zetesis solves pigeonhole programs of this size at once, so they are no
/// slow case.
const SLOW: &str = "% @expect sat\n% @count 1\n{a(1..18)}.\n#show.\n";

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn one_interrupt_cancels_the_run_and_fails_it() {
    use std::io::BufRead;
    let directory = repository_of(&[("a", "% @expect sat\np.\n"), ("b", SLOW)]);
    let mut child = corpus_command()
        .args(["test", "b", "--json", "--root"])
        .arg(directory.path())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    // The second progress line names the slow case as it starts: it is
    // running when the interrupt arrives.
    let mut stderr = std::io::BufReader::new(child.stderr.take().unwrap());
    let mut line = String::new();
    stderr.read_line(&mut line).unwrap();
    line.clear();
    stderr.read_line(&mut line).unwrap();
    assert_eq!(line.trim_end(), "[2/2] t/b");
    let signalled = Command::new("kill")
        .args(["-INT", &child.id().to_string()])
        .status()
        .unwrap();
    assert!(signalled.success());
    let output = child.wait_with_output().unwrap();
    // A cancelled run does not pass (1); 2 is kept for a failed publication.
    assert_eq!(output.status.code(), Some(1));
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["cancelled"], true);
    assert_eq!(report["passed"], false);
    // The interrupt stopped the running case; a run that ignored it would
    // finish the case or reach its deadline instead.
    assert_eq!(report["cases"][1]["outcome"], "inconclusive");
    assert_eq!(report["cases"][1]["detail"], "cancelled");
}

#[test]
fn the_report_counts_answer_sets_displays_and_shown_sets_apart() {
    // Four answer sets, four displays (the shown 1 tells two apart), two
    // shown sets (a shown number is no literal).
    let program = "% @expect sat\n% @count 2\n{a;b}. #show a/0. #show 1 : b.\n";
    let directory = repository_of(&[("a", program)]);
    let (status, report) = test_batch(directory.path());
    assert_eq!(status, Some(0));
    let family = &report["cases"][0]["families"][0];
    assert_eq!(family["answer_sets"], 4);
    assert_eq!(family["displays"], 4);
    assert_eq!(family["shown_sets"], 2);
}

#[test]
fn progress_names_each_case_as_it_starts_and_the_table_each_once() {
    let directory = repository_of(&[("a", "% @expect sat\np.\n"), ("b", "% @expect sat\nq.\n")]);
    let output = corpus_command()
        .args(["test", "b", "--root"])
        .arg(directory.path())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0));
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert_eq!(
        stderr.lines().collect::<Vec<_>>(),
        ["[1/2] t/a", "[2/2] t/b"]
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_eq!(stdout.matches("t/a").count(), 1);
}

#[test]
fn the_report_lists_each_case_file_with_its_digest() {
    let directory = repository_of(&[("a", "% @expect sat\np.\n")]);
    let (_, report) = test_batch(directory.path());
    let files = &report["cases"][0]["files"];
    assert_eq!(files[0]["path"], "corpus/standalone/t/a.lp");
    assert_eq!(files[0]["sha256"].as_str().map(str::len), Some(64));
}

#[test]
fn a_family_without_answer_sets_is_reported_unsatisfiable() {
    let directory = repository_of(&[("a", "% @expect unsat\na. :- a.\n")]);
    let (status, report) = test_batch(directory.path());
    assert_eq!(status, Some(0));
    assert_eq!(report["cases"][0]["families"][0]["satisfiable"], false);
}

#[test]
fn an_optimal_family_is_reported_optimal() {
    let program = "% @expect sat\n% @count optimal 1\n{a}. #minimize { 1 : a }.\n";
    let directory = repository_of(&[("a", program)]);
    let (status, report) = test_batch(directory.path());
    assert_eq!(status, Some(0));
    assert_eq!(report["cases"][0]["families"][0]["optimal"], true);
}

#[test]
fn a_report_path_without_a_directory_is_written_in_the_current_one() {
    let directory = repository_of(&[("a", "% @expect sat\np.\n")]);
    let status = corpus_command()
        .current_dir(directory.path())
        .args(["test", "b", "--report", "report.json", "--root", "."])
        .status()
        .unwrap();
    assert_eq!(status.code(), Some(0));
    assert!(directory.path().join("report.json").is_file());
}

#[test]
fn add_registers_a_program_and_reports_its_id() {
    let directory = repository_of(&[]);
    let program = "corpus/standalone/t/new.lp";
    std::fs::write(directory.path().join(program), "% @expect sat\np.\n").unwrap();
    let output = corpus_command()
        .args(["add", program, "--kind", "authored", "--root"])
        .arg(directory.path())
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["program"], program);
    let id = report["id"].as_str().unwrap();
    let index = std::fs::read_to_string(directory.path().join("corpus/index.json")).unwrap();
    let index: Value = serde_json::from_str(&index).unwrap();
    assert_eq!(index["entries"][0]["id"], id);
}

/// Run `zetesis-corpus add` on a new program in a fresh repository: the
/// repository, the exit status, standard output and standard error.
fn add_new(options: &[&str]) -> (tempfile::TempDir, Option<i32>, String, String) {
    let directory = repository_of(&[]);
    let program = "corpus/standalone/t/new.lp";
    std::fs::write(directory.path().join(program), "% @expect sat\np.\n").unwrap();
    let output = corpus_command()
        .args(["add", program])
        .args(options)
        .arg("--root")
        .arg(directory.path())
        .output()
        .unwrap();
    let text = |bytes: Vec<u8>| String::from_utf8(bytes).unwrap();
    (
        directory,
        output.status.code(),
        text(output.stdout),
        text(output.stderr),
    )
}

#[test]
fn a_generated_program_is_registered_with_its_generator() {
    let (directory, code, _, stderr) = add_new(&["--kind", "generated", "--generator", "g at 1"]);
    assert_eq!(code, Some(0), "{stderr}");
    let index = std::fs::read_to_string(directory.path().join("corpus/index.json")).unwrap();
    let index: Value = serde_json::from_str(&index).unwrap();
    let origin = &index["entries"][0]["origin"];
    assert_eq!(origin["kind"], "generated");
    assert_eq!(origin["generator"], "g at 1");
}

#[test]
fn a_taken_program_without_its_upstream_is_refused() {
    let (_, code, stdout, stderr) = add_new(&["--kind", "taken"]);
    assert_eq!(code, Some(2), "a handled refusal, not a panic");
    assert_eq!(stdout, "");
    assert!(
        stderr.contains("--upstream is required for this --kind"),
        "{stderr}"
    );
}

#[test]
fn an_edit_of_an_authored_program_is_refused() {
    let (_, code, stdout, stderr) = add_new(&["--kind", "authored", "--edit", "e"]);
    assert_eq!(code, Some(2), "a handled refusal, not a panic");
    assert_eq!(stdout, "");
    assert!(
        stderr.contains("--edit applies to a taken program only"),
        "{stderr}"
    );
}

#[test]
fn a_taken_program_is_registered_with_its_source_and_edits() {
    let directory = repository_of(&[]);
    let licence = "corpus/licenses/x.LICENSE";
    std::fs::create_dir_all(directory.path().join("corpus/licenses")).unwrap();
    std::fs::write(directory.path().join(licence), "licence\n").unwrap();
    let digest = "0".repeat(64);
    let program = "corpus/standalone/t/new.lp";
    std::fs::write(directory.path().join(program), "% @expect sat\np.\n").unwrap();
    let output = corpus_command()
        .args(["add", program, "--kind", "taken", "--upstream", "u"])
        .args(["--revision", "r", "--source-path", "s.lp"])
        .args(["--license", licence, "--taken-sha256", &digest])
        .args(["--edit", "e", "--root"])
        .arg(directory.path())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let index = std::fs::read_to_string(directory.path().join("corpus/index.json")).unwrap();
    let index: Value = serde_json::from_str(&index).unwrap();
    let origin = &index["entries"][0]["origin"];
    assert_eq!(origin["kind"], "taken");
    assert_eq!(origin["source"]["upstream"], "u");
    assert_eq!(origin["source"]["revision"], "r");
    assert_eq!(origin["source"]["path"], "s.lp");
    assert_eq!(origin["source"]["license"], licence);
    assert_eq!(origin["source"]["taken_sha256"], digest);
    assert_eq!(origin["source"]["edits"], serde_json::json!(["e"]));
}

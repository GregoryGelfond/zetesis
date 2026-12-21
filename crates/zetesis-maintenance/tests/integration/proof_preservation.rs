//! Synthetic record pairs for the comparison of two commits' proof records.
//!
//! Each case states the two records as theorem names with their axioms, so a
//! reader sees what the later record keeps or loses. No Lean runs here.
#[cfg(any(target_os = "linux", target_os = "macos"))]
use crate::support::process::Command;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::fmt::Write as _;
use zetesis_maintenance::proofs::preservation::{
    Allowances, Loss, Preserved, Record, Verdict, preserved,
};

/// One commit's two record files, rendered from theorem names and axioms.
struct Files {
    index: Vec<u8>,
    audit: Vec<u8>,
}
impl Files {
    /// An index and an audit that agree on `theorems`, each at source line `line`.
    fn at_line(theorems: &[(&str, &[&str])], line: usize) -> Self {
        let entries: Vec<Value> = theorems
            .iter()
            .map(|(name, _)| json!({"name": name, "file": "Zetesis/A.lean", "line": line}))
            .collect();
        let mut audit = String::new();
        for (name, axioms) in theorems {
            if axioms.is_empty() {
                writeln!(audit, "'{name}' does not depend on any axioms").unwrap();
            } else {
                writeln!(
                    audit,
                    "'{name}' depends on axioms: [{}]",
                    axioms.join(",\n ")
                )
                .unwrap();
            }
        }
        Self {
            index: serde_json::to_vec(&entries).unwrap(),
            audit: audit.into_bytes(),
        }
    }
    fn of(theorems: &[(&str, &[&str])]) -> Self {
        Self::at_line(theorems, 1)
    }
    fn record(&self) -> Record<'_> {
        Record {
            index: &self.index,
            audit: &self.audit,
        }
    }
}

/// An audit of [`earlier`]'s theorems that prints `Zetesis.A.plain` twice, with
/// different axioms.
const AUDITED_TWICE: &str = "'Zetesis.A.plain' depends on axioms: [Classical.choice]\n\
    'Zetesis.A.plain' does not depend on any axioms\n\
    'Zetesis.A.extensional' depends on axioms: [propext]\n";

/// No axiom.
const NONE: &[&str] = &[];
/// The theorems renamed to one later name in the case of a large group.
const GROUP: usize = 64;

/// The earlier record of the cases that state none: one theorem without
/// axioms, one with one.
fn earlier() -> Files {
    Files::of(&[
        ("Zetesis.A.plain", &[]),
        ("Zetesis.A.extensional", &["propext"]),
    ])
}
/// Compare two records under a rename map and an exception list.
fn compare_records(
    earlier: &Files,
    later: &Files,
    renames: &Value,
    exceptions: &Value,
) -> Result<Verdict, zetesis_maintenance::Error> {
    preserved(
        earlier.record(),
        later.record(),
        Allowances {
            renames: renames.to_string().as_bytes(),
            exceptions: exceptions.to_string().as_bytes(),
        },
    )
}
/// Compare `later` with [`earlier`] under a rename map and an exception list.
fn compare(
    later: &Files,
    renames: &Value,
    exceptions: &Value,
) -> Result<Verdict, zetesis_maintenance::Error> {
    compare_records(&earlier(), later, renames, exceptions)
}
/// [`earlier`] with `audit` for its audit.
fn earlier_with_audit(audit: &str) -> Files {
    Files {
        audit: audit.as_bytes().to_vec(),
        ..earlier()
    }
}
/// The refusal of a later record that is [`earlier`] with `audit` for its
/// audit.
fn refusal_with_later_audit(audit: &str) -> String {
    refusal(compare_plainly(&earlier_with_audit(audit)))
}
/// Compare [`earlier`] with itself under a rename map.
fn compare_unchanged(renames: &Value) -> Verdict {
    compare(&earlier(), renames, &json!([])).unwrap()
}
/// Compare with an empty rename map and an empty exception list.
fn compare_plainly(later: &Files) -> Result<Verdict, zetesis_maintenance::Error> {
    compare(later, &json!({}), &json!([]))
}
/// The refusal of malformed input, as text.
fn refusal(result: Result<Verdict, zetesis_maintenance::Error>) -> String {
    result.unwrap_err().to_string()
}
fn kept(theorems: usize, renamed: usize, excepted: usize) -> Verdict {
    Verdict::Preserved(Preserved {
        theorems,
        renamed,
        excepted,
    })
}
fn absent(theorem: &str, last: Option<&str>) -> Loss {
    Loss::Absent {
        theorem: theorem.into(),
        last: last.map(str::to_owned),
    }
}
fn names(names: &[&str]) -> BTreeSet<String> {
    names.iter().copied().map(str::to_owned).collect()
}
/// The loss of the theorems `renamed` to `present`, a name an earlier
/// theorem has when `held`.
fn shared(present: &str, held: bool, renamed: &[&str]) -> Loss {
    Loss::Shared {
        present: present.into(),
        held,
        renamed: names(renamed),
    }
}
fn gained(theorem: &str, present: &str, axioms: &[&str]) -> Loss {
    Loss::Axioms {
        theorem: theorem.into(),
        present: present.into(),
        gained: names(axioms),
    }
}

#[test]
fn an_identical_record_preserves_every_theorem() {
    assert_eq!(compare_plainly(&earlier()).unwrap(), kept(2, 0, 0));
}
#[test]
fn an_added_theorem_loses_nothing() {
    let later = Files::of(&[
        ("Zetesis.A.plain", &[]),
        ("Zetesis.A.extensional", &["propext"]),
        ("Zetesis.B.new", &["Classical.choice"]),
    ]);
    assert_eq!(compare_plainly(&later).unwrap(), kept(2, 0, 0));
}
#[test]
fn a_moved_declaration_loses_nothing() {
    let later = Files::at_line(
        &[
            ("Zetesis.A.plain", &[]),
            ("Zetesis.A.extensional", &["propext"]),
        ],
        40,
    );
    assert_eq!(compare_plainly(&later).unwrap(), kept(2, 0, 0));
}
#[test]
fn a_removed_theorem_is_lost_by_name() {
    let later = Files::of(&[("Zetesis.A.extensional", &["propext"])]);
    assert_eq!(
        compare_plainly(&later).unwrap(),
        Verdict::Lost(vec![absent("Zetesis.A.plain", None)])
    );
}
#[test]
fn a_mapped_rename_preserves_the_theorem() {
    let later = Files::of(&[
        ("Zetesis.A.simple", &[]),
        ("Zetesis.A.extensional", &["propext"]),
    ]);
    let renames = json!({"Zetesis.A.plain": "Zetesis.A.simple"});
    assert_eq!(
        compare(&later, &renames, &json!([])).unwrap(),
        kept(2, 1, 0)
    );
}
#[test]
fn successive_renames_reach_the_present_name() {
    let later = Files::of(&[
        ("Zetesis.A.direct", &[]),
        ("Zetesis.A.extensional", &["propext"]),
    ]);
    let renames = json!({
        "Zetesis.A.plain": "Zetesis.A.simple",
        "Zetesis.A.simple": "Zetesis.A.direct"
    });
    assert_eq!(
        compare(&later, &renames, &json!([])).unwrap(),
        kept(2, 1, 0)
    );
}
#[test]
fn a_rename_to_an_absent_name_is_a_loss() {
    let later = Files::of(&[("Zetesis.A.extensional", &["propext"])]);
    let renames = json!({"Zetesis.A.plain": "Zetesis.A.simple"});
    assert_eq!(
        compare(&later, &renames, &json!([])).unwrap(),
        Verdict::Lost(vec![absent("Zetesis.A.plain", Some("Zetesis.A.simple"))])
    );
}
#[test]
fn renames_that_return_to_a_lost_name_are_a_loss() {
    let later = Files::of(&[("Zetesis.A.extensional", &["propext"])]);
    let renames = json!({
        "Zetesis.A.plain": "Zetesis.A.simple",
        "Zetesis.A.simple": "Zetesis.A.plain"
    });
    // The walk is bounded by the map's length and ends where it began.
    assert_eq!(
        compare(&later, &renames, &json!([])).unwrap(),
        Verdict::Lost(vec![absent("Zetesis.A.plain", Some("Zetesis.A.plain"))])
    );
}
#[test]
fn a_rename_onto_a_kept_theorem_is_a_loss() {
    // The later record holds one theorem; two earlier theorems would be it.
    let later = Files::of(&[("Zetesis.A.plain", &[])]);
    let renames = json!({"Zetesis.A.extensional": "Zetesis.A.plain"});
    assert_eq!(
        compare(&later, &renames, &json!([])).unwrap(),
        Verdict::Lost(vec![shared(
            "Zetesis.A.plain",
            true,
            &["Zetesis.A.extensional"]
        )])
    );
}
#[test]
fn two_renames_to_one_name_lose_both_theorems() {
    // The records do not say which of the two the one later theorem is.
    let later = Files::of(&[("Zetesis.A.merged", &[])]);
    let renames = json!({
        "Zetesis.A.plain": "Zetesis.A.merged",
        "Zetesis.A.extensional": "Zetesis.A.merged"
    });
    assert_eq!(
        compare(&later, &renames, &json!([])).unwrap(),
        Verdict::Lost(vec![shared(
            "Zetesis.A.merged",
            false,
            &["Zetesis.A.extensional", "Zetesis.A.plain"]
        )])
    );
}
#[test]
fn a_shared_name_is_the_loss_whatever_its_axioms() {
    // As `extensional`, `plain` would also gain `propext`: one loss is named.
    let later = Files::of(&[("Zetesis.A.extensional", &["propext"])]);
    let renames = json!({"Zetesis.A.plain": "Zetesis.A.extensional"});
    assert_eq!(
        compare(&later, &renames, &json!([])).unwrap(),
        Verdict::Lost(vec![shared(
            "Zetesis.A.extensional",
            true,
            &["Zetesis.A.plain"]
        )])
    );
}
#[test]
fn renames_of_many_theorems_to_one_name_are_one_loss() {
    // The loss holds each name of the group once, where a loss for each
    // theorem would hold every other name of the group again.
    let names: Vec<String> = (0..GROUP)
        .map(|index| format!("Zetesis.A.t{index}"))
        .collect();
    let theorems: Vec<(&str, &[&str])> = names.iter().map(|name| (name.as_str(), NONE)).collect();
    let renames: serde_json::Map<String, Value> = names
        .iter()
        .map(|name| (name.clone(), json!("Zetesis.A.merged")))
        .collect();
    let later = Files::of(&[("Zetesis.A.merged", NONE)]);
    assert_eq!(
        compare_records(
            &Files::of(&theorems),
            &later,
            &Value::Object(renames),
            &json!([]),
        )
        .unwrap(),
        Verdict::Lost(vec![Loss::Shared {
            present: "Zetesis.A.merged".into(),
            held: false,
            renamed: names.into_iter().collect(),
        }])
    );
}
#[test]
fn a_group_is_reported_at_its_first_theorem() {
    // `plain` comes between the two theorems renamed to `merged`.
    let earlier = Files::of(&[
        ("Zetesis.A.alpha", NONE),
        ("Zetesis.A.plain", NONE),
        ("Zetesis.A.zeta", NONE),
    ]);
    let later = Files::of(&[("Zetesis.A.merged", NONE)]);
    let renames = json!({
        "Zetesis.A.alpha": "Zetesis.A.merged",
        "Zetesis.A.zeta": "Zetesis.A.merged"
    });
    assert_eq!(
        compare_records(&earlier, &later, &renames, &json!([])).unwrap(),
        Verdict::Lost(vec![
            shared(
                "Zetesis.A.merged",
                false,
                &["Zetesis.A.alpha", "Zetesis.A.zeta"]
            ),
            absent("Zetesis.A.plain", None),
        ])
    );
}
#[test]
fn a_rename_of_no_earlier_theorem_takes_no_name() {
    let renames = json!({"Zetesis.A.older": "Zetesis.A.plain"});
    assert_eq!(compare_unchanged(&renames), kept(2, 0, 0));
}
#[test]
fn an_unused_rename_of_a_present_theorem_takes_no_name() {
    let renames = json!({"Zetesis.A.plain": "Zetesis.A.extensional"});
    assert_eq!(compare_unchanged(&renames), kept(2, 0, 0));
}
#[test]
fn a_dropped_axiom_preserves_the_theorem() {
    let later = Files::of(&[("Zetesis.A.plain", &[]), ("Zetesis.A.extensional", &[])]);
    assert_eq!(compare_plainly(&later).unwrap(), kept(2, 0, 0));
}
#[test]
fn an_added_axiom_is_a_loss_of_its_theorem() {
    let later = Files::of(&[
        ("Zetesis.A.plain", &["Quot.sound", "propext"]),
        ("Zetesis.A.extensional", &["propext"]),
    ]);
    assert_eq!(
        compare_plainly(&later).unwrap(),
        Verdict::Lost(vec![gained(
            "Zetesis.A.plain",
            "Zetesis.A.plain",
            &["Quot.sound", "propext"]
        )])
    );
}
#[test]
fn a_renamed_theorem_keeps_its_axiom_bound() {
    let later = Files::of(&[
        ("Zetesis.A.simple", &["propext"]),
        ("Zetesis.A.extensional", &["propext"]),
    ]);
    let renames = json!({"Zetesis.A.plain": "Zetesis.A.simple"});
    assert_eq!(
        compare(&later, &renames, &json!([])).unwrap(),
        Verdict::Lost(vec![gained(
            "Zetesis.A.plain",
            "Zetesis.A.simple",
            &["propext"]
        )])
    );
}
#[test]
fn a_reasoned_exception_admits_its_axioms() {
    let later = Files::of(&[
        ("Zetesis.A.plain", &["propext"]),
        ("Zetesis.A.extensional", &["propext"]),
    ]);
    let exceptions = json!([{
        "name": "Zetesis.A.plain",
        "axioms": ["propext"],
        "reason": "Now an instance of the general closure law."
    }]);
    assert_eq!(
        compare(&later, &json!({}), &exceptions).unwrap(),
        kept(2, 0, 1)
    );
}
#[test]
fn an_exception_admits_no_further_axiom() {
    let later = Files::of(&[
        ("Zetesis.A.plain", &["Classical.choice", "propext"]),
        ("Zetesis.A.extensional", &["propext"]),
    ]);
    let exceptions = json!([{
        "name": "Zetesis.A.plain",
        "axioms": ["propext"],
        "reason": "Now an instance of the general closure law."
    }]);
    assert_eq!(
        compare(&later, &json!({}), &exceptions).unwrap(),
        Verdict::Lost(vec![gained(
            "Zetesis.A.plain",
            "Zetesis.A.plain",
            &["Classical.choice"]
        )])
    );
}
#[test]
fn an_unused_exception_is_not_counted() {
    let exceptions = json!([{
        "name": "Zetesis.A.plain",
        "axioms": ["propext"],
        "reason": "Admitted against an older record."
    }]);
    assert_eq!(
        compare(&earlier(), &json!({}), &exceptions).unwrap(),
        kept(2, 0, 0)
    );
}
#[test]
fn an_exception_without_a_reason_is_refused() {
    let exceptions = json!([{"name": "Zetesis.A.plain", "axioms": ["propext"], "reason": " "}]);
    assert_eq!(
        refusal(compare(&earlier(), &json!({}), &exceptions)),
        "axiom exception without a reason: Zetesis.A.plain"
    );
}
#[test]
fn an_exception_without_an_axiom_is_refused() {
    let exceptions = json!([{"name": "Zetesis.A.plain", "axioms": [], "reason": "Old."}]);
    assert_eq!(
        refusal(compare(&earlier(), &json!({}), &exceptions)),
        "axiom exception without an axiom: Zetesis.A.plain"
    );
}
#[test]
fn an_exception_for_an_absent_theorem_is_refused() {
    let exceptions = json!([{"name": "Zetesis.A.gone", "axioms": ["propext"], "reason": "Old."}]);
    assert_eq!(
        refusal(compare(&earlier(), &json!({}), &exceptions)),
        "axiom exception for a theorem the later record lacks: Zetesis.A.gone"
    );
}
#[test]
fn a_second_exception_for_one_theorem_is_refused() {
    let exception = json!({"name": "Zetesis.A.plain", "axioms": ["propext"], "reason": "Once."});
    let exceptions = json!([exception, exception]);
    assert_eq!(
        refusal(compare(&earlier(), &json!({}), &exceptions)),
        "repeated axiom exception: Zetesis.A.plain"
    );
}
#[test]
fn every_loss_is_reported_in_one_verdict() {
    let later = Files::of(&[("Zetesis.A.extensional", &["Quot.sound", "propext"])]);
    assert_eq!(
        compare_plainly(&later).unwrap(),
        Verdict::Lost(vec![
            gained(
                "Zetesis.A.extensional",
                "Zetesis.A.extensional",
                &["Quot.sound"]
            ),
            absent("Zetesis.A.plain", None),
        ])
    );
}
#[test]
fn an_indexed_theorem_without_an_audit_entry_is_refused() {
    assert_eq!(
        refusal_with_later_audit("'Zetesis.A.plain' does not depend on any axioms\n"),
        "later record: index and audit name different theorems"
    );
}
#[test]
fn a_theorem_audited_twice_in_the_later_record_is_refused() {
    // The two entries disagree; keeping the last would hide the axiom.
    assert_eq!(
        refusal_with_later_audit(AUDITED_TWICE),
        "later record: repeated theorem in the audit: Zetesis.A.plain"
    );
}
#[test]
fn a_theorem_audited_twice_in_the_earlier_record_is_refused() {
    // The two entries disagree; keeping the last would admit the later axiom.
    let before = earlier_with_audit(
        "'Zetesis.A.plain' does not depend on any axioms\n\
         'Zetesis.A.plain' depends on axioms: [Classical.choice]\n\
         'Zetesis.A.extensional' depends on axioms: [propext]\n",
    );
    let later = Files::of(&[
        ("Zetesis.A.plain", &["Classical.choice"]),
        ("Zetesis.A.extensional", &["propext"]),
    ]);
    assert_eq!(
        refusal(compare_records(&before, &later, &json!({}), &json!([]))),
        "earlier record: repeated theorem in the audit: Zetesis.A.plain"
    );
}
#[test]
fn a_theorem_indexed_twice_is_refused_by_name() {
    let mut later = earlier();
    let plain = json!({"name": "Zetesis.A.plain", "file": "Zetesis/A.lean", "line": 1});
    let extensional = json!({"name": "Zetesis.A.extensional", "file": "Zetesis/A.lean", "line": 1});
    later.index = serde_json::to_vec(&json!([plain, plain, extensional])).unwrap();
    assert_eq!(
        refusal(compare_plainly(&later)),
        "later record: repeated theorem in the index: Zetesis.A.plain"
    );
}
#[test]
fn a_retired_name_renamed_twice_is_refused() {
    let refused = refusal(preserved(
        earlier().record(),
        earlier().record(),
        Allowances {
            renames:
                br#"{"Zetesis.A.plain": "Zetesis.A.simple", "Zetesis.A.plain": "Zetesis.A.direct"}"#,
            exceptions: b"[]",
        },
    ));
    assert!(
        refused.starts_with("duplicate JSON key: Zetesis.A.plain"),
        "{refused}"
    );
}
#[test]
fn unexpected_audit_text_is_refused() {
    let mut later = earlier();
    later.audit.extend_from_slice(b"error: unknown constant\n");
    assert_eq!(
        refusal(compare_plainly(&later)),
        "unexpected trailing axiom audit output"
    );
}
/// An audit of [`earlier`]'s theorems with `list` between the brackets of
/// the axioms of `Zetesis.A.extensional`.
fn audit_listing(list: &str) -> String {
    format!(
        "'Zetesis.A.plain' does not depend on any axioms\n\
         'Zetesis.A.extensional' depends on axioms: [{list}]\n"
    )
}
#[test]
fn an_empty_axiom_name_is_refused_by_its_theorem() {
    // Read as a name, the empty field would be an axiom that the later
    // record drops, and the comparison would pass.
    let before = earlier_with_audit(&audit_listing("propext,"));
    assert_eq!(
        refusal(compare_records(&before, &earlier(), &json!({}), &json!([]))),
        "malformed axiom list for Zetesis.A.extensional"
    );
}
#[test]
fn a_field_that_is_not_an_axiom_name_is_refused() {
    for list in [
        ",propext",
        "propext,,Quot.sound",
        "prop ext",
        "propext;Quot.sound",
    ] {
        assert_eq!(
            refusal_with_later_audit(&audit_listing(list)),
            "malformed axiom list for Zetesis.A.extensional",
            "[{list}]"
        );
    }
}
#[test]
fn an_empty_axiom_list_is_refused() {
    // Lean prints a theorem without axioms as not depending on any.
    assert_eq!(
        refusal_with_later_audit(&audit_listing("")),
        "malformed axiom list for Zetesis.A.extensional"
    );
}
#[test]
fn a_wrapped_axiom_list_reads_as_its_names() {
    // Lean breaks a long list after its commas, as `Files` writes it.
    let wrapped = Files::of(&[("Zetesis.A.plain", &["propext", "Quot.sound"])]);
    let flat = Files {
        audit: b"'Zetesis.A.plain' depends on axioms: [propext, Quot.sound]\n".to_vec(),
        ..Files::of(&[("Zetesis.A.plain", &["propext", "Quot.sound"])])
    };
    assert_eq!(
        compare_records(&wrapped, &flat, &json!({}), &json!([])).unwrap(),
        kept(1, 0, 0)
    );
}

#[test]
fn an_absent_theorem_reads_as_having_no_rename() {
    assert_eq!(
        absent("Zetesis.A.plain", None).to_string(),
        "Zetesis.A.plain: absent, with no rename"
    );
}
#[test]
fn a_renamed_absent_theorem_reads_with_its_last_name() {
    assert_eq!(
        absent("Zetesis.A.plain", Some("Zetesis.A.simple")).to_string(),
        "Zetesis.A.plain: renamed to Zetesis.A.simple, which is absent"
    );
}
#[test]
fn a_shared_name_reads_with_the_theorems_renamed_to_it() {
    assert_eq!(
        shared(
            "Zetesis.A.merged",
            false,
            &["Zetesis.A.simple", "Zetesis.A.extensional"]
        )
        .to_string(),
        "Zetesis.A.extensional, Zetesis.A.simple: renamed to Zetesis.A.merged, \
         which is the later name of each"
    );
}
#[test]
fn a_held_name_reads_as_an_earlier_theorems_name() {
    assert_eq!(
        shared("Zetesis.A.plain", true, &["Zetesis.A.extensional"]).to_string(),
        "Zetesis.A.extensional: renamed to Zetesis.A.plain, \
         which is also an earlier theorem's name"
    );
}
#[test]
fn gained_axioms_read_in_order_after_the_theorem() {
    assert_eq!(
        gained(
            "Zetesis.A.plain",
            "Zetesis.A.plain",
            &["propext", "Quot.sound"]
        )
        .to_string(),
        "Zetesis.A.plain: gains axioms Quot.sound, propext"
    );
}
#[test]
fn a_renamed_theorem_with_gained_axioms_reads_with_both_names() {
    assert_eq!(
        gained("Zetesis.A.plain", "Zetesis.A.simple", &["propext"]).to_string(),
        "Zetesis.A.plain: as Zetesis.A.simple, gains axioms propext"
    );
}

/// Write the six inputs of the comparison of `earlier` with `later` under
/// `renames`, with no exception, and run the command on them.
#[cfg(any(target_os = "linux", target_os = "macos"))]
fn run_comparison(
    earlier: &Files,
    later: &Files,
    renames: &Value,
) -> crate::support::process::Output {
    let directory = tempfile::tempdir().unwrap();
    let renames = renames.to_string();
    let inputs: [(&str, &[u8]); 6] = [
        ("earlier-index", &earlier.index),
        ("earlier-audit", &earlier.audit),
        ("later-index", &later.index),
        ("later-audit", &later.audit),
        ("renames", renames.as_bytes()),
        ("exceptions", b"[]"),
    ];
    let mut command = Command::new(env!("CARGO_BIN_EXE_zetesis-maintenance"));
    command.arg("proof-preserved");
    for (name, bytes) in inputs {
        let path = directory.path().join(name);
        std::fs::write(&path, bytes).unwrap();
        command.arg(format!("--{name}")).arg(path);
    }
    command.bounded_output()
}
/// Run the command on [`earlier`] and `later`, with no rename.
#[cfg(any(target_os = "linux", target_os = "macos"))]
fn run_command(later: &Files) -> crate::support::process::Output {
    run_comparison(&earlier(), later, &json!({}))
}
#[test]
#[cfg(any(target_os = "linux", target_os = "macos"))]
fn the_command_prints_the_preserved_count() {
    let result = run_command(&earlier());
    assert!(result.status.success());
    assert_eq!(
        String::from_utf8(result.stdout).unwrap(),
        "Proof preservation: PASS: 2 theorems kept; 0 by rename; 0 by axiom exception\n"
    );
}
/// What a run prints to standard error when it fails with status 1 and
/// prints nothing to standard output.
#[cfg(any(target_os = "linux", target_os = "macos"))]
#[track_caller]
fn failure(result: crate::support::process::Output) -> String {
    assert_eq!(result.status.code(), Some(1));
    assert_eq!(result.stdout, [] as [u8; 0]);
    String::from_utf8(result.stderr).unwrap()
}
#[test]
#[cfg(any(target_os = "linux", target_os = "macos"))]
fn the_command_fails_on_a_loss() {
    let later = Files::of(&[("Zetesis.A.extensional", &["propext"])]);
    assert_eq!(
        failure(run_command(&later)),
        "Maintenance: FAIL: proof record loses 1 theorem\n\
         Zetesis.A.plain: absent, with no rename\n"
    );
}
#[test]
#[cfg(any(target_os = "linux", target_os = "macos"))]
fn the_command_counts_several_losses_in_the_plural() {
    let later = Files::of(&[("Zetesis.A.other", &[])]);
    assert_eq!(
        failure(run_command(&later)),
        "Maintenance: FAIL: proof record loses 2 theorems\n\
         Zetesis.A.extensional: absent, with no rename\n\
         Zetesis.A.plain: absent, with no rename\n"
    );
}
#[test]
#[cfg(any(target_os = "linux", target_os = "macos"))]
fn the_command_names_a_group_of_three_once() {
    let earlier = Files::of(&[
        ("Zetesis.A.one", &[]),
        ("Zetesis.A.two", &[]),
        ("Zetesis.A.three", &[]),
    ]);
    let later = Files::of(&[("Zetesis.A.merged", &[])]);
    let renames = json!({
        "Zetesis.A.one": "Zetesis.A.merged",
        "Zetesis.A.two": "Zetesis.A.merged",
        "Zetesis.A.three": "Zetesis.A.merged"
    });
    assert_eq!(
        failure(run_comparison(&earlier, &later, &renames)),
        "Maintenance: FAIL: proof record loses 3 theorems\n\
         Zetesis.A.one, Zetesis.A.three, Zetesis.A.two: renamed to \
         Zetesis.A.merged, which is the later name of each\n"
    );
}
#[test]
#[cfg(any(target_os = "linux", target_os = "macos"))]
fn the_command_refuses_a_theorem_audited_twice() {
    assert_eq!(
        failure(run_command(&earlier_with_audit(AUDITED_TWICE))),
        "Maintenance: FAIL: later record: repeated theorem in the audit: Zetesis.A.plain\n"
    );
}

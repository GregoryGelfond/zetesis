//! Tests of the corpus index.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::{
    ContractRef, Entry, Error, File, INDEX_PATH, Index, Origin, OriginKind, Qualification, Retired,
    build, check, collect::canonical_json, first_difference, registry, render, resolve, retire,
    write,
};
use crate::digest::sha256;

/// The repository root: this crate's manifest directory, two levels down.
fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("the repository root exists")
}

/// The folders the index reads, copied to a fresh directory that a test may
/// change.
fn copy() -> tempfile::TempDir {
    let directory = tempfile::tempdir().expect("a temporary directory");
    for folder in [
        "examples",
        "validation/corpus",
        "validation/upstream/clingo-5.8.2/curated",
    ] {
        copy_tree(&repository().join(folder), &directory.path().join(folder));
    }
    directory
}

fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("a copied directory");
    for item in std::fs::read_dir(from).expect("a readable directory") {
        let item = item.expect("a directory item");
        let target = to.join(item.file_name());
        if item.path().is_dir() {
            copy_tree(&item.path(), &target);
        } else {
            std::fs::copy(item.path(), &target).expect("a copied file");
        }
    }
}

fn append(root: &Path, path: &str, text: &str) {
    let mut bytes = std::fs::read(root.join(path)).expect("a readable file");
    bytes.extend_from_slice(text.as_bytes());
    std::fs::write(root.join(path), bytes).expect("a written file");
}

/// Append a comment to the unsealed two-QBF program and record its new
/// digest in its manifest, so every manifest check still passes.
fn change_two_qbf(root: &Path) {
    change_bundle_program(
        root,
        "examples/scalability/two-qbf/two_qbf.lp",
        "examples/scalability/two-qbf/manifest.json",
    );
}

/// Append a comment to an unsealed bundle's program and record its new
/// digest in the bundle's manifest.
fn change_bundle_program(root: &Path, program: &str, manifest: &str) {
    let before = sha256(&std::fs::read(root.join(program)).expect("the program"));
    append(root, program, "% changed\n");
    let after = sha256(&std::fs::read(root.join(program)).expect("the program"));
    let text = std::fs::read_to_string(root.join(manifest)).expect("the manifest");
    assert!(text.contains(&before), "the manifest records the program");
    std::fs::write(root.join(manifest), text.replace(&before, &after)).expect("written");
}

const TWO_QBF: &str = "scalability/two-qbf/two_qbf";

#[test]
fn the_committed_index_matches_the_repository() {
    let summary = check(&repository()).expect("the committed index is current");
    assert_eq!(summary.entries, 164);
}

#[test]
fn the_panels_have_the_released_populations() {
    let index = build(&repository()).expect("an index");
    let sizes: Vec<(&str, usize)> = index
        .panels
        .iter()
        .map(|panel| (panel.id.as_str(), panel.entries.len()))
        .collect();
    assert_eq!(
        sizes,
        [
            ("correctness-94", 94),
            ("corpus-117", 117),
            ("scalability-21", 21)
        ]
    );
}

#[test]
fn rendering_is_stable() {
    let root = repository();
    assert_eq!(
        render(&build(&root).expect("an index")),
        render(&build(&root).expect("an index"))
    );
}

#[test]
fn released_case_names_of_in_tree_panels_are_aliases() {
    // The 0.9.0 release record names cases as its runners did (ruling 0002:
    // the alias table is the bridge). These panels ran only in-tree programs.
    let in_tree = [
        "corpus95-w14",
        "scalability21-w14",
        "vaelii-exact-11",
        "public-supplement-w14",
        "poker-quantified",
        "tiny-controls",
        "family-crossing",
    ];
    let record: serde_json::Value = serde_json::from_slice(
        &std::fs::read(
            repository().join("docs/book/reference/observations/cpu-0.9.0-release-cases.json"),
        )
        .expect("the release record"),
    )
    .expect("JSON");
    let mut names = Vec::new();
    collect_cases(&record, &in_tree, &mut names);
    assert!(names.len() > 100, "the record names the panels' cases");
    let index = build(&repository()).expect("an index");
    for name in names {
        assert!(
            index
                .entries
                .iter()
                .any(|entry| entry.id == name || entry.aliases.contains(&name)),
            "{name} is no id or alias"
        );
    }
}

fn collect_cases(value: &serde_json::Value, panels: &[&str], names: &mut Vec<String>) {
    match value {
        serde_json::Value::Object(map) => {
            if let (Some(panel), Some(case)) = (
                map.get("panel").and_then(serde_json::Value::as_str),
                map.get("case").and_then(serde_json::Value::as_str),
            ) && panels.contains(&panel)
            {
                names.push(case.to_owned());
            }
            for item in map.values() {
                collect_cases(item, panels, names);
            }
        }
        serde_json::Value::Array(items) => {
            for item in items {
                collect_cases(item, panels, names);
            }
        }
        _ => {}
    }
}

#[test]
fn a_changed_campaign_program_is_refused() {
    let root = copy();
    append(
        root.path(),
        "examples/vaelii-exact/cover60.lp",
        "% changed\n",
    );
    let error = build(root.path()).expect_err("a changed file");
    assert!(error.to_string().contains("cover60"), "{error}");
}

#[test]
fn a_changed_included_kr_domains_original_is_refused() {
    // An include, not an entry point: only the full originals audit sees it.
    let root = copy();
    append(
        root.path(),
        "validation/corpus/kr-domains/encodings/equality-generalized-tsp/egtsp.lp",
        "% changed\n",
    );
    let error = build(root.path()).expect_err("a changed original");
    assert!(matches!(error, Error::Manifest { .. }), "{error}");
}

#[test]
fn a_changed_campaign_seal_is_refused() {
    let root = copy();
    append(
        root.path(),
        "validation/upstream/clingo-5.8.2/curated/manifest.json",
        " ",
    );
    let error = build(root.path()).expect_err("a changed manifest");
    assert!(
        matches!(&error, Error::Digest { path, .. } if path.ends_with("curated/manifest.json")),
        "{error}"
    );
}

#[test]
fn a_missing_campaign_manifest_is_refused() {
    let root = copy();
    std::fs::remove_file(root.path().join("examples/family-crossing/manifest.json"))
        .expect("removed");
    let error = build(root.path()).expect_err("a missing manifest");
    assert!(
        matches!(&error, Error::Manifest { path, .. } if path.contains("family-crossing")),
        "{error}"
    );
}

#[test]
fn an_unrecorded_include_is_refused() {
    // The scalability manifest records n-queens as one file with no includes.
    let root = copy();
    std::fs::write(root.path().join("examples/scalability/extra.lp"), "q.\n")
        .expect("a written file");
    append(
        root.path(),
        "examples/scalability/n-queens.lp",
        "#include \"extra.lp\".\n",
    );
    let error = build(root.path()).expect_err("an unrecorded include");
    // The closure is compared before the digests, so the new include, not
    // the changed bytes, is what is refused.
    assert!(matches!(error, Error::Manifest { .. }), "{error}");
}

#[test]
fn an_include_above_the_repository_is_refused() {
    let root = copy();
    append(
        root.path(),
        "examples/scalability/n-queens.lp",
        "#include \"../../../outside.lp\".\n",
    );
    let error = build(root.path()).expect_err("an escaping include");
    assert!(matches!(error, Error::Include { .. }), "{error}");
}

#[cfg(unix)]
#[test]
fn a_link_to_an_identical_file_outside_is_refused() {
    // Sudoku is read by the index alone, so its read is the one that refuses.
    let root = copy();
    let outside = tempfile::tempdir().expect("a directory");
    let program = root.path().join("examples/sudoku.lp");
    std::fs::copy(&program, outside.path().join("sudoku.lp")).expect("copied");
    std::fs::remove_file(&program).expect("removed");
    std::os::unix::fs::symlink(outside.path().join("sudoku.lp"), &program).expect("linked");
    let error = build(root.path()).expect_err("an unconfined file");
    assert!(
        matches!(&error, Error::Unconfined { path } if path == "examples/sudoku.lp"),
        "{error}"
    );
}

#[test]
fn a_program_listed_by_two_manifests_is_refused() {
    let root = copy();
    std::fs::create_dir_all(root.path().join("examples/vaelii-slow-copy")).expect("a directory");
    std::fs::copy(
        root.path().join("examples/vaelii-slow/manifest.json"),
        root.path().join("examples/vaelii-slow-copy/manifest.json"),
    )
    .expect("a copied manifest");
    let error = build(root.path()).expect_err("a duplicate program");
    assert!(matches!(error, Error::Duplicate { .. }), "{error}");
}

#[test]
fn changed_bytes_under_a_registered_id_are_refused() {
    let root = copy();
    change_two_qbf(root.path());
    let error = build(root.path()).expect_err("a changed entry");
    assert!(
        matches!(&error, Error::Changed { id } if id == TWO_QBF),
        "{error}"
    );
}

#[test]
fn retiring_a_changed_id_gives_the_program_a_new_one() {
    let root = copy();
    change_two_qbf(root.path());
    let index = retire(root.path(), &[TWO_QBF.to_owned()], "comment added").expect("retired");
    let replacement = format!("{TWO_QBF}~2");
    assert!(index.entries.iter().any(|entry| entry.id == replacement));
    let record = index
        .retired
        .iter()
        .find(|record| record.id == TWO_QBF)
        .expect("the retirement");
    assert_eq!(record.replaced_by.as_deref(), Some(replacement.as_str()));
    check(root.path()).expect("the rewritten index is current");
}

#[test]
fn ids_changed_by_one_edit_retire_together() {
    let root = copy();
    change_two_qbf(root.path());
    change_bundle_program(
        root.path(),
        "examples/scalability/two-qbf-parity/two_qbf_parity.lp",
        "examples/scalability/two-qbf-parity/manifest.json",
    );
    let both = [
        TWO_QBF.to_owned(),
        "scalability/two-qbf-parity/two_qbf_parity".to_owned(),
    ];
    retire(root.path(), &both[..1], "one").expect_err("the other id also changed");
    retire(root.path(), &both, "comment added").expect("retired together");
    check(root.path()).expect("the rewritten index is current");
}

#[test]
fn retiring_an_unknown_id_is_refused() {
    let root = copy();
    let error = retire(root.path(), &["no/such".to_owned()], "none").expect_err("an unknown id");
    assert!(matches!(error, Error::UnknownId { .. }), "{error}");
}

#[test]
fn a_stale_committed_index_is_refused() {
    let root = copy();
    append(root.path(), INDEX_PATH, " ");
    let error = check(root.path()).expect_err("a stale index");
    assert!(matches!(error, Error::Stale { .. }), "{error}");
}

#[cfg(unix)]
#[test]
fn writing_keeps_the_index_permissions() {
    use std::os::unix::fs::PermissionsExt as _;
    let root = copy();
    let path = root.path().join(INDEX_PATH);
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).expect("set");
    write(root.path()).expect("written");
    let mode = std::fs::metadata(&path)
        .expect("the index")
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o644);
}

#[test]
fn a_line_ending_difference_is_located_on_its_line() {
    assert_eq!(first_difference(b"a\nb\n", b"a\r\nb\r\n"), 1);
    assert_eq!(first_difference(b"a\nb\n", b"a\nc\n"), 2);
}

#[test]
fn a_relative_include_resolves_from_its_directory() {
    assert_eq!(resolve("a/b", "../c/d.lp").as_deref(), Some("a/c/d.lp"));
    assert_eq!(resolve("a", "./d.lp").as_deref(), Some("a/d.lp"));
}

#[test]
fn an_absolute_include_does_not_resolve() {
    assert_eq!(resolve("a", "/etc/d.lp"), None);
}

#[test]
fn an_include_above_the_root_does_not_resolve() {
    assert_eq!(resolve("a", "../../d.lp"), None);
}

/// A one-file entry with the proposed id `id` at `path` whose bytes and
/// contract have the digests `bytes` and `contract`.
fn entry(id: &str, path: &str, bytes: &str, contract: &str) -> Entry {
    Entry {
        id: id.to_owned(),
        program: path.to_owned(),
        files: vec![File {
            path: path.to_owned(),
            sha256: bytes.to_owned(),
            includes: Vec::new(),
        }],
        contract: Some(ContractRef::Manifest {
            manifest: "m.json".to_owned(),
            case: path.to_owned(),
            sha256: contract.to_owned(),
        }),
        origin: Origin {
            kind: OriginKind::Authored,
            upstream: None,
            revision: None,
            license: None,
            derived_from: None,
            record: "README.md".to_owned(),
        },
        flags: Vec::new(),
        aliases: vec![path.to_owned()],
    }
}

fn index(entries: Vec<Entry>) -> Index {
    Index {
        schema_version: 3,
        corpus_version: "1".to_owned(),
        sources: Vec::new(),
        entries,
        panels: Vec::new(),
        retired: Vec::new(),
    }
}

#[test]
fn a_moved_program_keeps_its_id() {
    let prior = index(vec![entry("a", "old/a.lp", "1", "c")]);
    let derived = index(vec![entry("new/a", "new/a.lp", "1", "c")]);
    let assigned = registry::assign(Some(&prior), derived).expect("assigned");
    assert_eq!(assigned.entries[0].id, "a");
    assert_eq!(assigned.entries[0].aliases, ["old/a.lp", "new/a.lp"]);
}

#[test]
fn a_changed_contract_under_a_registered_id_is_refused() {
    let prior = index(vec![entry("a", "a.lp", "1", "c")]);
    let derived = index(vec![entry("a", "a.lp", "1", "d")]);
    let error = registry::assign(Some(&prior), derived).expect_err("a changed contract");
    assert!(matches!(error, Error::Changed { .. }), "{error}");
}

#[test]
fn a_vanished_program_is_refused() {
    let prior = index(vec![entry("a", "a.lp", "1", "c")]);
    let error = registry::assign(Some(&prior), index(Vec::new())).expect_err("a vanished id");
    assert!(
        matches!(&error, Error::Vanished { id } if id == "a"),
        "{error}"
    );
}

#[test]
fn a_new_program_does_not_take_a_moved_programs_id() {
    // `a` moved away; a different program now proposes `a` at its place.
    let prior = index(vec![entry("a", "a.lp", "1", "c")]);
    let mut moved = entry("b", "b.lp", "1", "c");
    moved.aliases = vec!["b.lp".to_owned()];
    let mut fresh = entry("a", "a2.lp", "2", "c");
    fresh.aliases = vec!["a2.lp".to_owned()];
    let assigned = registry::assign(Some(&prior), index(vec![fresh, moved])).expect("assigned");
    let ids: BTreeMap<&str, &str> = assigned
        .entries
        .iter()
        .map(|entry| (entry.program.as_str(), entry.id.as_str()))
        .collect();
    assert_eq!(ids, BTreeMap::from([("a2.lp", "a~2"), ("b.lp", "a")]));
}

#[test]
fn a_program_back_at_an_earlier_path_keeps_its_id() {
    let mut registered = entry("a", "b.lp", "1", "c");
    registered.aliases = vec!["a.lp".to_owned(), "b.lp".to_owned()];
    let derived = index(vec![entry("a", "a.lp", "1", "c")]);
    let assigned = registry::assign(Some(&index(vec![registered])), derived).expect("assigned");
    assert_eq!(assigned.entries[0].id, "a");
}

#[test]
fn a_second_revision_links_its_replacement() {
    // `a` was retired for `a~2`, which is now retired in turn.
    let mut prior = index(Vec::new());
    prior.retired = vec![
        retired("a", "a.lp", Some("a~2")),
        retired("a~2", "a.lp", None),
    ];
    let derived = index(vec![entry("a", "a.lp", "3", "c")]);
    let assigned = registry::assign(Some(&prior), derived).expect("assigned");
    assert_eq!(assigned.entries[0].id, "a~3");
    assert_eq!(assigned.retired[1].replaced_by.as_deref(), Some("a~3"));
}

#[test]
fn a_replacement_naming_no_id_is_refused() {
    let mut prior = index(Vec::new());
    prior.retired = vec![retired("a", "a.lp", Some("nowhere"))];
    let error = registry::assign(Some(&prior), index(Vec::new())).expect_err("a dangling link");
    assert!(matches!(error, Error::Replacement { .. }), "{error}");
}

#[test]
fn a_cycle_of_replacements_is_refused() {
    let mut prior = index(Vec::new());
    prior.retired = vec![
        retired("a", "a.lp", Some("b")),
        retired("b", "b.lp", Some("a")),
    ];
    let error = registry::assign(Some(&prior), index(Vec::new())).expect_err("a cycle");
    assert!(matches!(error, Error::Replacement { .. }), "{error}");
}

fn retired(id: &str, program: &str, replaced_by: Option<&str>) -> Retired {
    Retired {
        id: id.to_owned(),
        program: program.to_owned(),
        replaced_by: replaced_by.map(str::to_owned),
        reason: "test".to_owned(),
    }
}

#[test]
fn contract_digests_do_not_depend_on_key_order() {
    let value: serde_json::Value =
        serde_json::from_str(r#"{"b":1,"a":{"d":[2,{"f":1,"e":0}],"c":"x"}}"#).expect("JSON");
    assert_eq!(
        canonical_json(&value),
        r#"{"a":{"c":"x","d":[2,{"e":0,"f":1}]},"b":1}"#
    );
}

#[test]
fn a_missing_provenance_record_is_refused() {
    let root = copy();
    std::fs::remove_file(root.path().join("examples/vaelii-exact/README.md")).expect("removed");
    let error = build(root.path()).expect_err("a missing record");
    assert!(
        matches!(&error, Error::Io { path, .. } if path == "examples/vaelii-exact/README.md"),
        "{error}"
    );
}

#[cfg(unix)]
#[test]
fn a_linked_originals_directory_is_refused() {
    let root = copy();
    let outside = tempfile::tempdir().expect("a directory");
    let originals = root.path().join("validation/corpus/kr-domains");
    std::fs::rename(&originals, outside.path().join("kr-domains")).expect("moved");
    std::os::unix::fs::symlink(outside.path().join("kr-domains"), &originals).expect("linked");
    let error = build(root.path()).expect_err("unconfined originals");
    assert!(
        matches!(&error, Error::Unconfined { path } if path == "validation/corpus/kr-domains"),
        "{error}"
    );
}

#[test]
fn a_bundle_root_outside_is_refused_before_loading() {
    let root = copy();
    std::fs::create_dir_all(root.path().join("examples/outside")).expect("a directory");
    std::fs::write(
        root.path().join("examples/outside/manifest.json"),
        r#"{"schema_version":1,"root":"/","cases":[]}"#,
    )
    .expect("written");
    let error = build(root.path()).expect_err("an escaping root");
    assert!(error.to_string().contains("root leaves"), "{error}");
}

#[test]
fn manifest_entry_names_and_curated_ids_are_aliases() {
    let index = build(&repository()).expect("an index");
    let named = |name: &str| {
        index
            .entries
            .iter()
            .any(|entry| entry.aliases.iter().any(|alias| alias == name))
    };
    assert!(named("draw_poker_tests.lp"), "the poker manifest's entry");
    let curated = index
        .entries
        .iter()
        .filter(|entry| entry.id.starts_with("clingo-curated/"));
    for entry in curated {
        let id = entry.id.trim_start_matches("clingo-curated/");
        assert!(entry.aliases.iter().any(|alias| alias == id), "{id}");
    }
}

#[test]
fn rows_with_constants_require_a_reference() {
    let index = build(&repository()).expect("an index");
    for panel in &index.panels {
        for row in &panel.entries {
            let expected = if row.constants.is_empty() {
                Qualification::Contract
            } else {
                Qualification::Reference
            };
            assert_eq!(row.qualification, expected, "{} in {}", row.id, panel.id);
        }
    }
}

#[test]
fn code_contracts_record_the_contract_digest() {
    let index = build(&repository()).expect("an index");
    let digests: Vec<&str> = index
        .entries
        .iter()
        .filter_map(|entry| match &entry.contract {
            Some(ContractRef::Code { sha256, .. }) => Some(sha256.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(digests.len(), 2, "Sudoku and Einstein");
    assert!(
        digests
            .iter()
            .all(|digest| digest.len() == 64 && digest.bytes().all(|byte| byte.is_ascii_hexdigit()))
    );
    assert_ne!(digests[0], digests[1]);
}

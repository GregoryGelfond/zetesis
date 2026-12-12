//! Tests of the schema 4 corpus index.
//!
//! Each test but the first builds a small `corpus/` tree in a fresh
//! directory and drives the index the way `zetesis-corpus` does.

use std::path::{Path, PathBuf};

use super::{
    Error, INDEX_PATH, Origin, Registration, Source, add, build, check, first_difference, retire,
    write,
};

const DOMAIN: &str = "corpus/domains/colouring/variant-01.lp";
const INSTANCE: &str = "corpus/instances/colouring/variant-01/01-triangle.lp";
const STANDALONE: &str = "corpus/standalone/parity/variant-01.lp";

/// The repository root: this crate's manifest directory, two levels down.
fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("the repository root exists")
}

/// A fresh repository holding a domain model, an instance that includes it,
/// and a standalone program. Nothing is registered.
fn tree() -> tempfile::TempDir {
    let directory = tempfile::tempdir().expect("a temporary directory");
    put(directory.path(), DOMAIN, "colour(X,red) :- vertex(X).\n");
    put(
        directory.path(),
        INSTANCE,
        "% @expect sat\n#include \"../../../domains/colouring/variant-01.lp\".\nvertex(1;2;3).\n",
    );
    put(directory.path(), STANDALONE, "% @expect sat\np :- not q.\n");
    directory
}

fn put(root: &Path, path: &str, text: &str) {
    let path = root.join(path);
    std::fs::create_dir_all(path.parent().expect("a parent")).expect("a directory");
    std::fs::write(path, text).expect("a written file");
}

fn append(root: &Path, path: &str, text: &str) {
    let mut bytes = std::fs::read(root.join(path)).expect("a readable file");
    bytes.extend_from_slice(text.as_bytes());
    std::fs::write(root.join(path), bytes).expect("a written file");
}

fn authored(program: &str) -> Registration {
    Registration {
        program: program.to_owned(),
        origin: Origin::Authored,
        aliases: Vec::new(),
        replaces: None,
    }
}

/// A tree with both programs registered as authored.
fn registered() -> tempfile::TempDir {
    let directory = tree();
    add(
        directory.path(),
        vec![authored(DOMAIN), authored(INSTANCE), authored(STANDALONE)],
    )
    .expect("both programs register");
    directory
}

fn ids(root: &Path) -> Vec<String> {
    build(root)
        .expect("the index builds")
        .entries
        .into_iter()
        .map(|entry| entry.id)
        .collect()
}

#[test]
fn the_committed_corpus_index_is_current() {
    let summary = check(&repository()).expect("the committed index is current");
    assert_eq!(summary.entries, 161);
    assert_eq!(summary.retired, 97);
}

#[test]
fn add_names_a_program_by_its_path_inside_the_corpus() {
    let directory = registered();
    assert_eq!(
        ids(directory.path()),
        [
            "instances/colouring/variant-01/01-triangle",
            "standalone/parity/variant-01"
        ]
    );
}

#[test]
fn an_entry_records_the_files_its_program_includes() {
    let directory = registered();
    let index = build(directory.path()).expect("the index builds");
    let paths: Vec<&str> = index.entries[0]
        .files
        .iter()
        .map(|file| file.path.as_str())
        .collect();
    assert_eq!(paths, [INSTANCE, DOMAIN]);
    assert_eq!(index.entries[0].files[0].includes[0].target, DOMAIN);
}

#[test]
fn check_accepts_the_index_that_add_wrote() {
    let directory = registered();
    let summary = check(directory.path()).expect("the written index is current");
    assert_eq!((summary.entries, summary.files, summary.retired), (2, 3, 0));
}

#[test]
fn a_moved_program_keeps_its_id_and_gains_its_old_path_as_alias() {
    let directory = registered();
    let moved = "corpus/standalone/parity/variant-02.lp";
    std::fs::rename(
        directory.path().join(STANDALONE),
        directory.path().join(moved),
    )
    .expect("moved");
    let index = write(directory.path()).expect("the move is recorded");
    let entry = &index.entries[1];
    assert_eq!(entry.id, "standalone/parity/variant-01");
    assert_eq!(entry.program, moved);
    assert_eq!(entry.aliases, [STANDALONE]);
}

#[test]
fn a_program_whose_bytes_changed_is_refused() {
    let directory = registered();
    append(directory.path(), STANDALONE, "q :- not p.\n");
    assert!(matches!(
        build(directory.path()),
        Err(Error::Changed { id }) if id == "standalone/parity/variant-01"
    ));
}

#[test]
fn a_change_to_an_included_file_is_refused_for_the_including_program() {
    let directory = registered();
    append(directory.path(), DOMAIN, "% edited\n");
    assert!(matches!(
        build(directory.path()),
        Err(Error::Changed { id }) if id == "instances/colouring/variant-01/01-triangle"
    ));
}

#[test]
fn a_registered_program_that_is_gone_is_refused() {
    let directory = registered();
    std::fs::remove_file(directory.path().join(STANDALONE)).expect("removed");
    assert!(matches!(
        build(directory.path()),
        Err(Error::Vanished { id }) if id == "standalone/parity/variant-01"
    ));
}

#[test]
fn an_unregistered_program_is_refused() {
    let directory = tree();
    add(directory.path(), vec![authored(DOMAIN), authored(INSTANCE)]).expect("one registers");
    assert!(matches!(
        build(directory.path()),
        Err(Error::Unregistered { paths }) if paths == [STANDALONE]
    ));
}

#[test]
fn a_domain_file_no_program_includes_is_an_orphan() {
    let directory = registered();
    let unused = "corpus/domains/colouring/variant-02.lp";
    put(directory.path(), unused, "colour(X,blue) :- vertex(X).\n");
    assert!(matches!(
        build(directory.path()),
        Err(Error::Orphan { paths }) if paths == [unused]
    ));
}

#[test]
fn add_refuses_a_program_that_has_an_id() {
    let directory = registered();
    assert!(matches!(
        add(directory.path(), vec![authored(STANDALONE)]),
        Err(Error::Registered { path }) if path == STANDALONE
    ));
}

#[test]
fn add_refuses_a_domain_file_whose_origin_is_recorded() {
    let directory = registered();
    assert!(matches!(
        add(directory.path(), vec![authored(DOMAIN)]),
        Err(Error::Registered { path }) if path == DOMAIN
    ));
}

#[test]
fn add_records_the_origin_of_a_domain_file() {
    let directory = registered();
    let index = build(directory.path()).expect("builds");
    assert_eq!(index.included[0].path, DOMAIN);
}

#[test]
fn a_domain_file_without_an_origin_is_refused() {
    let directory = tree();
    add(
        directory.path(),
        vec![authored(INSTANCE), authored(STANDALONE)],
    )
    .expect("registers");
    assert!(matches!(
        build(directory.path()),
        Err(Error::Unrecorded { paths }) if paths == [DOMAIN]
    ));
}

#[test]
fn an_unedited_taken_domain_file_must_have_the_taken_digest() {
    let directory = tree();
    put(directory.path(), "corpus/licenses/example.LICENSE", "MIT\n");
    let domain = Registration {
        program: DOMAIN.to_owned(),
        ..taken("corpus/licenses/example.LICENSE", "00".repeat(32))
    };
    let result = add(
        directory.path(),
        vec![domain, authored(INSTANCE), authored(STANDALONE)],
    );
    assert!(matches!(result, Err(Error::Digest { path, .. }) if path == DOMAIN));
}

#[test]
fn a_replacement_retires_the_old_id_with_a_link_to_the_new() {
    let directory = registered();
    append(directory.path(), STANDALONE, "% edited\n");
    let renamed = "corpus/standalone/parity/variant-02.lp";
    std::fs::rename(
        directory.path().join(STANDALONE),
        directory.path().join(renamed),
    )
    .expect("moved");
    // The edited program is a new program: the old id cannot follow it.
    let index = replace_parity(directory.path(), renamed);
    let retired = &index.retired[0];
    assert_eq!(retired.id, "standalone/parity/variant-01");
    assert_eq!(
        retired.replaced_by.as_deref(),
        Some("standalone/parity/variant-02")
    );
}

#[test]
fn a_program_edited_in_place_is_replaced_under_a_new_id() {
    let directory = registered();
    append(directory.path(), STANDALONE, "% edited\n");
    let index = replace_parity(directory.path(), STANDALONE);
    assert_eq!(
        index.retired[0].replaced_by.as_deref(),
        Some("standalone/parity/variant-01~2")
    );
}

#[test]
fn check_accepts_the_index_a_replacement_wrote() {
    let directory = registered();
    append(directory.path(), STANDALONE, "% edited\n");
    replace_parity(directory.path(), STANDALONE);
    assert!(check(directory.path()).is_ok());
}

/// Register `program` through `add` as replacing the parity program's id.
fn replace_parity(root: &Path, program: &str) -> super::Index {
    add(
        root,
        vec![Registration {
            replaces: Some((
                "standalone/parity/variant-01".to_owned(),
                "edited".to_owned(),
            )),
            ..authored(program)
        }],
    )
    .expect("the replacement registers")
}

#[test]
fn a_replacement_can_itself_be_replaced() {
    let directory = registered();
    append(directory.path(), STANDALONE, "% edited\n");
    replace_parity(directory.path(), STANDALONE);
    append(directory.path(), STANDALONE, "% edited again\n");
    let index = add(
        directory.path(),
        vec![Registration {
            replaces: Some((
                "standalone/parity/variant-01~2".to_owned(),
                "edited again".to_owned(),
            )),
            ..authored(STANDALONE)
        }],
    )
    .expect("the second replacement registers");
    assert_eq!(
        index.retired[1].replaced_by.as_deref(),
        Some("standalone/parity/variant-01~3")
    );
}

#[test]
fn a_replacement_can_itself_be_retired() {
    let directory = registered();
    append(directory.path(), STANDALONE, "% edited\n");
    replace_parity(directory.path(), STANDALONE);
    std::fs::remove_file(directory.path().join(STANDALONE)).expect("removed");
    retire(
        directory.path(),
        &["standalone/parity/variant-01~2".to_owned()],
        "withdrawn",
    )
    .expect("retired");
    assert!(check(directory.path()).is_ok());
}

#[test]
fn retire_accepts_an_id_whose_program_is_gone() {
    let directory = registered();
    std::fs::remove_file(directory.path().join(STANDALONE)).expect("removed");
    retire(
        directory.path(),
        &["standalone/parity/variant-01".to_owned()],
        "withdrawn",
    )
    .expect("retired");
    assert!(check(directory.path()).is_ok());
}

#[test]
fn a_retired_id_keeps_the_aliases_of_its_entry() {
    let directory = registered();
    let moved = "corpus/standalone/parity/variant-02.lp";
    std::fs::rename(
        directory.path().join(STANDALONE),
        directory.path().join(moved),
    )
    .expect("moved");
    write(directory.path()).expect("the move is recorded");
    let index = retire(
        directory.path(),
        &["standalone/parity/variant-01".to_owned()],
        "withdrawn",
    )
    .expect("retired");
    assert_eq!(index.retired[0].aliases, [STANDALONE]);
}

#[test]
fn an_alias_of_a_retired_id_is_not_claimed_again() {
    let directory = registered();
    let moved = "corpus/standalone/parity/variant-02.lp";
    std::fs::rename(
        directory.path().join(STANDALONE),
        directory.path().join(moved),
    )
    .expect("moved");
    write(directory.path()).expect("the move is recorded");
    std::fs::remove_file(directory.path().join(moved)).expect("removed");
    retire(
        directory.path(),
        &["standalone/parity/variant-01".to_owned()],
        "withdrawn",
    )
    .expect("retired");
    put(directory.path(), moved, "% @expect sat\nr.\n");
    let result = add(
        directory.path(),
        vec![Registration {
            aliases: vec![STANDALONE.to_owned()],
            ..authored(moved)
        }],
    );
    assert!(matches!(result, Err(Error::Duplicate { value }) if value == STANDALONE));
}

#[test]
fn a_replacement_links_a_retirement_made_before_it() {
    let directory = registered();
    retire(
        directory.path(),
        &["standalone/parity/variant-01".to_owned()],
        "to be rewritten",
    )
    .expect("retired");
    std::fs::remove_file(directory.path().join(STANDALONE)).expect("removed");
    let rewrite = "corpus/standalone/parity/variant-02.lp";
    put(directory.path(), rewrite, "% @expect sat\nq :- not p.\n");
    let index = add(
        directory.path(),
        vec![Registration {
            replaces: Some((
                "standalone/parity/variant-01".to_owned(),
                "ignored".to_owned(),
            )),
            ..authored(rewrite)
        }],
    )
    .expect("the rewrite registers");
    let retired = &index.retired[0];
    assert_eq!(
        retired.replaced_by.as_deref(),
        Some("standalone/parity/variant-02")
    );
    assert_eq!(retired.reason, "to be rewritten");
}

#[test]
fn a_replacement_of_an_unknown_id_is_refused() {
    let directory = tree();
    let result = add(
        directory.path(),
        vec![Registration {
            replaces: Some(("nowhere".to_owned(), "none".to_owned())),
            ..authored(STANDALONE)
        }],
    );
    assert!(matches!(result, Err(Error::UnknownId { id }) if id == "nowhere"));
}

#[test]
fn retire_refuses_an_id_no_entry_has() {
    let directory = registered();
    assert!(matches!(
        retire(directory.path(), &["nowhere".to_owned()], "none"),
        Err(Error::UnknownId { id }) if id == "nowhere"
    ));
}

#[test]
fn a_retired_id_is_not_given_again() {
    let directory = registered();
    retire(
        directory.path(),
        &["standalone/parity/variant-01".to_owned()],
        "withdrawn",
    )
    .expect("retired");
    std::fs::remove_file(directory.path().join(STANDALONE)).expect("removed");
    put(directory.path(), STANDALONE, "% @expect sat\nr.\n");
    let index = add(directory.path(), vec![authored(STANDALONE)]).expect("registers");
    assert_eq!(index.entries[1].id, "standalone/parity/variant-01~2");
}

#[test]
fn an_index_of_another_schema_is_refused() {
    let directory = registered();
    let text = std::fs::read_to_string(directory.path().join(INDEX_PATH)).expect("the index");
    let older = text.replacen("\"schema_version\": 4", "\"schema_version\": 3", 1);
    std::fs::write(directory.path().join(INDEX_PATH), older).expect("written");
    assert!(matches!(
        build(directory.path()),
        Err(Error::Schema { found: 3 })
    ));
}

#[test]
fn check_refuses_an_index_that_differs_from_the_tree() {
    let directory = registered();
    let moved = "corpus/standalone/parity/variant-02.lp";
    std::fs::rename(
        directory.path().join(STANDALONE),
        directory.path().join(moved),
    )
    .expect("moved");
    assert!(matches!(check(directory.path()), Err(Error::Stale { .. })));
}

#[test]
fn check_writes_nothing() {
    let directory = registered();
    let before = std::fs::read(directory.path().join(INDEX_PATH)).expect("the index");
    std::fs::rename(
        directory.path().join(STANDALONE),
        directory
            .path()
            .join("corpus/standalone/parity/variant-02.lp"),
    )
    .expect("moved");
    let _ = check(directory.path());
    let after = std::fs::read(directory.path().join(INDEX_PATH)).expect("the index");
    assert_eq!(before, after);
}

#[test]
fn an_alias_equal_to_another_id_is_refused() {
    let directory = registered();
    let text = std::fs::read_to_string(directory.path().join(INDEX_PATH)).expect("the index");
    let mut index: super::Index = serde_json::from_str(&text).expect("an index");
    index.entries[1]
        .aliases
        .push("instances/colouring/variant-01/01-triangle".to_owned());
    std::fs::write(directory.path().join(INDEX_PATH), super::render(&index)).expect("written");
    assert!(matches!(
        build(directory.path()),
        Err(Error::Duplicate { .. })
    ));
}

#[test]
fn a_taken_origin_is_written_with_its_source() {
    let directory = tree();
    put(directory.path(), "corpus/licenses/example.LICENSE", "MIT\n");
    let source = Source {
        upstream: "https://example.org/repository".to_owned(),
        revision: "0123abcd".to_owned(),
        path: "parity.lp".to_owned(),
        license: "corpus/licenses/example.LICENSE".to_owned(),
        taken_sha256: "00".repeat(32),
        edits: vec!["renamed".to_owned()],
    };
    add(
        directory.path(),
        vec![
            authored(DOMAIN),
            authored(INSTANCE),
            Registration {
                origin: Origin::Taken {
                    source: source.clone(),
                },
                ..authored(STANDALONE)
            },
        ],
    )
    .expect("registers");
    let index = build(directory.path()).expect("builds");
    assert_eq!(index.entries[1].origin, Origin::Taken { source });
}

/// A registration of the standalone program as taken, with `license` and
/// `taken_sha256`, and no edits.
fn taken(license: &str, taken_sha256: String) -> Registration {
    Registration {
        origin: Origin::Taken {
            source: Source {
                upstream: "https://example.org/repository".to_owned(),
                revision: "0123abcd".to_owned(),
                path: "parity.lp".to_owned(),
                license: license.to_owned(),
                taken_sha256,
                edits: Vec::new(),
            },
        },
        ..authored(STANDALONE)
    }
}

#[test]
fn a_taken_origin_without_its_licence_file_is_refused() {
    let directory = tree();
    let digest = crate::digest::sha256(b"% @expect sat\np :- not q.\n");
    let result = add(
        directory.path(),
        vec![
            authored(DOMAIN),
            authored(INSTANCE),
            taken("corpus/licenses/missing.LICENSE", digest),
        ],
    );
    assert!(matches!(result, Err(Error::License { .. })));
}

#[test]
fn an_unedited_taken_program_must_have_the_taken_digest() {
    let directory = tree();
    put(directory.path(), "corpus/licenses/example.LICENSE", "MIT\n");
    let result = add(
        directory.path(),
        vec![
            authored(DOMAIN),
            authored(INSTANCE),
            taken("corpus/licenses/example.LICENSE", "00".repeat(32)),
        ],
    );
    assert!(matches!(result, Err(Error::Digest { path, .. }) if path == STANDALONE));
}

#[test]
fn an_include_of_a_runnable_program_is_refused() {
    let directory = tree();
    put(
        directory.path(),
        "corpus/standalone/parity/variant-02.lp",
        "% @expect sat\n#include \"variant-01.lp\".\n",
    );
    assert!(matches!(
        add(directory.path(), vec![authored(DOMAIN), authored(INSTANCE)]),
        Err(Error::Include { .. })
    ));
}

#[test]
fn check_refuses_a_batch_that_lists_no_live_id() {
    let directory = registered();
    put(
        directory.path(),
        "corpus/batches/example.json",
        r#"{"schema_version": 1, "description": "d",
            "profile": {"process_timeout_seconds": 1, "max_output_bytes": 1},
            "ids": ["standalone/parity/variant-01", "nowhere"]}"#,
    );
    assert!(matches!(
        check(directory.path()),
        Err(Error::Batch { detail, .. }) if detail.contains("nowhere")
    ));
}

#[test]
fn check_accepts_a_batch_of_live_ids() {
    let directory = registered();
    put(
        directory.path(),
        "corpus/batches/example.json",
        r#"{"schema_version": 1, "description": "d",
            "profile": {"process_timeout_seconds": 1, "max_output_bytes": 1},
            "ids": ["standalone/parity/variant-01"]}"#,
    );
    assert!(check(directory.path()).is_ok());
}

#[test]
fn a_malformed_taken_digest_is_refused_also_with_edits() {
    let directory = tree();
    put(directory.path(), "corpus/licenses/example.LICENSE", "MIT\n");
    let mut registration = taken("corpus/licenses/example.LICENSE", "abc".to_owned());
    if let Origin::Taken { source } = &mut registration.origin {
        source.edits.push("renamed".to_owned());
    }
    assert!(matches!(
        add(
            directory.path(),
            vec![authored(DOMAIN), authored(INSTANCE), registration]
        ),
        Err(Error::TakenDigest { .. })
    ));
}

#[test]
fn an_include_that_cancels_a_folder_it_names_is_refused() {
    let directory = tree();
    put(
        directory.path(),
        INSTANCE,
        "% @expect sat\n#include \"../../../domains/missing/../colouring/variant-01.lp\".\n",
    );
    assert!(matches!(
        add(directory.path(), vec![authored(DOMAIN), authored(INSTANCE)]),
        Err(Error::Include { .. })
    ));
}

#[test]
fn the_first_difference_is_counted_in_lines_from_one() {
    assert_eq!(first_difference(b"a\nb\nc\n", b"a\nb\nc\n"), 4);
    assert_eq!(first_difference(b"a\nb\n", b"a\nx\n"), 2);
    assert_eq!(first_difference(b"a", b"b"), 1);
}

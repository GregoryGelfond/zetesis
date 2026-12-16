//! Tests of the schema 5 corpus index, the registry.
//!
//! Each test but the first builds a small `corpus/` tree in a fresh
//! directory and drives the index the way `zetesis-corpus` does.

use std::path::{Path, PathBuf};

use super::{
    Error, INDEX_PATH, Index, Origin, Registration, Source, Summary, add, check, check_with, parse,
    retire,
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

/// The committed index of the tree at `root`.
fn committed(root: &Path) -> Index {
    parse(&std::fs::read(root.join(INDEX_PATH)).expect("the index")).expect("an index")
}

fn ids(root: &Path) -> Vec<String> {
    committed(root)
        .entries
        .into_iter()
        .map(|entry| entry.id)
        .collect()
}

/// [`check`], once the batch `comprehensive` lists every live id of the
/// committed registry, as a maintainer lists them after `add` or `retire`.
fn check_listed(root: &Path) -> Result<Summary, Error> {
    let batch = serde_json::json!({
        "schema_version": 2, "description": "every live id",
        "profile": {"deadline_seconds": 1, "answer_bytes": 1},
        "ids": ids(root)
    });
    put(
        root,
        "corpus/batches/comprehensive.json",
        &batch.to_string(),
    );
    check(root)
}

// The headers are read by the corpus reader, which this crate cannot name:
// `zetesis-corpus check`, run on the committed corpus by that crate's tests,
// judges them. This crate's older reader does not read every claim the
// corpus now states, so the registry is checked here with any header.
#[test]
fn the_committed_registry_passes_check() {
    let summary = check_with(&repository(), &|_| Ok(())).expect("the committed registry passes");
    assert_eq!(summary.entries, 492);
    assert_eq!(summary.retired, 114);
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
fn check_accepts_the_index_that_add_wrote() {
    let directory = registered();
    let summary = check_listed(directory.path()).expect("the written index is current");
    assert_eq!((summary.entries, summary.files, summary.retired), (2, 3, 0));
}

#[test]
fn an_edited_program_keeps_its_id() {
    let directory = registered();
    append(directory.path(), STANDALONE, "q :- not p.\n");
    check_listed(directory.path()).expect("the edited program passes");
    assert_eq!(ids(directory.path())[1], "standalone/parity/variant-01");
}

#[test]
fn a_program_whose_header_contract_is_refused_is_refused() {
    let directory = registered();
    put(
        directory.path(),
        STANDALONE,
        "% @expect maybe\np :- not q.\n",
    );
    assert!(matches!(
        check(directory.path()),
        Err(Error::Contract { path, .. }) if path == STANDALONE
    ));
}

#[test]
fn an_included_file_with_an_annotation_is_refused() {
    let directory = registered();
    append(directory.path(), DOMAIN, "% @expect sat\n");
    assert!(matches!(
        check(directory.path()),
        Err(Error::Contract { path, .. }) if path == DOMAIN
    ));
}

#[test]
fn a_registered_program_that_is_gone_is_refused() {
    let directory = registered();
    std::fs::remove_file(directory.path().join(STANDALONE)).expect("removed");
    assert!(matches!(
        check(directory.path()),
        Err(Error::Vanished { id }) if id == "standalone/parity/variant-01"
    ));
}

#[test]
fn an_unregistered_program_is_refused() {
    let directory = tree();
    add(directory.path(), vec![authored(DOMAIN), authored(INSTANCE)]).expect("one registers");
    assert!(matches!(
        check(directory.path()),
        Err(Error::Unregistered { paths }) if paths == [STANDALONE]
    ));
}

#[test]
fn a_domain_file_no_program_includes_is_an_orphan() {
    let directory = registered();
    let unused = "corpus/domains/colouring/variant-02.lp";
    put(directory.path(), unused, "colour(X,blue) :- vertex(X).\n");
    assert!(matches!(
        check(directory.path()),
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
fn add_refuses_an_alias_of_a_domain_file() {
    // A domain file has no id, so no earlier name can point at one.
    let directory = tree();
    let aliased = Registration {
        aliases: vec!["corpus/domains/colouring/old.lp".to_owned()],
        ..authored(DOMAIN)
    };
    assert!(matches!(
        add(directory.path(), vec![aliased]),
        Err(Error::Registered { path }) if path == DOMAIN
    ));
}

#[test]
fn add_records_the_origin_of_a_domain_file() {
    let directory = registered();
    let index = committed(directory.path());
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
        check(directory.path()),
        Err(Error::Unrecorded { paths }) if paths == [DOMAIN]
    ));
}

#[test]
fn a_replacement_retires_the_old_id_with_a_link_to_the_new() {
    let directory = registered();
    let renamed = move_parity(directory.path(), MOVED);
    let index = replace_parity(directory.path(), renamed);
    let retired = &index.retired[0];
    assert_eq!(retired.id, "standalone/parity/variant-01");
    assert_eq!(
        retired.replaced_by.as_deref(),
        Some("standalone/parity/variant-02")
    );
}

#[test]
fn a_replacement_at_the_programs_own_path_is_refused() {
    // An edited program keeps its id, so it is never replaced in place.
    let directory = registered();
    let result = add(
        directory.path(),
        vec![Registration {
            replaces: Some((
                "standalone/parity/variant-01".to_owned(),
                "edited".to_owned(),
            )),
            ..authored(STANDALONE)
        }],
    );
    assert!(matches!(result, Err(Error::Registered { path }) if path == STANDALONE));
}

#[test]
fn check_accepts_the_index_a_replacement_wrote() {
    let directory = registered();
    let renamed = move_parity(directory.path(), MOVED);
    replace_parity(directory.path(), renamed);
    assert!(check_listed(directory.path()).is_ok());
}

/// The second place the parity program moves to.
const MOVED: &str = "corpus/standalone/parity/variant-02.lp";

/// Move the parity program from wherever `current` finds it to `to`.
fn move_parity<'a>(root: &Path, to: &'a str) -> &'a str {
    let from = [STANDALONE, MOVED, "corpus/standalone/parity/variant-03.lp"]
        .into_iter()
        .find(|path| root.join(path).exists())
        .expect("the parity program exists");
    std::fs::rename(root.join(from), root.join(to)).expect("moved");
    to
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
    let renamed = move_parity(directory.path(), MOVED);
    replace_parity(directory.path(), renamed);
    let again = move_parity(directory.path(), "corpus/standalone/parity/variant-03.lp");
    let index = add(
        directory.path(),
        vec![Registration {
            replaces: Some((
                "standalone/parity/variant-02".to_owned(),
                "moved again".to_owned(),
            )),
            ..authored(again)
        }],
    )
    .expect("the second replacement registers");
    assert_eq!(
        index.retired[1].replaced_by.as_deref(),
        Some("standalone/parity/variant-03")
    );
}

#[test]
fn a_replacement_can_itself_be_retired() {
    let directory = registered();
    let renamed = move_parity(directory.path(), MOVED);
    replace_parity(directory.path(), renamed);
    std::fs::remove_file(directory.path().join(renamed)).expect("removed");
    retire(
        directory.path(),
        &["standalone/parity/variant-02".to_owned()],
        "withdrawn",
    )
    .expect("retired");
    assert!(check_listed(directory.path()).is_ok());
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
    assert!(check_listed(directory.path()).is_ok());
}

/// A tree with both programs registered, the standalone one with the
/// alias [`OLD`].
fn aliased() -> tempfile::TempDir {
    let directory = tree();
    add(
        directory.path(),
        vec![
            authored(DOMAIN),
            authored(INSTANCE),
            Registration {
                aliases: vec![OLD.to_owned()],
                ..authored(STANDALONE)
            },
        ],
    )
    .expect("the programs register");
    directory
}

/// An earlier name of the standalone program.
const OLD: &str = "examples/parity.lp";

#[test]
fn a_retired_id_keeps_the_aliases_of_its_entry() {
    let directory = aliased();
    let index = retire(
        directory.path(),
        &["standalone/parity/variant-01".to_owned()],
        "withdrawn",
    )
    .expect("retired");
    assert_eq!(index.retired[0].aliases, [OLD]);
}

#[test]
fn an_alias_of_a_retired_id_is_not_claimed_again() {
    let directory = aliased();
    std::fs::remove_file(directory.path().join(STANDALONE)).expect("removed");
    retire(
        directory.path(),
        &["standalone/parity/variant-01".to_owned()],
        "withdrawn",
    )
    .expect("retired");
    put(directory.path(), MOVED, "% @expect sat\nr.\n");
    let result = add(
        directory.path(),
        vec![Registration {
            aliases: vec![OLD.to_owned()],
            ..authored(MOVED)
        }],
    );
    assert!(matches!(result, Err(Error::Duplicate { value }) if value == OLD));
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
    let older = text.replacen("\"schema_version\": 5", "\"schema_version\": 4", 1);
    std::fs::write(directory.path().join(INDEX_PATH), older).expect("written");
    assert!(matches!(
        check(directory.path()),
        Err(Error::Schema { found: 4 })
    ));
}

#[test]
fn check_refuses_a_moved_program_as_vanished() {
    let directory = registered();
    let moved = "corpus/standalone/parity/variant-02.lp";
    std::fs::rename(
        directory.path().join(STANDALONE),
        directory.path().join(moved),
    )
    .expect("moved");
    assert!(matches!(
        check(directory.path()),
        Err(Error::Vanished { id }) if id == "standalone/parity/variant-01"
    ));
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
    let mut index: Index = serde_json::from_str(&text).expect("an index");
    index.entries[1]
        .aliases
        .push("instances/colouring/variant-01/01-triangle".to_owned());
    std::fs::write(directory.path().join(INDEX_PATH), super::render(&index)).expect("written");
    assert!(matches!(
        check(directory.path()),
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
    let index = committed(directory.path());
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
fn an_include_of_a_runnable_program_is_refused() {
    let directory = tree();
    put(
        directory.path(),
        MOVED,
        "% @expect sat\n#include \"variant-01.lp\".\n",
    );
    assert!(matches!(
        add(directory.path(), vec![authored(MOVED)]),
        Err(Error::Include { .. })
    ));
}

/// A registered repository holding `batch` as the batch `example`.
fn with_batch(batch: &str) -> tempfile::TempDir {
    let directory = registered();
    put(directory.path(), "corpus/batches/example.json", batch);
    directory
}

/// The detail of the batch refusal `check` gives for `batch`.
fn batch_refusal(batch: &str) -> String {
    let directory = with_batch(batch);
    match check(directory.path()) {
        Err(Error::Batch { detail, .. }) => detail,
        other => panic!("expected a batch refusal, got {other:?}"),
    }
}

#[test]
fn check_refuses_a_batch_that_lists_no_live_id() {
    let detail = batch_refusal(
        r#"{"schema_version": 2, "description": "d",
            "profile": {"deadline_seconds": 1, "answer_bytes": 1},
            "ids": ["standalone/parity/variant-01", "nowhere"]}"#,
    );
    assert!(detail.contains("nowhere"));
}

#[test]
fn check_accepts_a_batch_of_live_ids() {
    let directory = with_batch(
        r#"{"schema_version": 2, "description": "d",
            "profile": {"deadline_seconds": 1, "answer_bytes": 1},
            "ids": ["standalone/parity/variant-01"]}"#,
    );
    assert!(check_listed(directory.path()).is_ok());
}

#[test]
fn check_refuses_a_batch_of_the_process_profile() {
    // Version 1 bounded a solver process; the runner's library run has no
    // process, and reads a case deadline and an answer budget instead.
    let detail = batch_refusal(
        r#"{"schema_version": 1, "description": "d",
            "profile": {"process_timeout_seconds": 1, "max_output_bytes": 1},
            "ids": ["standalone/parity/variant-01"]}"#,
    );
    assert!(detail.contains("schema 1"));
}

#[test]
fn check_refuses_a_batch_that_repeats_a_field() {
    // A repeated field would let two readers of one file see two profiles.
    let detail = batch_refusal(
        r#"{"schema_version": 2, "description": "d",
            "profile": {"deadline_seconds": 1, "answer_bytes": 1},
            "profile": {"deadline_seconds": 9, "answer_bytes": 9},
            "ids": ["standalone/parity/variant-01"]}"#,
    );
    assert!(detail.contains("duplicate field"));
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
fn check_refuses_a_corpus_without_a_registry() {
    // A corpus with nothing in it would otherwise check as an empty
    // registry; only `add` starts from one.
    let directory = tempfile::tempdir().expect("a temporary directory");
    std::fs::create_dir_all(directory.path().join("corpus")).expect("a corpus folder");
    assert!(matches!(check(directory.path()), Err(Error::Io { .. })));
}

#[test]
fn an_index_with_two_live_ids_for_one_program_is_refused() {
    let directory = registered();
    let mut index = committed(directory.path());
    let mut twin = index.entries[0].clone();
    twin.id = "standalone/twin".to_owned();
    index.entries.push(twin);
    assert!(matches!(
        parse(super::render(&index).as_bytes()),
        Err(Error::Duplicate { .. })
    ));
}

#[test]
fn check_refuses_an_included_file_that_is_not_a_domain_or_shared_program() {
    // Only `.lp` files are collected and given origin records, so a shared
    // `.inc` file would otherwise be read without one.
    let directory = registered();
    put(directory.path(), "corpus/shared/facts.inc", "q.\n");
    append(
        directory.path(),
        STANDALONE,
        "#include \"../../shared/facts.inc\".\n",
    );
    assert!(matches!(
        check(directory.path()),
        Err(Error::Unrecorded { .. })
    ));
}

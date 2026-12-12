//! Loading a batch through the corpus index.

use std::path::Path;

use super::super::{Error, Limits, Resource, load};
use crate::corpus_index::{self, Origin, Registration};

const DOMAIN: &str = "corpus/domains/colouring/variant-01.lp";
const INSTANCE: &str = "corpus/instances/colouring/variant-01/01-triangle.lp";
const STANDALONE: &str = "corpus/standalone/parity/variant-01.lp";
const INSTANCE_ID: &str = "instances/colouring/variant-01/01-triangle";
const STANDALONE_ID: &str = "standalone/parity/variant-01";

fn put(root: &Path, path: &str, text: &str) {
    let path = root.join(path);
    std::fs::create_dir_all(path.parent().expect("a parent")).expect("a directory");
    std::fs::write(path, text).expect("a written file");
}

/// A repository with two registered programs and the batch `ids` names.
fn repository(ids: &[&str]) -> tempfile::TempDir {
    let directory = tempfile::tempdir().expect("a temporary directory");
    let root = directory.path();
    put(root, DOMAIN, "colour(X,red) :- vertex(X).\n");
    put(
        root,
        INSTANCE,
        "% Triangle.\n% @expect sat\n% @count 1\n\n#include \"../../../domains/colouring/variant-01.lp\".\nvertex(1;2;3).\n",
    );
    put(root, STANDALONE, "% @expect unsat\np :- not p.\n");
    let authored = |program: &str| Registration {
        program: program.to_owned(),
        origin: Origin::Authored,
        aliases: Vec::new(),
        replaces: None,
    };
    corpus_index::add(root, vec![authored(INSTANCE), authored(STANDALONE)]).expect("registered");
    batch(root, ids);
    directory
}

fn batch(root: &Path, ids: &[&str]) {
    let batch = serde_json::json!({
        "schema_version": 1,
        "description": "test",
        "profile": {"process_timeout_seconds": 60, "max_output_bytes": 1024},
        "ids": ids,
    });
    put(root, "corpus/batches/test.json", &format!("{batch:#}\n"));
}

#[test]
fn a_batch_loads_its_programs_in_batch_order() {
    let directory = repository(&[STANDALONE_ID, INSTANCE_ID]);
    let corpus = load(directory.path(), "test", Limits::default()).unwrap();
    let ids: Vec<&str> = corpus.cases().iter().map(super::Case::id).collect();
    assert_eq!(ids, [STANDALONE_ID, INSTANCE_ID]);
}

#[test]
fn a_case_reads_its_contract_from_its_header() {
    let directory = repository(&[INSTANCE_ID]);
    let corpus = load(directory.path(), "test", Limits::default()).unwrap();
    assert_eq!(corpus.cases()[0].contract().shown_set_count(), Some(1));
}

#[test]
fn a_case_lists_its_program_then_its_includes() {
    let directory = repository(&[INSTANCE_ID]);
    let corpus = load(directory.path(), "test", Limits::default()).unwrap();
    assert_eq!(
        corpus.cases()[0].transitive_source_paths(),
        [INSTANCE, DOMAIN]
    );
    let paths: Vec<&str> = corpus.files().iter().map(super::Source::path).collect();
    assert_eq!(paths, [DOMAIN, INSTANCE]);
}

#[test]
fn the_profile_comes_from_the_batch() {
    let directory = repository(&[INSTANCE_ID]);
    let corpus = load(directory.path(), "test", Limits::default()).unwrap();
    assert_eq!(corpus.profile().process_timeout_seconds, 60);
    assert_eq!(corpus.batch_path(), "corpus/batches/test.json");
}

#[test]
fn an_unknown_id_is_refused() {
    let directory = repository(&["instances/nowhere"]);
    assert!(matches!(
        load(directory.path(), "test", Limits::default()),
        Err(Error::Contract(detail)) if detail.contains("instances/nowhere")
    ));
}

#[test]
fn a_repeated_id_is_refused() {
    let directory = repository(&[INSTANCE_ID, INSTANCE_ID]);
    assert!(matches!(
        load(directory.path(), "test", Limits::default()),
        Err(Error::Contract(detail)) if detail.contains("twice")
    ));
}

#[test]
fn a_changed_file_is_refused_by_its_recorded_digest() {
    let directory = repository(&[INSTANCE_ID]);
    put(directory.path(), DOMAIN, "colour(X,blue) :- vertex(X).\n");
    assert!(matches!(
        load(directory.path(), "test", Limits::default()),
        Err(Error::Digest { path, .. }) if path == DOMAIN
    ));
}

#[test]
fn an_annotation_in_an_included_file_is_refused() {
    let directory = repository(&[INSTANCE_ID]);
    // Registered with the annotation, so only the loader can refuse it.
    let root = directory.path();
    std::fs::remove_file(root.join(corpus_index::INDEX_PATH)).unwrap();
    put(root, DOMAIN, "% @expect sat\ncolour(X,red) :- vertex(X).\n");
    let authored = |program: &str| Registration {
        program: program.to_owned(),
        origin: Origin::Authored,
        aliases: Vec::new(),
        replaces: None,
    };
    corpus_index::add(root, vec![authored(INSTANCE), authored(STANDALONE)]).unwrap();
    assert!(matches!(
        load(root, "test", Limits::default()),
        Err(Error::Contract(detail)) if detail.contains(DOMAIN)
    ));
}

#[test]
fn a_batch_name_cannot_leave_the_batch_folder() {
    let directory = repository(&[INSTANCE_ID]);
    assert!(matches!(
        load(directory.path(), "../index", Limits::default()),
        Err(Error::Contract(_))
    ));
}

#[test]
fn a_batch_of_another_schema_is_refused() {
    let directory = repository(&[INSTANCE_ID]);
    let path = directory.path().join("corpus/batches/test.json");
    let text = std::fs::read_to_string(&path).unwrap();
    std::fs::write(
        &path,
        text.replace("\"schema_version\": 1", "\"schema_version\": 2"),
    )
    .unwrap();
    assert!(matches!(
        load(directory.path(), "test", Limits::default()),
        Err(Error::Contract(detail)) if detail.contains("schema")
    ));
}

#[test]
fn the_case_ceiling_is_inclusive() {
    let directory = repository(&[INSTANCE_ID, STANDALONE_ID]);
    let limits = |cases| Limits {
        cases,
        ..Limits::default()
    };
    assert!(load(directory.path(), "test", limits(2)).is_ok());
    assert!(matches!(
        load(directory.path(), "test", limits(1)),
        Err(Error::Limit {
            resource: Resource::Cases,
            ..
        })
    ));
}

#[test]
fn the_source_ceiling_counts_every_distinct_file() {
    let directory = repository(&[INSTANCE_ID, STANDALONE_ID]);
    let limits = |files| Limits {
        files,
        ..Limits::default()
    };
    assert!(load(directory.path(), "test", limits(3)).is_ok());
    assert!(matches!(
        load(directory.path(), "test", limits(2)),
        Err(Error::Limit {
            resource: Resource::Files,
            ..
        })
    ));
}

/// The repository of [`repository`], with a program that includes the
/// annotated standalone program, recorded in the index by hand: `add`
/// refuses such an include, so only an edited index can hold one.
fn including_a_program(ids: &[&str]) -> tempfile::TempDir {
    let directory = repository(&[]);
    let root = directory.path();
    let program = "corpus/instances/parity/variant-01/01-twice.lp";
    let text = "% @expect unsat\n#include \"../../../standalone/parity/variant-01.lp\".\n";
    put(root, program, text);
    let index_path = root.join(corpus_index::INDEX_PATH);
    let mut index: corpus_index::Index =
        serde_json::from_slice(&std::fs::read(&index_path).expect("an index")).expect("JSON");
    let included = index.entries[1].files[0].clone();
    index.entries.push(corpus_index::Entry {
        id: "instances/parity/variant-01/01-twice".to_owned(),
        program: program.to_owned(),
        origin: Origin::Authored,
        aliases: Vec::new(),
        files: vec![
            corpus_index::File {
                path: program.to_owned(),
                sha256: crate::digest::sha256(text.as_bytes()),
                includes: vec![corpus_index::Include {
                    spelling: "../../../standalone/parity/variant-01.lp".to_owned(),
                    target: STANDALONE.to_owned(),
                }],
            },
            included,
        ],
    });
    std::fs::write(&index_path, corpus_index::render(&index)).expect("written");
    batch(root, ids);
    directory
}

#[test]
fn an_included_program_is_refused_in_either_batch_order() {
    let including = "instances/parity/variant-01/01-twice";
    for ids in [[STANDALONE_ID, including], [including, STANDALONE_ID]] {
        let directory = including_a_program(&ids);
        assert!(
            load(directory.path(), "test", Limits::default()).is_err(),
            "{ids:?}"
        );
    }
}

/// Apply `change` to the committed index of the repository at `root`.
fn edit_index(root: &Path, change: impl FnOnce(&mut corpus_index::Index)) {
    let path = root.join(corpus_index::INDEX_PATH);
    let mut index: corpus_index::Index =
        serde_json::from_slice(&std::fs::read(&path).expect("an index")).expect("JSON");
    change(&mut index);
    std::fs::write(&path, corpus_index::render(&index)).expect("written");
}

/// A repository of [`repository`] with a second instance that includes the
/// domain model, both instances in the batch in the order `ids` gives.
fn sharing_a_domain(ids: &[&str]) -> tempfile::TempDir {
    let directory = repository(&[]);
    let root = directory.path();
    let second = "corpus/instances/colouring/variant-01/02-edge.lp";
    put(
        root,
        second,
        "% @expect sat\n#include \"../../../domains/colouring/variant-01.lp\".\nvertex(1).\n",
    );
    let authored = Registration {
        program: second.to_owned(),
        origin: Origin::Authored,
        aliases: Vec::new(),
        replaces: None,
    };
    corpus_index::add(root, vec![authored]).expect("registered");
    batch(root, ids);
    directory
}

#[test]
fn a_stale_record_of_a_shared_file_is_refused_in_either_batch_order() {
    let second = "instances/colouring/variant-01/02-edge";
    for ids in [[INSTANCE_ID, second], [second, INSTANCE_ID]] {
        let directory = sharing_a_domain(&ids);
        edit_index(directory.path(), |index| {
            let entry = index.entries.iter_mut().find(|entry| entry.id == second);
            entry.expect("the second instance").files[1].sha256 = "00".repeat(32);
        });
        assert!(
            load(directory.path(), "test", Limits::default()).is_err(),
            "{ids:?}"
        );
    }
}

#[test]
fn a_listed_file_the_program_does_not_reach_is_refused() {
    let directory = repository(&[STANDALONE_ID]);
    edit_index(directory.path(), |index| {
        let domain = index.entries[0].files[1].clone();
        index.entries[1].files.push(domain);
    });
    assert!(matches!(
        load(directory.path(), "test", Limits::default()),
        Err(Error::Contract(detail)) if detail.contains("reaches")
    ));
}

#[test]
fn an_index_with_a_duplicate_id_is_refused() {
    let directory = repository(&[STANDALONE_ID]);
    edit_index(directory.path(), |index| {
        let copy = index.entries[1].clone();
        index.entries.push(copy);
    });
    assert!(matches!(
        load(directory.path(), "test", Limits::default()),
        Err(Error::Index(corpus_index::Error::Duplicate { .. }))
    ));
}

#[test]
fn the_index_is_read_within_the_metadata_budget() {
    let directory = repository(&[STANDALONE_ID]);
    let index = std::fs::read(directory.path().join(corpus_index::INDEX_PATH)).expect("an index");
    let limits = Limits {
        manifest_bytes: index.len() - 1,
        ..Limits::default()
    };
    assert!(matches!(
        load(directory.path(), "test", limits),
        Err(Error::Limit { .. })
    ));
}

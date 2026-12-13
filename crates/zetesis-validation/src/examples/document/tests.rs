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
        "schema_version": 2,
        "description": "test",
        "profile": {"deadline_seconds": 60, "answer_bytes": 1024},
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
    assert_eq!(corpus.profile().deadline_seconds, 60);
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
fn a_file_is_sealed_with_the_digest_of_the_bytes_read() {
    let directory = repository(&[INSTANCE_ID]);
    let edited = "colour(X,blue) :- vertex(X).\n";
    put(directory.path(), DOMAIN, edited);
    let corpus = load(directory.path(), "test", Limits::default()).expect("loads");
    let domain = corpus.files().iter().find(|file| file.path() == DOMAIN);
    assert_eq!(
        domain.expect("the domain is read").source_sha256(),
        crate::digest::sha256(edited.as_bytes())
    );
}

#[test]
fn an_annotation_in_an_included_file_is_refused() {
    let directory = repository(&[INSTANCE_ID]);
    // Annotated after registration, so only the loader can refuse it.
    let root = directory.path();
    put(root, DOMAIN, "% @expect sat\ncolour(X,red) :- vertex(X).\n");
    assert!(matches!(
        load(root, "test", Limits::default()),
        Err(Error::Contract(detail)) if detail.contains(DOMAIN)
    ));
}

/// A repository whose hand-edited index also names the annotated domain
/// file as a program, with the batch `ids`.
fn domain_as_program(ids: &[&str]) -> tempfile::TempDir {
    let directory = repository(ids);
    let root = directory.path();
    put(root, DOMAIN, "% @expect sat\ncolour(X,red) :- vertex(X).\n");
    let path = root.join(corpus_index::INDEX_PATH);
    let mut index: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    index["entries"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({
            "id": "domains/colouring", "program": DOMAIN,
            "origin": {"kind": "authored"}, "aliases": []
        }));
    std::fs::write(&path, index.to_string()).unwrap();
    directory
}

#[test]
fn an_annotated_include_read_first_as_a_program_is_refused() {
    let directory = domain_as_program(&["domains/colouring", INSTANCE_ID]);
    assert!(matches!(
        load(directory.path(), "test", Limits::default()),
        Err(Error::Contract(detail)) if detail.contains(DOMAIN)
    ));
}

#[test]
fn an_annotated_include_read_first_as_an_include_is_refused() {
    let directory = domain_as_program(&[INSTANCE_ID, "domains/colouring"]);
    assert!(matches!(
        load(directory.path(), "test", Limits::default()),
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
        text.replace("\"schema_version\": 2", "\"schema_version\": 3"),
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
/// annotated standalone program, registered in the index by hand: `add`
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
    index.entries.push(corpus_index::Entry {
        id: "instances/parity/variant-01/01-twice".to_owned(),
        program: program.to_owned(),
        origin: Origin::Authored,
        aliases: Vec::new(),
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
fn a_shared_file_is_charged_once_in_either_batch_order() {
    let second = "instances/colouring/variant-01/02-edge";
    // The two instances and the domain model they share: a second read of
    // the domain would be charged as a fourth file.
    let limits = Limits {
        files: 3,
        ..Limits::default()
    };
    for ids in [[INSTANCE_ID, second], [second, INSTANCE_ID]] {
        let directory = sharing_a_domain(&ids);
        assert!(load(directory.path(), "test", limits).is_ok(), "{ids:?}");
    }
}

#[test]
fn the_file_ceiling_stops_the_loader_before_it_reads_an_include() {
    let directory = repository(&[INSTANCE_ID]);
    // Were the include read before the ceiling was checked, its absence
    // would be reported instead of the ceiling.
    std::fs::remove_file(directory.path().join(DOMAIN)).expect("removed");
    let limits = Limits {
        files: 1,
        ..Limits::default()
    };
    assert!(matches!(
        load(directory.path(), "test", limits),
        Err(Error::Limit {
            resource: Resource::Files,
            ..
        })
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

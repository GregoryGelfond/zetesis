//! Tests of the corpus index.

use std::path::{Path, PathBuf};

use super::{Error, INDEX_PATH, build, check, render, resolve};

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
fn a_changed_program_byte_is_refused() {
    let root = copy();
    append(
        root.path(),
        "examples/vaelii-exact/cover60.lp",
        "% changed\n",
    );
    let error = build(root.path()).expect_err("a changed file");
    assert!(
        matches!(&error, Error::Digest { path, .. } if path == "examples/vaelii-exact/cover60.lp"),
        "{error}"
    );
}

#[test]
fn a_changed_kr_domains_original_is_refused() {
    let root = copy();
    let original = "validation/corpus/kr-domains/standalone/n-queens/variant-02.lp";
    append(root.path(), original, "% changed\n");
    let error = build(root.path()).expect_err("a changed original");
    assert!(
        matches!(&error, Error::Digest { path, .. } if path == original),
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
    assert!(error.to_string().contains("include closure"), "{error}");
}

#[test]
fn an_include_outside_the_repository_is_refused() {
    let root = copy();
    append(
        root.path(),
        "examples/scalability/n-queens.lp",
        "#include \"../../../outside.lp\".\n",
    );
    let error = build(root.path()).expect_err("an escaping include");
    assert!(matches!(error, Error::Include { .. }), "{error}");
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
fn a_stale_committed_index_is_refused() {
    let root = copy();
    append(root.path(), INDEX_PATH, " ");
    let error = check(root.path()).expect_err("a stale index");
    assert!(matches!(error, Error::Stale { .. }), "{error}");
}

#[test]
fn an_entry_missing_from_the_committed_index_is_refused() {
    let root = copy();
    let path = root.path().join(INDEX_PATH);
    let text = std::fs::read_to_string(&path).expect("the index");
    std::fs::write(&path, text.replacen("\"kr-domains/", "\"kr-domain/", 1)).expect("written");
    let error = check(root.path()).expect_err("a changed id");
    assert!(
        matches!(error, Error::Stale { line } if line > 1),
        "{error}"
    );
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

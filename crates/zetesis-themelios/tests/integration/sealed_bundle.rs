//! Bundles built from source bytes already read, which read no file.

use std::fs;
use std::io;
use std::path::Path;

use zetesis_themelios::{
    BundleError, BundleIoOperation, BundleLimits, BundleResource, IncludeResolution, SealedSources,
    SourceBundle,
};

// A working directory that no test creates: a sealed bundle must not need
// the files to exist.
const ROOT: &str = "/zetesis-sealed-fixture";

fn sealed(files: &[(&str, &str)]) -> SealedSources {
    let mut sources = SealedSources::new(ROOT);
    for (path, text) in files {
        sources.insert(path, text.as_bytes().to_vec());
    }
    sources
}

fn texts(bundle: &SourceBundle) -> Vec<&str> {
    bundle
        .sources()
        .iter()
        .map(|source| source.source().text())
        .collect()
}

#[test]
fn a_sealed_bundle_reads_its_sources_from_the_sealed_bytes() {
    let sources = sealed(&[
        (
            "instances/a/one.lp",
            "#include \"../../domains/d.lp\".\np.\n",
        ),
        ("domains/d.lp", "q.\n"),
    ]);
    let bundle =
        SourceBundle::load_sealed(["instances/a/one.lp"], &sources, BundleLimits::default())
            .unwrap();
    assert_eq!(
        texts(&bundle),
        ["#include \"../../domains/d.lp\".\np.\n", "q.\n"]
    );
}

#[test]
fn a_sealed_include_falls_back_to_the_including_directory() {
    // From the working directory, `../../domains/d.lp` leaves it; from the
    // including file's directory it names the sealed domain.
    let sources = sealed(&[
        ("instances/a/one.lp", "#include \"../../domains/d.lp\".\n"),
        ("domains/d.lp", "q.\n"),
    ]);
    let bundle =
        SourceBundle::load_sealed(["instances/a/one.lp"], &sources, BundleLimits::default())
            .unwrap();
    let entry = bundle.get(bundle.entry()).unwrap();
    assert_eq!(
        entry.includes()[0].resolution(),
        IncludeResolution::IncludingDirectory
    );
}

#[test]
fn an_include_that_was_not_sealed_is_refused_as_not_found() {
    let sources = sealed(&[("one.lp", "#include \"missing.lp\".\n")]);
    let refused = SourceBundle::load_sealed(["one.lp"], &sources, BundleLimits::default());
    assert!(matches!(
        refused,
        Err(BundleError::Io { operation: BundleIoOperation::Open, ref error, .. })
            if error.kind() == io::ErrorKind::NotFound
    ));
}

#[test]
fn a_sealed_bundle_ignores_the_file_on_disk_at_a_sealed_path() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("one.lp");
    fs::write(&path, "changed.\n").unwrap();
    let mut sources = SealedSources::new(directory.path());
    sources.insert(Path::new("one.lp"), b"sealed.\n".to_vec());
    let bundle = SourceBundle::load_sealed([&path], &sources, BundleLimits::default()).unwrap();
    assert_eq!(texts(&bundle), ["sealed.\n"]);
}

#[test]
fn a_sealed_source_over_the_file_byte_limit_is_refused() {
    let sources = sealed(&[("one.lp", "p.\nq.\n")]);
    let limits = BundleLimits {
        max_file_bytes: 3,
        ..BundleLimits::default()
    };
    assert!(matches!(
        SourceBundle::load_sealed(["one.lp"], &sources, limits),
        Err(BundleError::Limit {
            resource: BundleResource::FileBytes,
            ..
        })
    ));
}

#[test]
fn a_sealed_cycle_is_refused() {
    let sources = sealed(&[
        ("a.lp", "#include \"b.lp\".\n"),
        ("b.lp", "#include \"a.lp\".\n"),
    ]);
    assert!(matches!(
        SourceBundle::load_sealed(["a.lp"], &sources, BundleLimits::default()),
        Err(BundleError::Cycle { .. })
    ));
}

#[test]
fn a_bundle_names_the_constants_its_files_define() {
    let sources = sealed(&[
        ("p.lp", "#include \"d.lp\".\n#const n = 1.\np(n).\n"),
        ("d.lp", "#const m = n.\nq(m).\n"),
    ]);
    let bundle = SourceBundle::load_sealed(["p.lp"], &sources, BundleLimits::default()).unwrap();
    assert_eq!(
        bundle.constant_names(),
        ["m", "n"].map(str::to_owned).into_iter().collect()
    );
}

#[test]
fn a_bundle_names_the_constants_bound_to_it() {
    let sources = sealed(&[("p.lp", "p(k).\n")]);
    let bundle = SourceBundle::load_sealed(["p.lp"], &sources, BundleLimits::default())
        .unwrap()
        .with_constants(
            zetesis_themelios::ConstantBindings::parse(
                ["k=2"],
                zetesis_themelios::AdmissionOptions::default(),
            )
            .unwrap(),
        );
    assert_eq!(
        bundle.constant_names(),
        ["k"].map(str::to_owned).into_iter().collect()
    );
}

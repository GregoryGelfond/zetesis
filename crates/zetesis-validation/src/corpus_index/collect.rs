//! Readers of the current manifests, each turning its cases into entries
//! with the ids their paths propose.
//!
//! Every manifest is first admitted as the campaign that runs it admits it:
//! [`examples::load`] and [`examples::verify_originals`] for the correctness
//! catalog, [`performance::bundles::load`] and the campaign seals for bundles,
//! [`curated::open`] for the curated programs. Each reader then recomputes
//! the files from disk with [`closure`] and requires them to agree with what
//! its manifest records: the same files, digests and includes. A manifest
//! stays the authority for its contracts; an entry points to its contract and
//! records the contract's digest.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde::Deserialize;

use super::{
    ContractRef, DerivedFrom, Entry, Error, File, Files, Flag, Index, Origin, OriginKind, Panel,
    PanelEntry, Qualification, SourceManifest, closure, parent, read, resolve,
};
use crate::digest::sha256;
use crate::performance::{self, scalability};
use crate::{curated, examples};

const EXAMPLES: &str = "examples";
const CORRECTNESS: &str = "examples/correctness";
const CORRECTNESS_MANIFEST: &str = "examples/correctness/manifest.json";
const KR_DOMAINS: &str = "validation/corpus/kr-domains";
const KR_DOMAINS_RECORD: &str = "validation/corpus/README.md";
const SCALABILITY_MANIFEST: &str = "examples/scalability/manifest.json";
const CURATED: &str = "validation/upstream/clingo-5.8.2/curated";
const CURATED_MANIFEST: &str = "validation/upstream/clingo-5.8.2/curated/manifest.json";

/// The bundle manifest whose cases are run separately for their length.
const SLOW_BUNDLE: &str = "examples/vaelii-slow/manifest.json";

/// How the programs of each `examples` collection came to be, by its
/// directory. A bundle's own README, when it has one, is its record;
/// otherwise its collection's README is.
const COLLECTIONS: [(&str, OriginKind); 5] = [
    ("family-crossing", OriginKind::Authored),
    ("wide-mastermind", OriginKind::Authored),
    ("vaelii-exact", OriginKind::Generated),
    ("vaelii-reconstructed", OriginKind::Reconstructed),
    ("scalability", OriginKind::Authored),
];

/// Bundles whose provenance differs from their collection's.
const SUPPLIED: [&str; 1] = [
    // Supplied by a user, with the original digests in its README.
    "examples/scalability/poker",
];

/// The upstream of the exact Vaelii transcriptions, as their README records
/// it.
const VAELII_UPSTREAM: (&str, &str) = ("https://github.com/vaelii/vaelii", "03c728ce8a66");

/// A campaign constructor of an authored workload.
type Builder = fn(
    &Path,
    performance::matrix::WorkloadLimits,
) -> Result<performance::matrix::Workload, performance::Error>;

/// Entries as they are collected, with each manifest's cases by key.
struct Collector<'a> {
    root: &'a Path,
    sources: Vec<SourceManifest>,
    entries: Vec<Entry>,
    names: BTreeSet<String>,
    by_manifest: BTreeMap<String, Vec<(String, String)>>,
}

pub(super) fn index(root: &Path) -> Result<Index, Error> {
    let mut collector = Collector {
        root,
        sources: Vec::new(),
        entries: Vec::new(),
        names: BTreeSet::new(),
        by_manifest: BTreeMap::new(),
    };
    collector.correctness()?;
    let bundles = bundle_manifests(root)?;
    for (manifest, _) in performance::corpus::BUNDLES {
        let manifest = format!("{EXAMPLES}/{manifest}");
        if !bundles.contains(&manifest) {
            return Err(manifest_error(&manifest, "a campaign manifest is missing"));
        }
    }
    for manifest in &bundles {
        collector.bundle(manifest)?;
    }
    collector.scalability()?;
    collector.curated()?;
    collector.loose(
        scalability::SUDOKU_ENTRY,
        scalability::SUDOKU_SHA256,
        "sudoku",
        scalability::sudoku,
    )?;
    collector.loose(
        scalability::EINSTEIN_ENTRY,
        scalability::EINSTEIN_SHA256,
        "einstein",
        scalability::einstein,
    )?;
    let panels = collector.panels()?;
    Ok(Index {
        schema_version: 3,
        corpus_version: "1".to_owned(),
        sources: collector.sources,
        entries: collector.entries,
        panels,
        retired: Vec::new(),
    })
}

/// Every `examples` manifest with a `root`, one or two directories deep, in
/// path order: the bundle manifests.
fn bundle_manifests(root: &Path) -> Result<Vec<String>, Error> {
    let mut found = Vec::new();
    let mut directories = subdirectories(root, EXAMPLES)?;
    let mut nested = Vec::new();
    for directory in &directories {
        nested.extend(subdirectories(root, directory)?);
    }
    directories.extend(nested);
    for directory in directories {
        let manifest = format!("{directory}/manifest.json");
        if root.join(&manifest).is_file() && has_root(root, &manifest)? {
            found.push(manifest);
        }
    }
    found.sort();
    Ok(found)
}

fn subdirectories(root: &Path, directory: &str) -> Result<Vec<String>, Error> {
    let io = |error| Error::Io {
        path: directory.to_owned(),
        error,
    };
    let mut names = Vec::new();
    for item in std::fs::read_dir(root.join(directory)).map_err(io)? {
        let item = item.map_err(io)?;
        if item.file_type().map_err(io)?.is_dir() {
            names.push(format!(
                "{directory}/{}",
                item.file_name().to_string_lossy()
            ));
        }
    }
    Ok(names)
}

fn has_root(root: &Path, manifest: &str) -> Result<bool, Error> {
    let value: serde_json::Value = json(manifest, &read(root, manifest)?)?;
    Ok(value.get("root").is_some())
}

fn json<T: for<'de> Deserialize<'de>>(path: &str, bytes: &[u8]) -> Result<T, Error> {
    serde_json::from_slice(bytes).map_err(|error| Error::Json {
        path: path.to_owned(),
        error,
    })
}

fn manifest_error(path: &str, detail: impl Into<String>) -> Error {
    Error::Manifest {
        path: path.to_owned(),
        detail: detail.into(),
    }
}

/// A path under `examples/` without that prefix: the name the campaigns and
/// their reports give the program.
fn runner_name(program: &str) -> &str {
    program.strip_prefix("examples/").unwrap_or(program)
}

/// The id a program under `examples/` proposes: its runner name without
/// `.lp`.
fn example_id(program: &str) -> String {
    let name = runner_name(program);
    name.strip_suffix(".lp").unwrap_or(name).to_owned()
}

/// Whether a contract is the family of optimal answer sets.
fn optimizing(contract: &serde_json::Value) -> bool {
    contract.get("family").and_then(serde_json::Value::as_str) == Some("optimal")
}

/// A manifest case's contract reference, with the digest of the contract as
/// compact JSON. `serde_json` keeps an object's keys sorted, so the digest
/// does not depend on the manifest's key order.
fn contract(manifest: &str, case: &str, value: &serde_json::Value) -> ContractRef {
    ContractRef::Manifest {
        manifest: manifest.to_owned(),
        case: case.to_owned(),
        sha256: sha256(canonical_json(value).as_bytes()),
    }
}

/// `value` as compact JSON with every object's keys in sorted order,
/// whatever order the map keeps them in.
pub(super) fn canonical_json(value: &serde_json::Value) -> String {
    match value {
        serde_json::Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            let members: Vec<String> = keys
                .into_iter()
                .map(|key| {
                    format!(
                        "{}:{}",
                        serde_json::Value::String(key.clone()),
                        canonical_json(&map[key])
                    )
                })
                .collect();
            format!("{{{}}}", members.join(","))
        }
        serde_json::Value::Array(items) => {
            let items: Vec<String> = items.iter().map(canonical_json).collect();
            format!("[{}]", items.join(","))
        }
        scalar => scalar.to_string(),
    }
}

/// The canonical directory `path` names, which must lie inside the
/// canonical `root`, so that a loader given it reads only the repository.
fn directory(root: &Path, path: &str) -> Result<PathBuf, Error> {
    let full = Files::canonical(&root.join(path)).map_err(|error| error.at(path))?;
    if !full.starts_with(root) {
        return Err(Error::Unconfined {
            path: path.to_owned(),
        });
    }
    Ok(full)
}

/// `names` without repeats, in first-seen order.
fn distinct(names: Vec<String>) -> Vec<String> {
    let mut kept: Vec<String> = Vec::with_capacity(names.len());
    for name in names {
        if !kept.contains(&name) {
            kept.push(name);
        }
    }
    kept
}

/// One recorded file: its digest and its includes as (spelling,
/// repository-relative target) pairs.
struct Recorded {
    sha256: String,
    includes: Vec<(String, String)>,
}

/// Record `file` under `path`, refusing a second record of one path.
fn record(
    recorded: &mut BTreeMap<String, Recorded>,
    manifest: &str,
    path: String,
    file: Recorded,
) -> Result<(), Error> {
    if recorded.contains_key(&path) {
        return Err(manifest_error(
            manifest,
            format!("{path} is recorded twice"),
        ));
    }
    recorded.insert(path, file);
    Ok(())
}

/// Require the files found on disk to be exactly those recorded.
fn agree(
    manifest: &str,
    files: &[File],
    recorded: &BTreeMap<String, Recorded>,
) -> Result<(), Error> {
    let found: BTreeSet<&str> = files.iter().map(|file| file.path.as_str()).collect();
    let listed: BTreeSet<&str> = recorded.keys().map(String::as_str).collect();
    if found != listed {
        let missing: Vec<_> = listed.difference(&found).collect();
        let extra: Vec<_> = found.difference(&listed).collect();
        return Err(manifest_error(
            manifest,
            format!("include closure differs: recorded only {missing:?}, found only {extra:?}"),
        ));
    }
    for file in files {
        let record = &recorded[&file.path];
        if record.sha256 != file.sha256 {
            return Err(Error::Digest {
                path: file.path.clone(),
                recorded: record.sha256.clone(),
                actual: file.sha256.clone(),
            });
        }
        let parsed: Vec<(String, String)> = file
            .includes
            .iter()
            .map(|include| (include.spelling.clone(), include.target.clone()))
            .collect();
        if parsed != record.includes {
            return Err(Error::Include {
                path: file.path.clone(),
                detail: format!("parsed includes {parsed:?} differ from {manifest}"),
            });
        }
    }
    Ok(())
}

/// The one-file record of a program with no includes.
fn single(program: &str, sha256: &str) -> BTreeMap<String, Recorded> {
    BTreeMap::from([(
        program.to_owned(),
        Recorded {
            sha256: sha256.to_owned(),
            includes: Vec::new(),
        },
    )])
}

/// The origin of a program in a bundle: its kind and record by its bundle
/// and collection.
fn bundle_origin(root: &Path, manifest: &str, program: &str) -> Result<Origin, Error> {
    let directory = parent(manifest);
    let collection = runner_name(program).split('/').next().unwrap_or_default();
    let mut kind = COLLECTIONS
        .iter()
        .find(|(name, _)| *name == collection)
        .map(|(_, kind)| *kind)
        .ok_or_else(|| manifest_error(manifest, format!("{program}: no provenance record")))?;
    if SUPPLIED.contains(&directory) {
        kind = OriginKind::Vendored;
    }
    let own = format!("{directory}/README.md");
    let record = if root.join(&own).is_file() {
        own
    } else {
        format!("{EXAMPLES}/{collection}/README.md")
    };
    let (upstream, revision) = if collection == "vaelii-exact" {
        (
            Some(VAELII_UPSTREAM.0.to_owned()),
            Some(VAELII_UPSTREAM.1.to_owned()),
        )
    } else {
        (None, None)
    };
    Ok(Origin {
        kind,
        upstream,
        revision,
        license: None,
        derived_from: None,
        record,
    })
}

/// The bundle admission limits `zetesis-bench run` uses by default: the
/// campaign's corpus limits, with the default amendment allowance.
fn workload_limits() -> performance::matrix::WorkloadLimits {
    let corpus = performance::Limits::default().corpus;
    performance::matrix::WorkloadLimits {
        source_bytes: corpus.source_bytes,
        total_source_bytes: corpus.total_source_bytes,
        metadata_bytes: corpus.manifest_bytes,
        amendments: performance::matrix::WorkloadLimits::default().amendments,
    }
}

fn authored(record: &str) -> Origin {
    Origin {
        kind: OriginKind::Authored,
        upstream: None,
        revision: None,
        license: None,
        derived_from: None,
        record: record.to_owned(),
    }
}

fn plain(id: &str) -> PanelEntry {
    PanelEntry {
        id: id.to_owned(),
        constants: BTreeMap::new(),
        qualification: Qualification::Contract,
    }
}

fn optimization(contract: &serde_json::Value) -> Vec<Flag> {
    if optimizing(contract) {
        vec![Flag::Optimization]
    } else {
        Vec::new()
    }
}

impl Collector<'_> {
    /// Read a manifest, recording it among the sources, and require its
    /// campaign seal when it has one.
    fn source(&mut self, manifest: &str, seal: Option<&str>) -> Result<Vec<u8>, Error> {
        let bytes = read(self.root, manifest)?;
        let digest = sha256(&bytes);
        if let Some(seal) = seal.filter(|seal| *seal != digest) {
            return Err(Error::Digest {
                path: manifest.to_owned(),
                recorded: seal.to_owned(),
                actual: digest,
            });
        }
        self.sources.push(SourceManifest {
            path: manifest.to_owned(),
            sha256: digest,
        });
        Ok(bytes)
    }

    fn claim(&mut self, name: &str) -> Result<(), Error> {
        if self.names.insert(name.to_owned()) {
            Ok(())
        } else {
            Err(Error::Duplicate {
                value: name.to_owned(),
            })
        }
    }

    /// Add an entry, claiming its id and aliases, and remember it under its
    /// manifest and case key for the panels.
    fn add(&mut self, manifest: &str, case: &str, entry: Entry) -> Result<(), Error> {
        // The provenance record must be a regular file in the repository.
        read(self.root, &entry.origin.record)?;
        self.claim(&entry.id)?;
        for alias in &entry.aliases {
            self.claim(alias)?;
        }
        self.by_manifest
            .entry(manifest.to_owned())
            .or_default()
            .push((case.to_owned(), entry.id.clone()));
        self.entries.push(entry);
        Ok(())
    }

    /// The 94 correctness cases: the cleaned copies under `examples`, each
    /// derived from its kr-domains original.
    fn correctness(&mut self) -> Result<(), Error> {
        #[derive(Deserialize)]
        struct Header {
            license: String,
            cases: Vec<CaseContract>,
        }
        #[derive(Deserialize)]
        struct CaseContract {
            path: String,
            contract: serde_json::Value,
        }
        let bytes = self.source(CORRECTNESS_MANIFEST, Some(examples::MANIFEST_SHA256))?;
        let header: Header = json(CORRECTNESS_MANIFEST, &bytes)?;
        let admission =
            |error: examples::Error| manifest_error(CORRECTNESS_MANIFEST, error.to_string());
        let limits = examples::Limits::default();
        let corpus =
            examples::load(&directory(self.root, CORRECTNESS)?, limits).map_err(admission)?;
        examples::verify_originals(&corpus, &directory(self.root, KR_DOMAINS)?, limits)
            .map_err(admission)?;
        let sources: BTreeMap<&str, &examples::Source> = corpus
            .files()
            .iter()
            .map(|source| (source.path(), source))
            .collect();
        let contracts: BTreeMap<&str, &serde_json::Value> = header
            .cases
            .iter()
            .map(|case| (case.path.as_str(), &case.contract))
            .collect();
        for case in corpus.cases() {
            let program = format!("{CORRECTNESS}/{}", case.path());
            let files = closure(self.root, &program)?;
            let mut recorded = BTreeMap::new();
            for path in case.transitive_source_paths() {
                let source = sources.get(path.as_str()).ok_or_else(|| {
                    manifest_error(CORRECTNESS_MANIFEST, format!("no file record for {path}"))
                })?;
                let includes = source
                    .includes()
                    .iter()
                    .map(|include| {
                        (
                            include.spelling().to_owned(),
                            format!("{CORRECTNESS}/{}", include.path()),
                        )
                    })
                    .collect();
                record(
                    &mut recorded,
                    CORRECTNESS_MANIFEST,
                    format!("{CORRECTNESS}/{path}"),
                    Recorded {
                        sha256: source.source_sha256().to_owned(),
                        includes,
                    },
                )?;
            }
            agree(CORRECTNESS_MANIFEST, &files, &recorded)?;
            let value = contracts.get(case.path()).ok_or_else(|| {
                manifest_error(
                    CORRECTNESS_MANIFEST,
                    format!("no contract for {}", case.path()),
                )
            })?;
            let original = format!("{KR_DOMAINS}/{}", case.path());
            let entry = Entry {
                id: format!(
                    "kr-domains/{}",
                    case.path().strip_suffix(".lp").unwrap_or(case.path())
                ),
                program: program.clone(),
                files,
                contract: Some(contract(CORRECTNESS_MANIFEST, case.path(), value)),
                origin: Origin {
                    kind: OriginKind::Vendored,
                    upstream: Some(corpus.upstream().to_owned()),
                    revision: Some(corpus.revision().to_owned()),
                    license: Some(header.license.clone()),
                    derived_from: Some(DerivedFrom {
                        path: original.clone(),
                        // verify_originals checked these bytes against it.
                        sha256: case.original_sha256().to_owned(),
                    }),
                    record: KR_DOMAINS_RECORD.to_owned(),
                },
                flags: optimization(value),
                aliases: distinct(vec![program, original, case.path().to_owned()]),
            };
            self.add(CORRECTNESS_MANIFEST, case.path(), entry)?;
        }
        Ok(())
    }

    /// A schema 1 bundle manifest, admitted by the benchmark's loader and,
    /// for a campaign bundle, its seal.
    fn bundle(&mut self, manifest: &str) -> Result<(), Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Bundle {
            schema_version: u32,
            root: String,
            cases: Vec<Case>,
        }
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Case {
            entry: String,
            contract: serde_json::Value,
            files: Vec<BundleFile>,
        }
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct BundleFile {
            path: String,
            sha256: String,
            includes: Vec<BundleInclude>,
        }
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct BundleInclude {
            spelling: String,
            target: String,
        }
        let seal = performance::corpus::BUNDLES
            .iter()
            .find(|(path, _)| format!("{EXAMPLES}/{path}") == manifest)
            .map(|(_, seal)| *seal);
        let bytes = self.source(manifest, seal)?;
        let bundle: Bundle = json(manifest, &bytes)?;
        if bundle.schema_version != 1 {
            return Err(manifest_error(manifest, "only bundle schema 1 is indexed"));
        }
        let base = resolve(parent(manifest), &bundle.root)
            .ok_or_else(|| manifest_error(manifest, "its root leaves the repository"))?;
        // The loader resolves the same root; confining it first keeps every
        // read of the admission inside the repository.
        directory(self.root, &base)?;
        performance::bundles::load(&self.root.join(manifest), workload_limits())
            .map_err(|error| manifest_error(manifest, error.to_string()))?;
        let under = |path: &str| -> Result<String, Error> {
            resolve(&base, path)
                .ok_or_else(|| manifest_error(manifest, format!("{path} leaves the repository")))
        };
        for case in bundle.cases {
            let program = under(&case.entry)?;
            let files = closure(self.root, &program)?;
            let mut recorded = BTreeMap::new();
            for file in &case.files {
                let includes = file
                    .includes
                    .iter()
                    .map(|include| Ok((include.spelling.clone(), under(&include.target)?)))
                    .collect::<Result<Vec<_>, Error>>()?;
                record(
                    &mut recorded,
                    manifest,
                    under(&file.path)?,
                    Recorded {
                        sha256: file.sha256.clone(),
                        includes,
                    },
                )?;
            }
            agree(manifest, &files, &recorded)?;
            let mut flags = Vec::new();
            if manifest == SLOW_BUNDLE {
                flags.push(Flag::Slow);
            }
            flags.extend(optimization(&case.contract));
            let entry = Entry {
                id: example_id(&program),
                program: program.clone(),
                files,
                contract: Some(contract(manifest, &case.entry, &case.contract)),
                origin: bundle_origin(self.root, manifest, &program)?,
                flags,
                // The manifest's own entry name is what a run of this
                // manifest reports.
                aliases: distinct(vec![
                    program.clone(),
                    runner_name(&program).to_owned(),
                    case.entry.clone(),
                ]),
            };
            self.add(manifest, &case.entry, entry)?;
        }
        Ok(())
    }

    /// The six parametric scalability programs, one file each.
    fn scalability(&mut self) -> Result<(), Error> {
        #[derive(Deserialize)]
        struct Manifest {
            cases: Vec<Case>,
        }
        #[derive(Deserialize)]
        struct Case {
            path: String,
            contract: serde_json::Value,
            source_sha256: String,
        }
        let bytes = self.source(SCALABILITY_MANIFEST, Some(scalability::MANIFEST_SHA256))?;
        let manifest: Manifest = json(SCALABILITY_MANIFEST, &bytes)?;
        for case in manifest.cases {
            let program = format!("{EXAMPLES}/scalability/{}", case.path);
            let files = closure(self.root, &program)?;
            agree(
                SCALABILITY_MANIFEST,
                &files,
                &single(&program, &case.source_sha256),
            )?;
            let entry = Entry {
                id: example_id(&program),
                program: program.clone(),
                files,
                contract: Some(contract(SCALABILITY_MANIFEST, &case.path, &case.contract)),
                origin: authored("examples/scalability/README.md"),
                flags: optimization(&case.contract),
                aliases: distinct(vec![program.clone(), runner_name(&program).to_owned()]),
            };
            self.add(SCALABILITY_MANIFEST, &case.path, entry)?;
        }
        Ok(())
    }

    /// The curated clingo programs, vendored from clingo's own tests and
    /// admitted by [`curated::open`].
    fn curated(&mut self) -> Result<(), Error> {
        #[derive(Deserialize)]
        struct Manifest {
            upstream_revision: String,
            origins: Vec<Upstream>,
            cases: Vec<Case>,
        }
        #[derive(Deserialize)]
        struct Upstream {
            path: String,
            url: String,
        }
        #[derive(Deserialize)]
        struct Case {
            id: String,
            path: String,
            source_sha256: String,
            license: String,
            provenance: Provenance,
            contract: serde_json::Value,
        }
        #[derive(Deserialize)]
        struct Provenance {
            source_file: String,
        }
        let bytes = self.source(CURATED_MANIFEST, Some(curated::MANIFEST_SHA256))?;
        curated::open(&directory(self.root, CURATED)?, curated::Limits::default())
            .map_err(|error| manifest_error(CURATED_MANIFEST, error.to_string()))?;
        let manifest: Manifest = json(CURATED_MANIFEST, &bytes)?;
        let urls: BTreeMap<&str, &str> = manifest
            .origins
            .iter()
            .map(|origin| (origin.path.as_str(), origin.url.as_str()))
            .collect();
        for case in &manifest.cases {
            let program = format!("{CURATED}/{}", case.path);
            let files = closure(self.root, &program)?;
            agree(
                CURATED_MANIFEST,
                &files,
                &single(&program, &case.source_sha256),
            )?;
            let upstream = urls
                .get(case.provenance.source_file.as_str())
                .ok_or_else(|| {
                    manifest_error(
                        CURATED_MANIFEST,
                        format!("{}: no origin for {}", case.id, case.provenance.source_file),
                    )
                })?;
            let entry = Entry {
                id: format!("clingo-curated/{}", case.id),
                program: program.clone(),
                files,
                contract: Some(contract(CURATED_MANIFEST, &case.id, &case.contract)),
                origin: Origin {
                    kind: OriginKind::Vendored,
                    upstream: Some((*upstream).to_owned()),
                    revision: Some(manifest.upstream_revision.clone()),
                    license: Some(case.license.clone()),
                    derived_from: None,
                    record: CURATED_MANIFEST.to_owned(),
                },
                flags: Vec::new(),
                // A selected-corpus run reports the case id.
                aliases: distinct(vec![program, case.id.clone()]),
            };
            self.add(CURATED_MANIFEST, &case.id, entry)?;
        }
        Ok(())
    }

    /// An authored program the scalability suite runs without a manifest.
    /// Its digest is stated in code, and its contract is the one `build`
    /// gives the campaign, whose digest the entry records.
    fn loose(
        &mut self,
        entry: &str,
        recorded: &str,
        function: &str,
        build: Builder,
    ) -> Result<(), Error> {
        let program = format!("{EXAMPLES}/{entry}");
        let files = closure(self.root, &program)?;
        let code = format!("zetesis_validation::performance::scalability::{function}");
        agree(&code, &files, &single(&program, recorded))?;
        let workload = build(&directory(self.root, EXAMPLES)?, workload_limits())
            .map_err(|error| manifest_error(&code, error.to_string()))?;
        let stated = workload
            .contract()
            .ok_or_else(|| manifest_error(&code, "states no contract"))?;
        let value = serde_json::to_value(stated).map_err(|error| Error::Json {
            path: code.clone(),
            error,
        })?;
        let entry = Entry {
            id: example_id(&program),
            program: program.clone(),
            files,
            contract: Some(ContractRef::Code {
                code: code.clone(),
                sha256: sha256(canonical_json(&value).as_bytes()),
            }),
            origin: authored(&program),
            flags: Vec::new(),
            aliases: distinct(vec![program.clone(), runner_name(&program).to_owned()]),
        };
        self.add(&code, runner_name(&program), entry)
    }

    /// The case id that `manifest` gives the case `key`.
    fn id_of(&self, manifest: &str, key: &str) -> Result<&str, Error> {
        self.by_manifest
            .get(manifest)
            .into_iter()
            .flatten()
            .find(|(case, _)| case == key)
            .map(|(_, id)| id.as_str())
            .ok_or_else(|| manifest_error(manifest, format!("no case {key}")))
    }

    /// Every case of a manifest the panels require, in manifest order.
    fn ids_of(&self, manifest: &str) -> Result<Vec<PanelEntry>, Error> {
        let cases = self
            .by_manifest
            .get(manifest)
            .filter(|cases| !cases.is_empty())
            .ok_or_else(|| manifest_error(manifest, "a panel requires its cases"))?;
        Ok(cases.iter().map(|(_, id)| plain(id)).collect())
    }

    /// The three in-tree 0.9.0 populations, from the code that runs them.
    fn panels(&self) -> Result<Vec<Panel>, Error> {
        let correctness = self.ids_of(CORRECTNESS_MANIFEST)?;
        let mut corpus = correctness.clone();
        for (manifest, _) in performance::corpus::BUNDLES {
            corpus.extend(self.ids_of(&format!("{EXAMPLES}/{manifest}"))?);
        }
        let fixtures = self
            .by_manifest
            .get(SCALABILITY_MANIFEST)
            .map_or(&[][..], Vec::as_slice);
        let mut scaled = Vec::new();
        for step in &scalability::STEPS {
            match step {
                scalability::Step::Scaled { fixture, sizes } => {
                    let (path, id) = fixtures.get(*fixture).ok_or_else(|| {
                        manifest_error(SCALABILITY_MANIFEST, "fewer fixtures than the suite uses")
                    })?;
                    let constant = self.scaling_constant(path)?;
                    for size in *sizes {
                        scaled.push(PanelEntry {
                            id: id.clone(),
                            constants: BTreeMap::from([(constant.clone(), size.to_string())]),
                            // The entry's contract is for the program as
                            // written; the campaign qualifies each size
                            // against a complete reference enumeration.
                            qualification: Qualification::Reference,
                        });
                    }
                }
                scalability::Step::Original(case) => {
                    scaled.push(plain(self.id_of(CORRECTNESS_MANIFEST, case.path())?));
                }
                scalability::Step::Sudoku => {
                    scaled.push(plain(&example_id(scalability::SUDOKU_ENTRY)));
                }
            }
        }
        scaled.push(plain(&example_id(scalability::EINSTEIN_ENTRY)));
        let panels = vec![
            Panel {
                id: "correctness-94".to_owned(),
                description: "The correctness catalog that `zetesis-validate` qualifies against \
                              clingo."
                    .to_owned(),
                entries: correctness,
            },
            Panel {
                id: "corpus-117".to_owned(),
                description: "`zetesis-bench run --suite corpus`: the correctness catalog, Family \
                              Crossing, and the reconstructed and exact Vaelii-shaped programs."
                    .to_owned(),
                entries: corpus,
            },
            Panel {
                id: "scalability-21".to_owned(),
                description: "`zetesis test scalability --include-einstein`: parametric programs \
                              at several sizes, three unchanged correctness cases, Sudoku and \
                              Einstein."
                    .to_owned(),
                entries: scaled,
            },
        ];
        let known: BTreeSet<&str> = self.entries.iter().map(|entry| entry.id.as_str()).collect();
        for panel in &panels {
            for item in &panel.entries {
                if !known.contains(item.id.as_str()) {
                    return Err(Error::UnknownPanelEntry {
                        panel: panel.id.clone(),
                        id: item.id.clone(),
                    });
                }
            }
        }
        Ok(panels)
    }

    /// The scaling constant the scalability manifest names for a fixture.
    fn scaling_constant(&self, path: &str) -> Result<String, Error> {
        #[derive(Deserialize)]
        struct Manifest {
            cases: Vec<Case>,
        }
        #[derive(Deserialize)]
        struct Case {
            path: String,
            scaling_constant: String,
        }
        let manifest: Manifest = json(
            SCALABILITY_MANIFEST,
            &read(self.root, SCALABILITY_MANIFEST)?,
        )?;
        manifest
            .cases
            .into_iter()
            .find(|case| case.path == path)
            .map(|case| case.scaling_constant)
            .ok_or_else(|| manifest_error(SCALABILITY_MANIFEST, format!("no case {path}")))
    }
}

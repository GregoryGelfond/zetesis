//! A batch of the corpus, loaded through the committed corpus index.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::{Contract, Error, Files, Limits, Resource, annotations};
use crate::corpus_files::Failure as _;
use crate::corpus_index::{self, Profile, Refusal};
use crate::digest::sha256;

/// One file of a batch: a program or a file it includes, as read, with the
/// SHA-256 of its bytes.
#[derive(Debug)]
pub struct Source {
    path: String,
    sha256: String,
    includes: Vec<String>,
    /// The resolved targets of `includes`, so that a file reached again is
    /// traversed without being copied or parsed again.
    targets: Vec<String>,
    text: String,
}
impl Source {
    /// Path relative to the repository root.
    #[must_use]
    pub fn path(&self) -> &str {
        &self.path
    }
    /// The file's text.
    #[must_use]
    pub fn source(&self) -> &str {
        &self.text
    }
    /// SHA-256 of the file's bytes.
    #[must_use]
    pub fn source_sha256(&self) -> &str {
        &self.sha256
    }
    /// The file's include directives, as spelled, in source order.
    #[must_use]
    pub fn include_spellings(&self) -> &[String] {
        &self.includes
    }
}

/// A runnable program of the batch and, when the load read it, the contract
/// its header states: `C` is [`Contract`] for [`super::load`] and `()` for
/// [`super::load_sources`], which leaves the contract to its caller.
#[derive(Debug)]
pub struct Case<C = Contract> {
    id: String,
    path: String,
    sha256: String,
    files: Vec<String>,
    contract: C,
}
impl<C> Case<C> {
    /// The program's corpus id.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }
    /// The program, relative to the repository root.
    #[must_use]
    pub fn path(&self) -> &str {
        &self.path
    }
    /// SHA-256 of the program file; those of its includes are in
    /// [`Corpus::files`].
    #[must_use]
    pub fn source_sha256(&self) -> &str {
        &self.sha256
    }
    /// The program and every file it includes, the program first.
    #[must_use]
    pub fn transitive_source_paths(&self) -> &[String] {
        &self.files
    }
}
impl Case {
    /// Expectations on selected reported displays.
    #[must_use]
    pub const fn contract(&self) -> &Contract {
        &self.contract
    }
}

/// A loaded batch: its cases in batch order and every file they read.
#[derive(Debug)]
pub struct Corpus<C = Contract> {
    root: PathBuf,
    batch: String,
    batch_sha256: String,
    index_sha256: String,
    description: String,
    profile: Profile,
    files: Vec<Source>,
    cases: Vec<Case<C>>,
}
impl<C> Corpus<C> {
    /// Canonical repository root used for this load.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }
    /// The batch's name.
    #[must_use]
    pub fn batch(&self) -> &str {
        &self.batch
    }
    /// The batch file, relative to the repository root.
    #[must_use]
    pub fn batch_path(&self) -> String {
        corpus_index::batch_path(&self.batch)
    }
    /// SHA-256 of the batch file.
    #[must_use]
    pub fn batch_sha256(&self) -> &str {
        &self.batch_sha256
    }
    /// SHA-256 of the corpus index the batch was read through.
    #[must_use]
    pub fn index_sha256(&self) -> &str {
        &self.index_sha256
    }
    /// What the batch is for.
    #[must_use]
    pub fn description(&self) -> &str {
        &self.description
    }
    /// The settings its runs are judged under.
    #[must_use]
    pub const fn profile(&self) -> Profile {
        self.profile
    }
    /// Runnable programs, in batch order.
    #[must_use]
    pub fn cases(&self) -> &[Case<C>] {
        &self.cases
    }
    /// Every file the cases read, ordered by path.
    #[must_use]
    pub fn files(&self) -> &[Source] {
        &self.files
    }
}

/// What a load reads from a program's header, charged against the limits.
pub(super) trait Header: Sized {
    fn read(path: &str, text: &str, totals: &mut Totals, limits: Limits) -> Result<Self, Error>;
}

impl Header for Contract {
    fn read(path: &str, text: &str, totals: &mut Totals, limits: Limits) -> Result<Self, Error> {
        let contract = annotations::contract(path, text)?;
        totals.symbols += contract
            .witnesses()
            .iter()
            .map(|witness| witness.len() as u128)
            .sum::<u128>()
            + contract.required_symbols().len() as u128;
        Error::ceiling(
            Resource::ContractSymbols,
            totals.symbols,
            limits.contract_symbols,
        )?;
        Ok(contract)
    }
}

/// Nothing: the caller reads the header itself.
impl Header for () {
    fn read(_: &str, _: &str, _: &mut Totals, _: Limits) -> Result<Self, Error> {
        Ok(())
    }
}

pub(super) fn load<C: Header>(root: &Path, name: &str, limits: Limits) -> Result<Corpus<C>, Error> {
    if !corpus_index::valid_name(name) {
        return Err(Error::Contract(format!("batch name {name:?}")));
    }
    let root = Files::canonical(root)?;
    let (batch_bytes, batch) = batch(&root, name, limits)?;
    // Only the cases' closures are read, so the batch's limits bound the
    // work; `zetesis-corpus check` verifies the whole tree.
    let index_bytes = read(
        &root,
        corpus_index::INDEX_PATH,
        limits.manifest_bytes.min(corpus_index::MAX_FILE_BYTES),
        Resource::ManifestBytes,
    )?;
    let index = corpus_index::parse(&index_bytes).map_err(Error::Index)?;
    let mut files = BTreeMap::new();
    let cases = cases(&root, &batch.ids, &index, &mut files, limits)?;
    Ok(Corpus {
        root,
        batch: name.to_owned(),
        batch_sha256: sha256(&batch_bytes),
        index_sha256: sha256(&index_bytes),
        description: batch.description,
        profile: batch.profile,
        files: files.into_values().collect(),
        cases,
    })
}

/// The batch `name`: its bytes as read and its manifest, its cases within
/// the limits.
fn batch(root: &Path, name: &str, limits: Limits) -> Result<(Vec<u8>, corpus_index::Batch), Error> {
    let bytes = read(
        root,
        &corpus_index::batch_path(name),
        limits.manifest_bytes,
        Resource::ManifestBytes,
    )?;
    let batch = corpus_index::parse_batch(&bytes).map_err(|refusal| match refusal {
        Refusal::Json(error) => Error::Json(error),
        Refusal::Contract(detail) => Error::Contract(detail),
    })?;
    Error::ceiling(Resource::Cases, batch.ids.len() as u128, limits.cases)?;
    Ok((bytes, batch))
}

/// The case of each id, in order, every file they read added to `files` by
/// path; an id that is no live entry of `index` is refused.
fn cases<C: Header>(
    root: &Path,
    ids: &[String],
    index: &corpus_index::Index,
    files: &mut BTreeMap<String, Source>,
    limits: Limits,
) -> Result<Vec<Case<C>>, Error> {
    let entries: BTreeMap<&str, &corpus_index::Entry> = index
        .entries
        .iter()
        .map(|entry| (entry.id.as_str(), entry))
        .collect();
    let mut cases = Vec::with_capacity(ids.len());
    let mut totals = Totals::default();
    for id in ids {
        let entry = entries
            .get(id.as_str())
            .ok_or_else(|| Error::Contract(format!("{id} is not a live corpus id")))?;
        cases.push(case(root, entry, files, &mut totals, limits)?);
    }
    Ok(cases)
}

/// Running totals checked against [`Limits`].
#[derive(Default)]
pub(super) struct Totals {
    files: u128,
    bytes: u128,
    symbols: u128,
}

/// The case of `entry`: its program's files, read through the one closure
/// definition, those not read yet added to `files`; and
/// the contract of its header. No file but the program may carry
/// annotations; that is checked on every use, so acceptance does not depend
/// on batch order, even for an index that names an included file as a
/// program (the loader does not verify the tree). A file not read yet is charged against the limits when
/// it is read, before its includes are followed, so a large closure stops
/// at the ceiling instead of being read whole.
fn case<C: Header>(
    root: &Path,
    entry: &corpus_index::Entry,
    files: &mut BTreeMap<String, Source>,
    totals: &mut Totals,
    limits: Limits,
) -> Result<Case<C>, Error> {
    let paths = corpus_index::closure(&entry.program, |path| {
        visit(root, &entry.program, path, files, totals, limits)
    })?;
    let program = &files[&entry.program];
    let contract = C::read(&entry.program, program.source(), totals, limits)?;
    Ok(Case {
        id: entry.id.clone(),
        path: entry.program.clone(),
        sha256: program.sha256.clone(),
        files: paths,
        contract,
    })
}

/// The targets of `path` in the closure of `program`, reading and charging
/// the file the first time it is reached. A file other than the program must
/// carry no annotations, which is checked on every use.
fn visit(
    root: &Path,
    program: &str,
    path: &str,
    files: &mut BTreeMap<String, Source>,
    totals: &mut Totals,
    limits: Limits,
) -> Result<Vec<String>, Error> {
    if let Some(cached) = files.get(path) {
        if path != program {
            annotations::none(path, cached.source())?;
        }
        return Ok(cached.targets.clone());
    }
    let bytes = charged(root, path, totals, limits)?;
    let file = corpus_index::file(path.to_owned(), bytes).map_err(Error::Index)?;
    let source = source(file)?;
    if path != program {
        annotations::none(path, source.source())?;
    }
    let targets = source.targets.clone();
    files.insert(path.to_owned(), source);
    Ok(targets)
}

/// The bytes of `path`, read for the first time: the file is charged
/// before it is read and its bytes as soon as they are.
fn charged(root: &Path, path: &str, totals: &mut Totals, limits: Limits) -> Result<Vec<u8>, Error> {
    totals.files += 1;
    Error::ceiling(Resource::Files, totals.files, limits.files)?;
    let bytes = read(root, path, limits.source_bytes, Resource::SourceBytes)?;
    totals.bytes += bytes.len() as u128;
    Error::ceiling(
        Resource::TotalSourceBytes,
        totals.bytes,
        limits.total_source_bytes,
    )?;
    Ok(bytes)
}

/// The source of a file read for the first time, already charged.
fn source(file: corpus_index::Read) -> Result<Source, Error> {
    Ok(Source {
        sha256: sha256(&file.bytes),
        targets: corpus_index::targets(&file),
        includes: file
            .includes
            .into_iter()
            .map(|include| include.spelling)
            .collect(),
        text: String::from_utf8(file.bytes).map_err(Error::Utf8)?,
        path: file.path,
    })
}

fn read(root: &Path, path: &str, limit: usize, resource: Resource) -> Result<Vec<u8>, Error> {
    Files::read(&Files::confined(root, path)?, limit, resource)
}

#[cfg(test)]
mod tests;

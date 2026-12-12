//! A batch of the corpus, loaded through the committed corpus index.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use super::{Contract, Error, Files, Limits, Resource, annotations};
use crate::corpus_files::Failure as _;
use crate::corpus_index::{self, Profile, Refusal};
use crate::digest::sha256;

/// One file of a batch: a program or a file it includes, read and checked
/// against the digest the index records for it.
#[derive(Debug)]
pub struct Source {
    path: String,
    sha256: String,
    includes: Vec<String>,
    parsed: Vec<corpus_index::Include>,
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

/// A runnable program of the batch and the contract its header states.
#[derive(Debug)]
pub struct Case {
    id: String,
    path: String,
    sha256: String,
    files: Vec<String>,
    contract: Contract,
}
impl Case {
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
    /// Expectations on selected reported displays.
    #[must_use]
    pub const fn contract(&self) -> &Contract {
        &self.contract
    }
}

/// A loaded batch: its cases in batch order and every file they read.
#[derive(Debug)]
pub struct Corpus {
    root: PathBuf,
    batch: String,
    batch_sha256: String,
    index_sha256: String,
    description: String,
    profile: Profile,
    files: Vec<Source>,
    cases: Vec<Case>,
}
impl Corpus {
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
    pub fn cases(&self) -> &[Case] {
        &self.cases
    }
    /// Every file the cases read, ordered by path.
    #[must_use]
    pub fn files(&self) -> &[Source] {
        &self.files
    }
}

pub(super) fn load(root: &Path, name: &str, limits: Limits) -> Result<Corpus, Error> {
    if !corpus_index::valid_name(name) {
        return Err(Error::Contract(format!("batch name {name:?}")));
    }
    let root = Files::canonical(root)?;
    let batch_bytes = read(
        &root,
        &corpus_index::batch_path(name),
        limits.manifest_bytes,
        Resource::ManifestBytes,
    )?;
    let batch = corpus_index::parse_batch(&batch_bytes).map_err(|refusal| match refusal {
        Refusal::Json(error) => Error::Json(error),
        Refusal::Contract(detail) => Error::Contract(detail),
    })?;
    Error::ceiling(Resource::Cases, batch.ids.len() as u128, limits.cases)?;
    // Each case's closure is verified on its own (see `case`); the rest of
    // the tree is not read, so the batch's limits bound the work.
    // `zetesis-corpus check` verifies the whole tree.
    let index_bytes = read(
        &root,
        corpus_index::INDEX_PATH,
        limits.manifest_bytes.min(corpus_index::MAX_FILE_BYTES),
        Resource::ManifestBytes,
    )?;
    let index = corpus_index::parse(&index_bytes).map_err(Error::Index)?;
    let entries: BTreeMap<&str, &corpus_index::Entry> = index
        .entries
        .iter()
        .map(|entry| (entry.id.as_str(), entry))
        .collect();
    let mut files = BTreeMap::new();
    let mut cases = Vec::with_capacity(batch.ids.len());
    let mut totals = Totals::default();
    for id in &batch.ids {
        let entry = entries
            .get(id.as_str())
            .ok_or_else(|| Error::Contract(format!("{id} is not a live corpus id")))?;
        cases.push(case(&root, entry, &mut files, &mut totals, limits)?);
    }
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

/// Running totals checked against [`Limits`].
#[derive(Default)]
struct Totals {
    files: u128,
    bytes: u128,
    symbols: u128,
}

/// Read the files of `entry` not read yet into `files`, and its case. Every
/// record of a file, cached or not, must have the file's verified digest and
/// includes; the files the program reaches through them must be exactly the
/// entry's list, in discovery order; and no file but the program carries
/// annotations. All of it is checked on every use, so acceptance does not
/// depend on batch order.
fn case(
    root: &Path,
    entry: &corpus_index::Entry,
    files: &mut BTreeMap<String, Source>,
    totals: &mut Totals,
    limits: Limits,
) -> Result<Case, Error> {
    let program = entry
        .files
        .first()
        .filter(|file| file.path == entry.program)
        .ok_or_else(|| Error::Contract(format!("{} does not list its program first", entry.id)))?;
    for file in &entry.files {
        if !files.contains_key(&file.path) {
            files.insert(file.path.clone(), source(root, file, totals, limits)?);
        }
        let verified = &files[&file.path];
        if file.sha256 != verified.sha256 || file.includes != verified.parsed {
            return Err(Error::Contract(format!(
                "{} records {} other than its bytes give",
                entry.id, file.path
            )));
        }
        if file.path != entry.program {
            annotations::none(&file.path, verified.source())?;
        }
    }
    let reached = reached(&entry.program, files);
    if !entry
        .files
        .iter()
        .map(|file| file.path.as_str())
        .eq(reached.iter().map(String::as_str))
    {
        return Err(Error::Contract(format!(
            "{} lists other files than its program reaches",
            entry.id
        )));
    }
    let contract = annotations::contract(&entry.program, files[&entry.program].source())?;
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
    Ok(Case {
        id: entry.id.clone(),
        path: entry.program.clone(),
        sha256: program.sha256.clone(),
        files: entry.files.iter().map(|file| file.path.clone()).collect(),
        contract,
    })
}

/// The files `program` reaches through the verified includes of `files`,
/// each once, in breadth-first discovery order, as the index records them.
fn reached(program: &str, files: &BTreeMap<String, Source>) -> Vec<String> {
    let mut seen = BTreeSet::from([program.to_owned()]);
    let mut queue = std::collections::VecDeque::from([program.to_owned()]);
    let mut order = Vec::new();
    while let Some(path) = queue.pop_front() {
        if let Some(source) = files.get(&path) {
            for include in &source.parsed {
                if seen.insert(include.target.clone()) {
                    queue.push_back(include.target.clone());
                }
            }
        }
        order.push(path);
    }
    order
}

/// Read `file` within the limits: its bytes must have the recorded digest,
/// and its text the recorded includes.
fn source(
    root: &Path,
    file: &corpus_index::File,
    totals: &mut Totals,
    limits: Limits,
) -> Result<Source, Error> {
    let bytes = read(root, &file.path, limits.source_bytes, Resource::SourceBytes)?;
    Files::digest(&file.path, &bytes, &file.sha256)?;
    totals.files += 1;
    Error::ceiling(Resource::Files, totals.files, limits.files)?;
    totals.bytes += bytes.len() as u128;
    Error::ceiling(
        Resource::TotalSourceBytes,
        totals.bytes,
        limits.total_source_bytes,
    )?;
    let parsed = corpus_index::includes(&file.path, &bytes).map_err(Error::Index)?;
    Ok(Source {
        path: file.path.clone(),
        sha256: file.sha256.clone(),
        includes: parsed
            .iter()
            .map(|include| include.spelling.clone())
            .collect(),
        parsed,
        text: String::from_utf8(bytes).map_err(Error::Utf8)?,
    })
}

fn read(root: &Path, path: &str, limit: usize, resource: Resource) -> Result<Vec<u8>, Error> {
    Files::read(&Files::confined(root, path)?, limit, resource)
}

#[cfg(test)]
mod tests;

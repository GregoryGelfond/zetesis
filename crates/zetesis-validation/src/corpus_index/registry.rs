//! Reconciling the registry with the tree.
//!
//! The committed index is the registry: only `add` and `retire` change which
//! ids exist. [`reconcile`] takes the registry, the ids being retired now
//! (set aside unmatched, so a changed or vanished program can retire), and the
//! runnable programs found in the tree, each with its derived files, and:
//!
//! 1. keeps an entry whose program is still at its path with the same file
//!    digests, in order, refreshing its derived fields; the same path with
//!    other digests is [`Error::Changed`];
//! 2. follows an entry whose program is gone to an unregistered program with
//!    the same digests, which it then names, its old path becoming an alias;
//!    with none, the entry is [`Error::Vanished`];
//! 3. returns the programs no entry names, which only `add` may register.
//!
//! Paths do not enter "the same content". Ids, aliases and retired ids name
//! one thing each, and every replacement link names an id and ends at a live
//! one or none.

use std::collections::{BTreeMap, BTreeSet};

use super::{Entry, Error, File, Index, Origin, Retired};

/// A runnable program found in the tree, with its derived files.
pub(super) struct Found {
    /// Repository-relative path of the program.
    pub program: String,
    /// The program and its include closure.
    pub files: Vec<File>,
}

/// The registry brought up to date with the tree, without the entries whose
/// ids are in `aside`; the programs it does not name, in tree order; and the
/// entries set aside, unchanged.
pub(super) fn reconcile(
    prior: Index,
    found: Vec<Found>,
    aside: &BTreeSet<String>,
) -> Result<(Index, Vec<String>, Vec<Entry>), Error> {
    let (set_aside, kept): (Vec<Entry>, Vec<Entry>) = prior
        .entries
        .iter()
        .cloned()
        .partition(|entry| aside.contains(&entry.id));
    let at: BTreeMap<String, usize> = found
        .iter()
        .enumerate()
        .map(|(position, item)| (item.program.clone(), position))
        .collect();
    let registered: BTreeSet<&str> = kept.iter().map(|entry| entry.program.as_str()).collect();
    let mut used = vec![false; found.len()];
    let mut entries = Vec::with_capacity(kept.len());
    for mut entry in kept.iter().cloned() {
        let position = match at.get(&entry.program) {
            Some(&position) if same_content(&entry.files, &found[position].files) => position,
            Some(_) => return Err(Error::Changed { id: entry.id }),
            None => found
                .iter()
                .enumerate()
                .position(|(position, item)| {
                    !used[position]
                        && !registered.contains(item.program.as_str())
                        && same_content(&entry.files, &item.files)
                })
                .ok_or_else(|| Error::Vanished {
                    id: entry.id.clone(),
                })?,
        };
        used[position] = true;
        let item = &found[position];
        if item.program != entry.program {
            let old = std::mem::replace(&mut entry.program, item.program.clone());
            if !entry.aliases.contains(&old) {
                entry.aliases.push(old);
            }
        }
        entry.files.clone_from(&item.files);
        entries.push(entry);
    }
    let unregistered = found
        .into_iter()
        .zip(used)
        .filter(|(_, used)| !used)
        .map(|(item, _)| item.program)
        .collect();
    let index = Index { entries, ..prior };
    // Links are checked on the completed registry, by the caller: an entry
    // set aside may be a link's target until it is retired.
    names(&index)?;
    Ok((index, unregistered, set_aside))
}

/// Retire `entry` for `reason`, its aliases kept, linked to `replaced_by`.
pub(super) fn retire(index: &mut Index, entry: Entry, replaced_by: Option<String>, reason: &str) {
    index.retired.push(Retired {
        id: entry.id,
        program: entry.program,
        aliases: entry.aliases,
        replaced_by,
        reason: reason.to_owned(),
    });
}

/// Register `program` with `origin` and `aliases` under the id its path
/// proposes (or the first free `id~n`). `replaces`, when given, names an
/// entry of `aside` (a live id set aside by [`reconcile`]), retired now with
/// a link to the new one, or a retired id without a replacement, which gains
/// the link. The caller derives its files.
pub(super) fn register(
    index: &mut Index,
    aside: &mut Vec<Entry>,
    program: &str,
    files: Vec<File>,
    origin: Origin,
    aliases: Vec<String>,
    replaces: Option<(&str, &str)>,
) -> Result<String, Error> {
    if index.entries.iter().any(|entry| entry.program == program) {
        return Err(Error::Registered {
            path: program.to_owned(),
        });
    }
    let reserved: BTreeSet<String> = index
        .entries
        .iter()
        .map(|entry| entry.id.clone())
        .chain(index.retired.iter().map(|record| record.id.clone()))
        .chain(aside.iter().map(|entry| entry.id.clone()))
        .collect();
    let id = fresh(&proposed_id(program), &reserved);
    if let Some((old, reason)) = replaces {
        if let Some(position) = aside.iter().position(|entry| entry.id == old) {
            retire(index, aside.remove(position), Some(id.clone()), reason);
        } else {
            // A retirement made before its replacement existed gains the link
            // now; its reason is kept.
            let record = index
                .retired
                .iter_mut()
                .find(|record| record.id == old && record.replaced_by.is_none())
                .ok_or_else(|| Error::UnknownId { id: old.to_owned() })?;
            record.replaced_by = Some(id.clone());
        }
    }
    index.entries.push(Entry {
        id: id.clone(),
        program: program.to_owned(),
        origin,
        aliases,
        files,
    });
    names(index)?;
    Ok(id)
}

/// The id a program's path proposes: the path under `corpus/`, without
/// `.lp`.
fn proposed_id(program: &str) -> String {
    let path = program.strip_prefix("corpus/").unwrap_or(program);
    path.strip_suffix(".lp").unwrap_or(path).to_owned()
}

/// The same content: the same file digests, in order.
fn same_content(old: &[File], new: &[File]) -> bool {
    old.iter()
        .map(|file| &file.sha256)
        .eq(new.iter().map(|file| &file.sha256))
}

/// `proposed`, or the first `proposed~n` from 2 that is not reserved.
fn fresh(proposed: &str, reserved: &BTreeSet<String>) -> String {
    if !reserved.contains(proposed) {
        return proposed.to_owned();
    }
    // Of these `reserved.len() + 1` candidates at least one is free.
    (2..=reserved.len() + 2)
        .map(|n| format!("{proposed}~{n}"))
        .find(|candidate| !reserved.contains(candidate))
        .expect("more candidates than reserved ids")
}

/// Refuse an id, alias or retired id that names two things, or a
/// replacement link that names no id or returns to an id it has passed. For
/// a completed registry only.
pub(super) fn unique(index: &Index) -> Result<(), Error> {
    names(index)?;
    replacements(index)
}

/// Refuse an id, alias or retired id that names two things.
fn names(index: &Index) -> Result<(), Error> {
    let mut names = BTreeSet::new();
    let mut claim = |name: &str| {
        if names.insert(name.to_owned()) {
            Ok(())
        } else {
            Err(Error::Duplicate {
                value: name.to_owned(),
            })
        }
    };
    for record in &index.retired {
        claim(&record.id)?;
        for alias in &record.aliases {
            claim(alias)?;
        }
    }
    for entry in &index.entries {
        claim(&entry.id)?;
        for alias in &entry.aliases {
            claim(alias)?;
        }
    }
    Ok(())
}

/// Refuse a replacement link that names no id, or a chain of links that
/// returns to an id it has passed.
fn replacements(index: &Index) -> Result<(), Error> {
    let live: BTreeSet<&str> = index
        .entries
        .iter()
        .map(|entry| entry.id.as_str())
        .collect();
    let links: BTreeMap<&str, Option<&str>> = index
        .retired
        .iter()
        .map(|record| (record.id.as_str(), record.replaced_by.as_deref()))
        .collect();
    for start in links.keys() {
        let mut passed = BTreeSet::from([*start]);
        let mut next = links[start];
        while let Some(id) = next {
            if live.contains(id) {
                break;
            }
            if !links.contains_key(id) || !passed.insert(id) {
                return Err(Error::Replacement {
                    id: (*start).to_owned(),
                });
            }
            next = links[id];
        }
    }
    Ok(())
}

//! Assigning stable ids: the committed index is the registry.
//!
//! A derived entry carries the id its path proposes. [`assign`] gives it the
//! registered id instead when the registry knows the program:
//!
//! 1. at a place it has had (its program path is a registered program or
//!    alias), which requires the same content, or [`Error::Changed`];
//! 2. else moved: a registered entry not otherwise matched with the same
//!    content.
//!
//! The same content is the same file digests, in order, and the same
//! contract digest; paths do not enter it.
//!
//! A registered entry left unmatched is [`Error::Vanished`]. An unmatched
//! derived entry gets its proposed id, or the first of `id~2`, `id~3`, ...
//! that no live or retired entry holds; a retirement without a replacement
//! of the program at its place names it. So no id ever names two programs,
//! and every replacement link names an id and ends at a live one or none.

use std::collections::{BTreeMap, BTreeSet};

use super::{Entry, Error, Index, Retired};

pub(super) fn assign(prior: Option<&Index>, derived: Index) -> Result<Index, Error> {
    let (live, mut retired): (&[Entry], Vec<Retired>) = prior.map_or((&[], Vec::new()), |prior| {
        (prior.entries.as_slice(), prior.retired.clone())
    });
    let matched = matches(live, &derived.entries)?;
    let mut reserved: BTreeSet<String> = live
        .iter()
        .map(|entry| entry.id.clone())
        .chain(retired.iter().map(|record| record.id.clone()))
        .collect();
    let mut renamed = BTreeMap::new();
    let mut entries = Vec::with_capacity(derived.entries.len());
    for (mut entry, registered) in derived.entries.into_iter().zip(matched) {
        let proposed = entry.id.clone();
        if let Some(old) = registered.map(|position| &live[position]) {
            entry.id.clone_from(&old.id);
            entry.aliases = merged(&old.aliases, entry.aliases);
        } else {
            entry.id = fresh(&proposed, &reserved);
            reserved.insert(entry.id.clone());
            if let Some(record) = retired
                .iter_mut()
                .find(|record| record.program == entry.program && record.replaced_by.is_none())
            {
                record.replaced_by = Some(entry.id.clone());
            }
        }
        renamed.insert(proposed, entry.id.clone());
        entries.push(entry);
    }
    let mut panels = derived.panels;
    for panel in &mut panels {
        for item in &mut panel.entries {
            item.id = renamed
                .get(&item.id)
                .ok_or_else(|| Error::UnknownPanelEntry {
                    panel: panel.id.clone(),
                    id: item.id.clone(),
                })?
                .clone();
        }
    }
    let index = Index {
        entries,
        panels,
        retired,
        ..derived
    };
    unique(&index)?;
    Ok(index)
}

/// For each derived entry, the position of the registered entry it is.
fn matches(live: &[Entry], derived: &[Entry]) -> Result<Vec<Option<usize>>, Error> {
    let mut used = vec![false; live.len()];
    let mut matched = vec![None; derived.len()];
    for (slot, entry) in matched.iter_mut().zip(derived) {
        let Some(position) = live
            .iter()
            .position(|old| old.program == entry.program || old.aliases.contains(&entry.program))
        else {
            continue;
        };
        let old = &live[position];
        if !same_content(old, entry) {
            return Err(Error::Changed { id: old.id.clone() });
        }
        if std::mem::replace(&mut used[position], true) {
            return Err(Error::Duplicate {
                value: old.id.clone(),
            });
        }
        *slot = Some(position);
    }
    for (slot, entry) in matched.iter_mut().zip(derived) {
        if slot.is_some() {
            continue;
        }
        if let Some(position) = live
            .iter()
            .enumerate()
            .position(|(position, old)| !used[position] && same_content(old, entry))
        {
            used[position] = true;
            *slot = Some(position);
        }
    }
    if let Some(position) = used.iter().position(|used| !used) {
        return Err(Error::Vanished {
            id: live[position].id.clone(),
        });
    }
    Ok(matched)
}

/// Whether `new` has the content of `old`, wherever either is: the same file
/// digests, in order, and the same contract digest.
fn same_content(old: &Entry, new: &Entry) -> bool {
    let digests = |entry: &Entry| -> Vec<String> {
        entry.files.iter().map(|file| file.sha256.clone()).collect()
    };
    digests(old) == digests(new) && old.contract_identity() == new.contract_identity()
}

/// The registered aliases, then the new ones not already among them.
fn merged(old: &[String], new: Vec<String>) -> Vec<String> {
    let mut aliases = old.to_vec();
    for alias in new {
        if !aliases.contains(&alias) {
            aliases.push(alias);
        }
    }
    aliases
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

/// Refuse an id, alias or retired id that names two things.
fn unique(index: &Index) -> Result<(), Error> {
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
    }
    for entry in &index.entries {
        claim(&entry.id)?;
        for alias in &entry.aliases {
            claim(alias)?;
        }
    }
    replacements(index)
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

impl Entry {
    fn contract_identity(&self) -> Option<&str> {
        self.contract.as_ref().map(super::ContractRef::identity)
    }
}

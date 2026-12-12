//! Changing the registry: registering a program under a new id, retiring an
//! id, and the invariants every registry keeps.
//!
//! Ids, aliases and retired ids name one thing each, and every replacement
//! link names an id and ends at a live one or none.

use std::collections::{BTreeMap, BTreeSet};

use super::{Entry, Error, Index, Origin, Retired};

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
/// proposes (or the first free `id~n`). `replaces`, when given, names a live
/// id, retired now with a link to the new one, or a retired id without a
/// replacement, which gains the link.
///
/// # Errors
/// [`Error::Registered`] for a program an entry already names;
/// [`Error::UnknownId`] for a replaced id that is neither; and
/// [`Error::Duplicate`] for an alias that names something else.
pub(super) fn register(
    index: &mut Index,
    program: &str,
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
        .collect();
    let id = fresh(&proposed_id(program), &reserved);
    if let Some((old, reason)) = replaces {
        if let Some(position) = index.entries.iter().position(|entry| entry.id == old) {
            let entry = index.entries.remove(position);
            retire(index, entry, Some(id.clone()), reason);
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
    });
    unique(index)?;
    Ok(id)
}

/// The id a program's path proposes: the path under `corpus/`, without
/// `.lp`.
fn proposed_id(program: &str) -> String {
    let path = program.strip_prefix("corpus/").unwrap_or(program);
    path.strip_suffix(".lp").unwrap_or(path).to_owned()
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
/// replacement link that names no id or returns to an id it has passed.
pub(super) fn unique(index: &Index) -> Result<(), Error> {
    names(index)?;
    paths(index)?;
    replacements(index)
}

/// Refuse a file that two live records claim: two entries running one
/// program would be counted twice under different ids.
fn paths(index: &Index) -> Result<(), Error> {
    let mut paths = BTreeSet::new();
    let claimed = index
        .entries
        .iter()
        .map(|entry| &entry.program)
        .chain(index.included.iter().map(|included| &included.path));
    for path in claimed {
        if !paths.insert(path) {
            return Err(Error::Duplicate {
                value: path.clone(),
            });
        }
    }
    Ok(())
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

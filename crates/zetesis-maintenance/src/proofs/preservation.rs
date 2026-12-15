//! Whether a later proof record keeps every theorem of an earlier one.
//!
//! A record here is one commit's theorem index and axiom audit. The later
//! record preserves the earlier one when each earlier theorem is present under
//! its own name or its renamed one, and depends on no axiom it did not depend
//! on before. The comparison reads file contents only; obtaining an earlier
//! commit's files is the caller's operation. It neither runs Lean nor compares
//! statements: a theorem restated under its old name is outside this check.
use super::{RecordedDeclaration, audit};
use crate::{Error, json, require};
use serde::Deserialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
};

/// One commit's theorem index and axiom audit, as file contents.
#[derive(Clone, Copy, Debug)]
pub struct Record<'a> {
    /// Contents of `theorems.json`.
    pub index: &'a [u8],
    /// Contents of `axiom-audit.txt`.
    pub audit: &'a [u8],
}

/// The reviewed differences a later record may show, as file contents.
#[derive(Clone, Copy, Debug)]
pub struct Allowances<'a> {
    /// A JSON object from each retired qualified theorem name to its successor.
    pub renames: &'a [u8],
    /// A JSON array of `{"name", "axioms", "reason"}`: the theorem's present
    /// name, the axioms it may gain and why that was accepted.
    pub exceptions: &'a [u8],
}

/// How the earlier record's theorems are present in the later one.
#[derive(Debug, PartialEq, Eq)]
pub struct Preserved {
    /// Theorems of the earlier record, each present in the later one.
    pub theorems: usize,
    /// Those present under a renamed qualified name.
    pub renamed: usize,
    /// Those whose added axioms an exception admits.
    pub excepted: usize,
}

/// One earlier theorem that the later record does not keep.
#[derive(Debug, PartialEq, Eq)]
pub enum Loss {
    /// No name of the theorem is in the later record.
    Absent {
        /// The theorem's earlier name.
        theorem: String,
        /// The name its renames end at; `None` when it has no rename.
        last: Option<String>,
    },
    /// The theorem depends on axioms that no exception admits.
    Axioms {
        /// The theorem's earlier name.
        theorem: String,
        /// Its name in the later record.
        present: String,
        /// The axioms it gained without an exception; never empty.
        gained: BTreeSet<String>,
    },
}
impl fmt::Display for Loss {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Absent {
                theorem,
                last: None,
            } => write!(f, "{theorem}: absent, with no rename"),
            Self::Absent {
                theorem,
                last: Some(last),
            } => write!(f, "{theorem}: renamed to {last}, which is absent"),
            Self::Axioms {
                theorem,
                present,
                gained,
            } => {
                write!(f, "{theorem}: ")?;
                if present != theorem {
                    write!(f, "as {present}, ")?;
                }
                let gained: Vec<&str> = gained.iter().map(String::as_str).collect();
                write!(f, "gains axioms {}", gained.join(", "))
            }
        }
    }
}

/// The comparison's answer.
#[derive(Debug, PartialEq, Eq)]
#[must_use]
pub enum Verdict {
    /// The later record keeps every earlier theorem.
    Preserved(Preserved),
    /// The earlier theorems not kept, in name order; never empty.
    Lost(Vec<Loss>),
}

/// The axioms of each theorem of one record, by qualified name.
type Theorems = BTreeMap<String, BTreeSet<String>>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Exception {
    name: String,
    axioms: BTreeSet<String>,
    reason: String,
}

/// How one earlier theorem stands in the later record.
enum Standing {
    /// Present, with no axiom beyond its earlier ones.
    Kept { renamed: bool },
    /// Present; every axiom it gained is admitted by its exception.
    Excepted { renamed: bool },
    /// Not kept.
    Lost(Loss),
}

/// Decide whether `later` keeps every theorem of `earlier`.
///
/// An earlier theorem is kept when the later record holds it, under its own
/// name or the first present name its renames reach, with no axiom beyond its
/// earlier ones and those its exception lists. A name the later record holds
/// is never renamed. An exception is counted only where it is needed.
/// Work is linear in the inputs, apart from ordered-map indexing and, for each
/// absent name, one rename walk of at most the map's length.
///
/// # Errors
/// Refuses malformed input, a record that names a theorem twice in its index
/// or in its audit, a record whose index and audit name different theorems,
/// and an exception that is repeated, has a blank reason, lists no axiom or
/// names a theorem the later record lacks.
pub fn preserved(
    earlier: Record<'_>,
    later: Record<'_>,
    allowances: Allowances<'_>,
) -> Result<Verdict, Error> {
    let earlier = theorems(earlier, "earlier")?;
    let later = theorems(later, "later")?;
    let renames: BTreeMap<String, String> =
        serde_json::from_value(json::parse(allowances.renames)?).map_err(Error::Json)?;
    let exceptions = exceptions(allowances.exceptions, &later)?;
    let standings: Vec<Standing> = earlier
        .iter()
        .map(|(name, axioms)| standing(name, axioms, &later, &renames, &exceptions))
        .collect();
    let count = |counted: fn(&Standing) -> bool| standings.iter().filter(|s| counted(s)).count();
    let kept = Preserved {
        theorems: earlier.len(),
        renamed: count(|standing| {
            matches!(
                standing,
                Standing::Kept { renamed: true } | Standing::Excepted { renamed: true }
            )
        }),
        excepted: count(|standing| matches!(standing, Standing::Excepted { .. })),
    };
    let losses: Vec<Loss> = standings
        .into_iter()
        .filter_map(|standing| match standing {
            Standing::Lost(loss) => Some(loss),
            Standing::Kept { .. } | Standing::Excepted { .. } => None,
        })
        .collect();
    Ok(if losses.is_empty() {
        Verdict::Preserved(kept)
    } else {
        Verdict::Lost(losses)
    })
}

/// The standing in `later` of the earlier theorem `name` with `axioms`.
fn standing(
    name: &str,
    axioms: &BTreeSet<String>,
    later: &Theorems,
    renames: &BTreeMap<String, String>,
    exceptions: &Theorems,
) -> Standing {
    let present = successor(name, renames, later);
    let Some(now) = later.get(present) else {
        return Standing::Lost(Loss::Absent {
            theorem: name.into(),
            last: renames.contains_key(name).then(|| present.into()),
        });
    };
    let moved = present != name;
    let admitted = exceptions.get(present);
    let gained: BTreeSet<&String> = now.difference(axioms).collect();
    let refused: BTreeSet<String> = gained
        .iter()
        .filter(|axiom| admitted.is_none_or(|admitted| !admitted.contains(**axiom)))
        .map(|axiom| (*axiom).clone())
        .collect();
    if !refused.is_empty() {
        Standing::Lost(Loss::Axioms {
            theorem: name.into(),
            present: present.into(),
            gained: refused,
        })
    } else if gained.is_empty() {
        Standing::Kept { renamed: moved }
    } else {
        Standing::Excepted { renamed: moved }
    }
}

/// One record's theorems, which its index and its audit must each name once
/// and on which the two must agree.
fn theorems(record: Record<'_>, label: &str) -> Result<Theorems, Error> {
    let indexed: Vec<RecordedDeclaration> =
        serde_json::from_value(json::parse(record.index)?).map_err(Error::Json)?;
    let audit = std::str::from_utf8(record.audit)
        .map_err(|_| Error::Invalid(format!("{label} record: audit is not UTF-8")))?;
    let audited = audit::entries(audit)?;
    let indexed = distinct(indexed.iter().map(|entry| entry.name.as_str()), |name| {
        format!("{label} record: repeated theorem in the index: {name}")
    })?;
    let named = distinct(audited.iter().map(|(name, _)| name.as_str()), |name| {
        format!("{label} record: repeated theorem in the audit: {name}")
    })?;
    require(
        named == indexed,
        format!("{label} record: index and audit name different theorems"),
    )?;
    Ok(audited.into_iter().collect())
}

/// `names` as a set, when no name comes twice; otherwise the refusal that
/// `refusal` words for the first name that repeats an earlier one.
fn distinct<'a>(
    names: impl IntoIterator<Item = &'a str>,
    refusal: impl FnOnce(&str) -> String,
) -> Result<BTreeSet<&'a str>, Error> {
    let mut seen = BTreeSet::new();
    let repeated = names.into_iter().find(|name| !seen.insert(*name));
    repeated.map_or(Ok(seen), |name| Err(Error::Invalid(refusal(name))))
}

/// The admitted axiom additions by theorem, each for a theorem of `later`.
fn exceptions(bytes: &[u8], later: &Theorems) -> Result<Theorems, Error> {
    let listed: Vec<Exception> =
        serde_json::from_value(json::parse(bytes)?).map_err(Error::Json)?;
    let mut seen = BTreeSet::new();
    listed.iter().try_for_each(|exception| {
        let name = &exception.name;
        require(
            !exception.reason.trim().is_empty(),
            format!("axiom exception without a reason: {name}"),
        )?;
        require(
            !exception.axioms.is_empty(),
            format!("axiom exception without an axiom: {name}"),
        )?;
        require(
            later.contains_key(name),
            format!("axiom exception for a theorem the later record lacks: {name}"),
        )?;
        require(
            seen.insert(name),
            format!("repeated axiom exception: {name}"),
        )
    })?;
    Ok(listed
        .into_iter()
        .map(|exception| (exception.name, exception.axioms))
        .collect())
}

/// The first name `later` holds on the rename chain from `name`, or the
/// chain's last name when it holds none.
///
/// The chain is cut after one step for each entry of the map, so renames that
/// return to an earlier name end at an absent name.
fn successor<'a>(
    name: &'a str,
    renames: &'a BTreeMap<String, String>,
    later: &Theorems,
) -> &'a str {
    std::iter::successors(Some(name), |reached| {
        if later.contains_key(*reached) {
            None
        } else {
            renames.get(*reached).map(String::as_str)
        }
    })
    .take(renames.len() + 1)
    .last()
    .unwrap_or(name)
}

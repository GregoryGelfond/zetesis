//! The guide page that orders the proof library's modules into chapters.
//!
//! The page is the one record of that order. A chapter is a level-three
//! heading that begins with the chapter's number, as in `### 3. Programs of
//! rules`. Its modules are the links `[text](../Zetesis/….lean)` between that
//! heading and the next heading of any level. A level-three heading without
//! a number opens no chapter, so no section takes modules outside the order.
//! A name in inline code that begins with `Zetesis.` cites a theorem.
//!
//! The page is read by line, not parsed as Markdown. A module's link is an
//! opening bracket, a text of one character or more that holds no bracket,
//! and the target in parentheses, all on one line and outside inline code.
//! Inline code is read as Markdown reads it within a line: a run of
//! backticks opens a span that the next run of exactly as many closes. A
//! chapter's line must delimit its own code, so the page is refused at a
//! run the line does not close, which may close on a later line, and at a
//! backslash before a backtick, which escapes it outside code only. Fenced
//! code is not read. Nothing else of Markdown is known: an escaped bracket
//! counts as a bracket, a link in an image, a comment or an indented code
//! block counts as a link, and an underlined heading closes no chapter.
use super::source::NAME;
use crate::{
    Error,
    markdown::{self, Line},
    require,
};
use regex::Regex;
use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::LazyLock,
};

/// A chapter's heading; the capture is its title, which begins with its number.
static CHAPTER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^### +(\d+\. +\S.*)$").expect("the pattern is a valid regex"));
/// A link to a module, with its text; the capture is the module's path.
static MODULE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\[[^\[\]]+\]\(\.\./(Zetesis/[A-Za-z0-9_/]+\.lean)\)")
        .expect("the pattern is a valid regex")
});
static THEOREM: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(r"`(Zetesis\.{NAME})`")).expect("the pattern is a valid regex")
});

/// The page, relative to the proof library's root.
pub const PAGE: &str = "guide/reading-order.md";

/// One chapter of the path.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Chapter {
    /// The heading's text, which begins with the chapter's number.
    pub title: String,
    /// Module paths relative to the proof library's root, in page order.
    pub modules: Vec<String>,
}

/// What the page says, before it is compared with the library.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Path {
    /// The chapters in page order.
    pub chapters: Vec<Chapter>,
    /// The qualified theorem names the page cites.
    pub theorems: BTreeSet<String>,
}

/// One disagreement between the page and the library.
#[derive(Debug, PartialEq, Eq)]
pub enum Fault {
    /// A module of the library that no chapter holds.
    Unplaced(String),
    /// A module that chapters hold more than once.
    Repeated(String),
    /// A module a chapter holds that the library lacks.
    NoModule(String),
    /// A cited name that the theorem index lacks.
    NoTheorem(String),
}

/// Read the chapters and cited theorems of `page`.
///
/// # Errors
/// Refuses, by its line number, a chapter's line that does not delimit its
/// own inline code.
pub fn path(page: &str) -> Result<Path, Error> {
    let prose = || {
        markdown::lines(page).filter_map(|(number, line)| match line {
            Line::Prose(text) => Some((number, text)),
            Line::Opening(_) | Line::Code { .. } | Line::Closing => None,
        })
    };
    let mut chapters: Vec<Chapter> = Vec::new();
    let mut open = false;
    // Whether a chapter is open is carried from one line to the next.
    for (number, line) in prose() {
        if let Some(heading) = CHAPTER.captures(line) {
            chapters.push(Chapter {
                title: heading[1].trim_end().into(),
                modules: Vec::new(),
            });
            open = true;
        } else if line.starts_with('#') {
            open = false;
        } else if let Some(chapter) = chapters.last_mut().filter(|_| open) {
            let inline = markdown::inline(line);
            require(
                inline.delimited,
                format!("line {number}: inline code that the line alone does not delimit"),
            )?;
            chapter.modules.extend(
                inline
                    .prose
                    .into_iter()
                    .flat_map(|prose| MODULE.captures_iter(prose))
                    .map(|link| link[1].to_owned()),
            );
        }
    }
    Ok(Path {
        chapters,
        theorems: prose()
            .flat_map(|(_, line)| THEOREM.captures_iter(line))
            .map(|name| name[1].to_owned())
            .collect(),
    })
}

impl Path {
    /// Every disagreement with a library of `modules` whose index holds
    /// `theorems`; empty when the page orders the library exactly. Faults
    /// come by kind in the order of [`Fault`]'s variants, then by name.
    #[must_use]
    pub fn faults(&self, modules: &BTreeSet<String>, theorems: &BTreeSet<String>) -> Vec<Fault> {
        let mut placed: BTreeMap<&String, usize> = BTreeMap::new();
        for module in self.chapters.iter().flat_map(|chapter| &chapter.modules) {
            *placed.entry(module).or_default() += 1;
        }
        let unplaced = modules
            .iter()
            .filter(|module| !placed.contains_key(module))
            .cloned()
            .map(Fault::Unplaced);
        let repeated = placed
            .iter()
            .filter(|(_, count)| **count > 1)
            .map(|(module, _)| Fault::Repeated((*module).clone()));
        let absent = placed
            .keys()
            .filter(|module| !modules.contains(**module))
            .map(|module| Fault::NoModule((*module).clone()));
        let uncited = self
            .theorems
            .difference(theorems)
            .cloned()
            .map(Fault::NoTheorem);
        unplaced
            .chain(repeated)
            .chain(absent)
            .chain(uncited)
            .collect()
    }
}

//! A Decision entry and the words each field may hold.
//!
//! A field that is none of the admitted forms is [`Card::Unrecognized`],
//! [`Asked::Unrecognized`], [`Picked::Unrecognized`] or
//! [`Meaning::Unrecognized`]. Absence of a field is not a value here; the
//! checker reports it from the entry the parser did not complete.

use std::fmt;
use std::path::PathBuf;

/// The zone every card and typed pick names. It is part of the form, not a
/// field of the timestamp.
pub(crate) const ZONE_SUFFIX: &str = " America/Chicago";

/// Where a field starts. Columns count Unicode scalar values from 1, and a
/// tab is one column.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Span {
    /// Path the line was read from. [`crate::parse_entry`] uses `<entry>`.
    pub path: PathBuf,
    /// 1-based line number.
    pub line: u32,
    /// 1-based column of the field label.
    pub column: u32,
}

/// A value and the line it was read from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Located<T> {
    /// The field's value.
    pub value: T,
    /// Where `source` sits in the note.
    pub span: Span,
    /// That physical line, without its newline.
    pub source: String,
}

/// `Card: none (typed)` or `Card: "<title>", YYYY-MM-DD H:MM AM|PM America/Chicago`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Card {
    /// `none (typed)`.
    Typed,
    /// A titled card and the time it was asked.
    Card {
        /// The title inside the quotation marks.
        title: String,
        /// The America/Chicago time after the title.
        timestamp: Timestamp,
    },
    /// Text that is neither form. The string is the text after `Card:`.
    Unrecognized(String),
}

/// `Asked: none (typed)` or `Asked: <question> Options: "a" / "b" / ...`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Asked {
    /// `none (typed)`.
    Typed,
    /// The question and its options, in order, without the quotation marks.
    Question {
        /// The question text before `Options:`.
        text: String,
        /// Each option, in order.
        options: Vec<String>,
    },
    /// Text that is neither form. The string is the text after `Asked:`.
    Unrecognized(String),
}

/// One `Picked` line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Picked {
    /// `Picked: "x"`. The string is the chosen option's text.
    Option(String),
    /// `Picked, typed (no option chosen): "..."`.
    TypedNoOption(String),
    /// `Picked, H:MM AM|PM America/Chicago: "..."`.
    TypedAt {
        /// The clock time, without the date.
        time: TimeOfDay,
        /// The text inside the quotation marks.
        text: String,
    },
    /// A line that is none of those forms, including its `Picked` label.
    Unrecognized(String),
}

/// `Meaning: operationalization by <agent name>: <text>`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Meaning {
    /// An operationalization credited to `agent`.
    Operationalization {
        /// The agent name between `by` and the colon.
        agent: String,
        /// The text after that colon, without one leading space.
        text: String,
    },
    /// Text that does not start with that form. The string is the text after `Meaning:`.
    Unrecognized(String),
}

/// A calendar day and clock time in America/Chicago.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Timestamp {
    /// Year, as four digits.
    pub year: u16,
    /// Month from 1 to 12.
    pub month: u8,
    /// Day of the month, valid for `month` and `year`.
    pub day: u8,
    /// Clock time.
    pub time: TimeOfDay,
}

/// A 12-hour clock time. The zone is fixed, so it is not stored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TimeOfDay {
    /// Hour from 1 to 12.
    pub hour: u8,
    /// Minute from 0 to 59.
    pub minute: u8,
    /// `AM` or `PM`.
    pub meridiem: Meridiem,
}

/// The half of the day a clock time names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Meridiem {
    /// `AM`.
    Am,
    /// `PM`.
    Pm,
}

/// The words of one entry, without locations.
///
/// [`crate::render`] writes this and [`crate::parse_entry`] reads it back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decision {
    /// The `Card` field.
    pub card: Card,
    /// The `Asked` field.
    pub asked: Asked,
    /// The `Picked` lines, in order.
    pub picked: Vec<Picked>,
    /// The `Meaning` field.
    pub meaning: Meaning,
}

/// One parsed entry whose `Card`, `Asked` and `Meaning` fields are present.
///
/// `picked` may be empty; the checker reports that. A field that is present
/// but not an admitted form is the `Unrecognized` variant.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// The `Card` line.
    pub card: Located<Card>,
    /// The `Asked` line.
    pub asked: Located<Asked>,
    /// The `Picked` lines, in order.
    pub picked: Vec<Located<Picked>>,
    /// The `Meaning` line.
    pub meaning: Located<Meaning>,
}

impl Entry {
    /// The words of this entry, without their locations.
    #[must_use]
    pub fn decision(&self) -> Decision {
        Decision {
            card: self.card.value.clone(),
            asked: self.asked.value.clone(),
            picked: self.picked.iter().map(|pick| pick.value.clone()).collect(),
            meaning: self.meaning.value.clone(),
        }
    }
}

impl fmt::Display for Meridiem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Am => "AM",
            Self::Pm => "PM",
        })
    }
}

impl fmt::Display for TimeOfDay {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{:02} {}", self.hour, self.minute, self.meridiem)
    }
}

impl fmt::Display for Timestamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:04}-{:02}-{:02} {}{ZONE_SUFFIX}",
            self.year, self.month, self.day, self.time
        )
    }
}

/// The note text of `decision`, one field per line, in canonical form.
///
/// Quotation marks in a title, question or option are not escaped: the form
/// treats them as delimiters. A picked text may contain quotation marks; they
/// round-trip because the quoted text runs from the first mark to the last.
#[must_use]
pub fn render(decision: &Decision) -> String {
    let mut lines = Vec::with_capacity(3 + decision.picked.len());
    lines.push(render_card(&decision.card));
    lines.push(render_asked(&decision.asked));
    lines.extend(decision.picked.iter().map(render_picked));
    lines.push(render_meaning(&decision.meaning));
    lines.join("\n")
}

fn render_card(card: &Card) -> String {
    match card {
        Card::Typed => "Card: none (typed)".to_owned(),
        Card::Card { title, timestamp } => format!("Card: \"{title}\", {timestamp}"),
        Card::Unrecognized(text) => format!("Card: {text}"),
    }
}

fn render_asked(asked: &Asked) -> String {
    match asked {
        Asked::Typed => "Asked: none (typed)".to_owned(),
        Asked::Question { text, options } => {
            let listed = options
                .iter()
                .map(|option| format!("\"{option}\""))
                .collect::<Vec<_>>()
                .join(" / ");
            if text.is_empty() {
                format!("Asked: Options: {listed}")
            } else {
                format!("Asked: {text} Options: {listed}")
            }
        }
        Asked::Unrecognized(text) => format!("Asked: {text}"),
    }
}

fn render_picked(picked: &Picked) -> String {
    match picked {
        Picked::Option(text) => format!("Picked: \"{text}\""),
        Picked::TypedNoOption(text) => {
            format!("Picked, typed (no option chosen): \"{text}\"")
        }
        Picked::TypedAt { time, text } => format!("Picked, {time}{ZONE_SUFFIX}: \"{text}\""),
        Picked::Unrecognized(text) => text.clone(),
    }
}

fn render_meaning(meaning: &Meaning) -> String {
    match meaning {
        Meaning::Operationalization { agent, text } if text.is_empty() => {
            format!("Meaning: operationalization by {agent}:")
        }
        Meaning::Operationalization { agent, text } => {
            format!("Meaning: operationalization by {agent}: {text}")
        }
        Meaning::Unrecognized(text) => format!("Meaning: {text}"),
    }
}

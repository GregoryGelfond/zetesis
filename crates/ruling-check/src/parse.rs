//! Read Decision fields from a note.
//!
//! A field starts at a line whose text, ignoring leading whitespace, begins
//! with `Card:`, `Asked:`, `Picked:`, `Picked,` or `Meaning:`. It runs until
//! the next field, or until a heading of level 1 or 2. Blank lines and other
//! continuation lines belong to the field; continuations are joined with one
//! space. The walk is a loop over the note's lines.

use crate::model::{
    Asked, Card, Entry, Located, Meaning, Meridiem, Picked, Span, TimeOfDay, Timestamp, ZONE_SUFFIX,
};
use std::path::Path;

pub(crate) struct Scan {
    pub drafts: Vec<Draft>,
    pub outside: Vec<Outside>,
    pub strays: Vec<Stray>,
}

#[derive(Clone)]
pub(crate) struct Draft {
    pub card: Located<Card>,
    pub asked: Vec<Located<Asked>>,
    pub picked: Vec<Located<Picked>>,
    pub meaning: Vec<Located<Meaning>>,
}

pub(crate) enum Outside {
    Card(Line),
    Asked(Line),
    Picked(Line),
}

pub(crate) struct Line {
    pub span: Span,
    pub source: String,
}

pub(crate) enum Stray {
    Asked(Located<Asked>),
    Picked(Located<Picked>),
    Meaning(Located<Meaning>),
}

enum Raw {
    Card(Located<Card>),
    Asked(Located<Asked>),
    Picked(Located<Picked>),
    Meaning(Located<Meaning>),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Card,
    Asked,
    Picked,
    Meaning,
}

/// Entries in `text` whose `Card`, `Asked` and `Meaning` are all present.
/// `path` is recorded on each span. Incomplete entries are omitted; [`crate::check`]
/// reports them.
pub(crate) fn entries(path: &Path, text: &str) -> Vec<Entry> {
    scan(path, text, false)
        .drafts
        .into_iter()
        .filter_map(complete)
        .collect()
}

/// The one entry in `text`, read as a Decision body with no heading.
pub(crate) fn one_entry(text: &str) -> Result<Entry, Scan> {
    let scan = scan(Path::new("<entry>"), text, true);
    let entry = if scan.outside.is_empty() && scan.strays.is_empty() {
        match scan.drafts.as_slice() {
            [draft] => complete(draft.clone()),
            _ => None,
        }
    } else {
        None
    };
    entry.ok_or(scan)
}

pub(crate) fn scan(path: &Path, text: &str, mut inside: bool) -> Scan {
    let lines = split_lines(text);
    let mut fields = Vec::new();
    let mut outside = Vec::new();
    let mut index = 0;
    while index < lines.len() {
        let (number, line) = &lines[index];
        if let Some((level, title)) = heading(line)
            && level <= 2
        {
            inside = title == "Decision";
            index += 1;
            continue;
        }
        if inside {
            if let Some((field, next)) = take(path, &lines, index) {
                fields.push(field);
                index = next;
                continue;
            }
        } else if let Some(hit) = outside_line(path, *number, line) {
            outside.push(hit);
        }
        index += 1;
    }
    group(fields, outside)
}

fn complete(draft: Draft) -> Option<Entry> {
    if draft.asked.len() != 1 || draft.meaning.len() != 1 {
        return None;
    }
    let mut asked = draft.asked;
    let mut meaning = draft.meaning;
    Some(Entry {
        card: draft.card,
        asked: asked.pop()?,
        picked: draft.picked,
        meaning: meaning.pop()?,
    })
}

fn group(fields: Vec<Raw>, outside: Vec<Outside>) -> Scan {
    let mut drafts = Vec::new();
    let mut strays = Vec::new();
    let mut current = None;
    for field in fields {
        match field {
            Raw::Card(card) => {
                if let Some(done) = current.take() {
                    drafts.push(done);
                }
                current = Some(Draft {
                    card,
                    asked: Vec::new(),
                    picked: Vec::new(),
                    meaning: Vec::new(),
                });
            }
            Raw::Asked(asked) => {
                if let Some(draft) = current.as_mut() {
                    draft.asked.push(asked);
                } else {
                    strays.push(Stray::Asked(asked));
                }
            }
            Raw::Picked(picked) => {
                if let Some(draft) = current.as_mut() {
                    draft.picked.push(picked);
                } else {
                    strays.push(Stray::Picked(picked));
                }
            }
            Raw::Meaning(meaning) => {
                if let Some(draft) = current.as_mut() {
                    draft.meaning.push(meaning);
                } else {
                    strays.push(Stray::Meaning(meaning));
                }
            }
        }
    }
    if let Some(done) = current {
        drafts.push(done);
    }
    Scan {
        drafts,
        outside,
        strays,
    }
}

fn take(path: &Path, lines: &[(u32, String)], start: usize) -> Option<(Raw, usize)> {
    let (number, line) = &lines[start];
    let trimmed = line.trim();
    kind_of(trimmed)?;
    let mut parts = vec![trimmed.to_owned()];
    let mut index = start + 1;
    while index < lines.len() {
        let (_, next) = &lines[index];
        if heading(next).is_some_and(|(level, _)| level <= 2) || kind_of(next.trim()).is_some() {
            break;
        }
        let piece = next.trim();
        if !piece.is_empty() {
            parts.push(piece.to_owned());
        }
        index += 1;
    }
    let located = locate(path, *number, line);
    let value = interpret(&parts.join(" "), located);
    Some((value?, index))
}

fn interpret(full: &str, line: Line) -> Option<Raw> {
    let trimmed = full.trim();
    if let Some(body) = trimmed.strip_prefix("Card:") {
        return Some(Raw::Card(placed(line, parse_card(body.trim()))));
    }
    if let Some(body) = trimmed.strip_prefix("Asked:") {
        return Some(Raw::Asked(placed(line, parse_asked(body.trim()))));
    }
    if let Some(body) = trimmed.strip_prefix("Meaning:") {
        return Some(Raw::Meaning(placed(line, parse_meaning(body.trim()))));
    }
    if trimmed.starts_with("Picked:") || trimmed.starts_with("Picked,") {
        return Some(Raw::Picked(placed(line, parse_picked(trimmed))));
    }
    None
}

fn placed<T>(line: Line, value: T) -> Located<T> {
    Located {
        value,
        span: line.span,
        source: line.source,
    }
}

fn outside_line(path: &Path, number: u32, line: &str) -> Option<Outside> {
    let hit = locate(path, number, line);
    match kind_of(line.trim())? {
        Kind::Card => Some(Outside::Card(hit)),
        Kind::Asked => Some(Outside::Asked(hit)),
        Kind::Picked => Some(Outside::Picked(hit)),
        Kind::Meaning => None,
    }
}

fn locate(path: &Path, number: u32, line: &str) -> Line {
    Line {
        span: Span {
            path: path.to_path_buf(),
            line: number,
            column: column(line),
        },
        source: line.to_owned(),
    }
}

fn kind_of(trimmed: &str) -> Option<Kind> {
    if trimmed.starts_with("Card:") {
        Some(Kind::Card)
    } else if trimmed.starts_with("Asked:") {
        Some(Kind::Asked)
    } else if trimmed.starts_with("Meaning:") {
        Some(Kind::Meaning)
    } else if trimmed.starts_with("Picked:") || trimmed.starts_with("Picked,") {
        Some(Kind::Picked)
    } else {
        None
    }
}

fn column(line: &str) -> u32 {
    let leading = line
        .chars()
        .take_while(|character| character.is_whitespace())
        .count();
    u32::try_from(leading.saturating_add(1)).unwrap_or(u32::MAX)
}

fn heading(line: &str) -> Option<(usize, &str)> {
    let trimmed = line.trim();
    let level = trimmed.chars().take_while(|mark| *mark == '#').count();
    if !(1..=6).contains(&level) {
        return None;
    }
    let rest = trimmed.get(level..)?.strip_prefix(' ')?;
    Some((level, rest.trim()))
}

fn split_lines(text: &str) -> Vec<(u32, String)> {
    let mut pieces: Vec<&str> = text.split('\n').collect();
    if pieces.last().is_some_and(|piece| piece.is_empty()) {
        pieces.pop();
    }
    pieces
        .into_iter()
        .enumerate()
        .map(|(index, piece)| {
            let line = piece.strip_suffix('\r').unwrap_or(piece);
            let number = u32::try_from(index + 1).unwrap_or(u32::MAX);
            (number, line.to_owned())
        })
        .collect()
}

fn parse_card(body: &str) -> Card {
    if body == "none (typed)" {
        return Card::Typed;
    }
    if let Some((title, timestamp)) = titled(body) {
        return Card::Card { title, timestamp };
    }
    Card::Unrecognized(body.to_owned())
}

fn titled(body: &str) -> Option<(String, Timestamp)> {
    if !body.starts_with('"') {
        return None;
    }
    let mut search = 1;
    let mut found = None;
    while let Some(at) = body[search..].find("\", ") {
        let quote = search + at;
        if let Some(timestamp) = parse_timestamp(body[quote + 3..].trim()) {
            found = Some((body[1..quote].to_owned(), timestamp));
        }
        search = quote + 1;
    }
    found
}

fn parse_timestamp(text: &str) -> Option<Timestamp> {
    let text = text.strip_suffix(ZONE_SUFFIX)?;
    let (date, clock) = text.split_once(' ')?;
    let (year, month, day) = parse_date(date)?;
    Some(Timestamp {
        year,
        month,
        day,
        time: parse_clock(clock)?,
    })
}

fn parse_date(text: &str) -> Option<(u16, u8, u8)> {
    let mut parts = text.split('-');
    let year = parts.next()?;
    let month = parts.next()?;
    let day = parts.next()?;
    if parts.next().is_some() || year.len() != 4 || month.len() != 2 || day.len() != 2 {
        return None;
    }
    let year = year.parse().ok()?;
    let month = month.parse().ok()?;
    let day = day.parse().ok()?;
    valid_date(year, month, day).then_some((year, month, day))
}

fn valid_date(year: u16, month: u8, day: u8) -> bool {
    let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    let last = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    (1..=last).contains(&day)
}

fn parse_clock(text: &str) -> Option<TimeOfDay> {
    let (hour_minute, half) = text.split_once(' ')?;
    let meridiem = match half {
        "AM" => Meridiem::Am,
        "PM" => Meridiem::Pm,
        _ => return None,
    };
    let (hour, minute) = hour_minute.split_once(':')?;
    if !(1..=2).contains(&hour.len()) || minute.len() != 2 {
        return None;
    }
    if !hour.bytes().all(|byte| byte.is_ascii_digit())
        || !minute.bytes().all(|byte| byte.is_ascii_digit())
    {
        return None;
    }
    let hour = hour.parse().ok()?;
    let minute = minute.parse().ok()?;
    ((1..=12).contains(&hour) && minute <= 59).then_some(TimeOfDay {
        hour,
        minute,
        meridiem,
    })
}

fn parse_zoned_clock(text: &str) -> Option<TimeOfDay> {
    parse_clock(text.strip_suffix(ZONE_SUFFIX)?)
}

fn parse_asked(body: &str) -> Asked {
    if body == "none (typed)" {
        return Asked::Typed;
    }
    if let Some((question, rest)) = body.split_once("Options: ")
        && let Some(options) = option_list(rest.trim())
    {
        return Asked::Question {
            text: question.trim().to_owned(),
            options,
        };
    }
    Asked::Unrecognized(body.to_owned())
}

fn option_list(text: &str) -> Option<Vec<String>> {
    let mut rest = text.trim();
    if rest.is_empty() {
        return None;
    }
    let mut options = Vec::new();
    loop {
        if !rest.starts_with('"') {
            return None;
        }
        let end = closing_quote(rest)?;
        options.push(rest[1..end].to_owned());
        let after = &rest[end + 1..];
        if after.trim().is_empty() {
            return Some(options);
        }
        rest = separator(after)?;
        if rest.is_empty() {
            return None;
        }
    }
}

fn closing_quote(text: &str) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut index = 1;
    while index < bytes.len() {
        if bytes[index] == b'"' {
            let after = &text[index + 1..];
            if after.trim().is_empty() || separator(after).is_some() {
                return Some(index);
            }
        }
        index += 1;
    }
    None
}

/// The text after a `/` separator that has whitespace on both sides.
fn separator(after: &str) -> Option<&str> {
    let trimmed = after.trim_start();
    if trimmed.len() == after.len() {
        return None;
    }
    let rest = trimmed.strip_prefix('/')?;
    let body = rest.trim_start();
    (body.len() < rest.len()).then_some(body)
}

fn parse_picked(line: &str) -> Picked {
    if let Some(rest) = line.strip_prefix("Picked: ")
        && let Some(text) = whole_quote(rest)
    {
        return Picked::Option(text);
    }
    if let Some(rest) = line.strip_prefix("Picked, typed (no option chosen): ")
        && let Some(text) = whole_quote(rest)
    {
        return Picked::TypedNoOption(text);
    }
    if let Some(rest) = line.strip_prefix("Picked, ")
        && let Some((time, text)) = timed_pick(rest)
    {
        return Picked::TypedAt { time, text };
    }
    Picked::Unrecognized(line.to_owned())
}

fn timed_pick(rest: &str) -> Option<(TimeOfDay, String)> {
    let (clock, quoted) = rest.split_once(": ")?;
    Some((parse_zoned_clock(clock)?, whole_quote(quoted)?))
}

fn whole_quote(text: &str) -> Option<String> {
    (text.len() >= 2 && text.starts_with('"') && text.ends_with('"'))
        .then(|| text[1..text.len() - 1].to_owned())
}

fn parse_meaning(body: &str) -> Meaning {
    operationalization(body).map_or_else(
        || Meaning::Unrecognized(body.to_owned()),
        |(agent, text)| Meaning::Operationalization { agent, text },
    )
}

fn operationalization(body: &str) -> Option<(String, String)> {
    let rest = body.strip_prefix("operationalization by ")?;
    let (agent, text) = agent_then_colon(rest)?;
    let text = text.strip_prefix(' ').unwrap_or(text);
    Some((agent, text.to_owned()))
}

fn agent_then_colon(text: &str) -> Option<(String, &str)> {
    let mut rest = text;
    let mut agent = String::new();
    loop {
        let word_end = rest
            .find(|character: char| !character.is_alphanumeric())
            .unwrap_or(rest.len());
        if word_end == 0 {
            return None;
        }
        if !agent.is_empty() {
            agent.push(' ');
        }
        agent.push_str(&rest[..word_end]);
        rest = &rest[word_end..];
        if let Some(after) = rest.strip_prefix(':') {
            return Some((agent, after));
        }
        rest = rest.strip_prefix(' ')?;
    }
}

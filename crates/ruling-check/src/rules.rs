//! The five Decision rules. This module is the only place they are stated.

use crate::diagnostic::{Diagnostic, Finding};
use crate::model::{Asked, Card, Located, Meaning, Picked, Span};
use crate::parse::{Draft, Outside, Scan, Stray};

const TYPED_ASKED: &str = "Asked: none (typed)";
const TYPED_PICKED: &str = "Picked, H:MM AM|PM America/Chicago: \"...\"";
const CARD_FORM: &str = "\"<title>\", YYYY-MM-DD H:MM AM|PM America/Chicago";
const CARD_ASKED: &str = "a card entry needs Options: with at least two, or a typed Picked";
const CARD_PICKED: &str =
    "Picked: \"x\" matching an option byte for byte, or Picked, typed (no option chosen): \"...\"";
const MEANING_FORM: &str = "operationalization by <agent name>:";
const SECTION_FORM: &str = "Card, Asked and Picked lines only under ## Decision";

pub(crate) fn diagnose(scan: &Scan) -> Vec<Diagnostic> {
    let mut found = Vec::new();
    for stray in &scan.strays {
        found.push(stray_line(stray));
    }
    for draft in &scan.drafts {
        found.extend(diagnose_draft(draft));
    }
    for outside in &scan.outside {
        found.push(outside_line(outside));
    }
    found.sort_by_key(|diagnostic| {
        let finding = diagnostic.finding();
        (finding.line, finding.column, diagnostic.rule())
    });
    found
}

fn diagnose_draft(draft: &Draft) -> Vec<Diagnostic> {
    let mut found = match &draft.card.value {
        Card::Typed => typed(draft),
        Card::Card { .. } => {
            let mut found = card_asked(draft);
            found.extend(card_picked(draft));
            found
        }
        Card::Unrecognized(text) => {
            let mut found = vec![Diagnostic::CardEntry(at(
                &draft.card.span,
                &draft.card.source,
                format!("Card is {}", excerpt(text)),
                CARD_FORM,
            ))];
            found.extend(asked_extras(draft, Diagnostic::CardEntry));
            found
        }
    };
    found.extend(meaning(draft));
    found
}

fn typed(draft: &Draft) -> Vec<Diagnostic> {
    let mut found = Vec::new();
    match draft.asked.first() {
        None => found.push(Diagnostic::TypedEntry(at(
            &draft.card.span,
            &draft.card.source,
            "no Asked line",
            TYPED_ASKED,
        ))),
        Some(asked) => {
            if let Some(diagnostic) = typed_asked(asked) {
                found.push(diagnostic);
            }
        }
    }
    found.extend(asked_extras(draft, Diagnostic::TypedEntry));
    found.extend(typed_picks(draft));
    found
}

fn typed_asked(asked: &Located<Asked>) -> Option<Diagnostic> {
    let found = match &asked.value {
        Asked::Typed => return None,
        Asked::Question { options, .. } => listed(options.len()),
        Asked::Unrecognized(text) => format!("Asked is {}", excerpt(text)),
    };
    Some(Diagnostic::TypedEntry(at(
        &asked.span,
        &asked.source,
        found,
        TYPED_ASKED,
    )))
}

fn typed_picks(draft: &Draft) -> Vec<Diagnostic> {
    if draft.picked.is_empty() {
        let (span, source) = anchor(draft);
        return vec![Diagnostic::TypedEntry(at(
            span,
            source,
            "no Picked line",
            TYPED_PICKED,
        ))];
    }
    draft.picked.iter().filter_map(typed_pick).collect()
}

fn typed_pick(pick: &Located<Picked>) -> Option<Diagnostic> {
    let found = match &pick.value {
        Picked::TypedAt { .. } => return None,
        Picked::Option(text) => format!("Picked \"{text}\" is an option pick"),
        Picked::TypedNoOption(_) => "Picked is typed (no option chosen)".to_owned(),
        Picked::Unrecognized(text) => format!("Picked is {}", excerpt(text)),
    };
    Some(Diagnostic::TypedEntry(at(
        &pick.span,
        &pick.source,
        found,
        TYPED_PICKED,
    )))
}

fn card_asked(draft: &Draft) -> Vec<Diagnostic> {
    let mut found = Vec::new();
    match draft.asked.first() {
        None => found.push(Diagnostic::CardEntry(at(
            &draft.card.span,
            &draft.card.source,
            "no Asked line",
            CARD_ASKED,
        ))),
        Some(asked) => {
            if let Some(text) = card_question(asked) {
                found.push(Diagnostic::CardEntry(at(
                    &asked.span,
                    &asked.source,
                    text,
                    CARD_ASKED,
                )));
            }
        }
    }
    found.extend(asked_extras(draft, Diagnostic::CardEntry));
    found
}

fn card_question(asked: &Located<Asked>) -> Option<String> {
    match &asked.value {
        Asked::Question { options, .. } if options.len() >= 2 => None,
        Asked::Question { options, .. } => Some(listed(options.len())),
        Asked::Typed => Some("Asked is none (typed)".to_owned()),
        Asked::Unrecognized(text) => Some(format!("Asked is {}", excerpt(text))),
    }
}

fn card_picked(draft: &Draft) -> Vec<Diagnostic> {
    let options = match draft.asked.first() {
        Some(Located {
            value: Asked::Question { options, .. },
            ..
        }) => options.as_slice(),
        _ => &[],
    };
    if draft.picked.is_empty() {
        let (span, source) = anchor(draft);
        return vec![Diagnostic::Picked(at(
            span,
            source,
            "no Picked line",
            CARD_PICKED,
        ))];
    }
    draft
        .picked
        .iter()
        .filter_map(|pick| picked_line(pick, options))
        .collect()
}

fn picked_line(pick: &Located<Picked>, options: &[String]) -> Option<Diagnostic> {
    let found = match &pick.value {
        Picked::Option(text) if options.iter().any(|option| option == text) => return None,
        Picked::Option(text) => format!("Picked \"{text}\" matches no option"),
        Picked::TypedNoOption(_) => return None,
        Picked::TypedAt { time, .. } => format!("Picked at {time}"),
        Picked::Unrecognized(text) => format!("Picked is {}", excerpt(text)),
    };
    Some(Diagnostic::Picked(at(
        &pick.span,
        &pick.source,
        found,
        CARD_PICKED,
    )))
}

fn meaning(draft: &Draft) -> Vec<Diagnostic> {
    let mut found = Vec::new();
    match draft.meaning.first() {
        None => {
            let (span, source) = meaning_anchor(draft);
            found.push(Diagnostic::Meaning(at(
                span,
                source,
                "no Meaning line",
                MEANING_FORM,
            )));
        }
        Some(meaning) => {
            if let Meaning::Unrecognized(text) = &meaning.value {
                found.push(Diagnostic::Meaning(at(
                    &meaning.span,
                    &meaning.source,
                    format!("Meaning starts with {}", excerpt(text)),
                    MEANING_FORM,
                )));
            }
        }
    }
    for extra in draft.meaning.iter().skip(1) {
        found.push(Diagnostic::Meaning(at(
            &extra.span,
            &extra.source,
            "a second Meaning line",
            "one Meaning line",
        )));
    }
    found
}

fn asked_extras(draft: &Draft, make: fn(Finding) -> Diagnostic) -> Vec<Diagnostic> {
    draft
        .asked
        .iter()
        .skip(1)
        .map(|asked| {
            make(at(
                &asked.span,
                &asked.source,
                "a second Asked line",
                "one Asked line",
            ))
        })
        .collect()
}

fn stray_line(stray: &Stray) -> Diagnostic {
    match stray {
        Stray::Asked(field) => Diagnostic::CardEntry(at(
            &field.span,
            &field.source,
            "Asked before Card",
            "an entry starts with Card:",
        )),
        Stray::Picked(field) => Diagnostic::Picked(at(
            &field.span,
            &field.source,
            "Picked before Card",
            CARD_PICKED,
        )),
        Stray::Meaning(field) => Diagnostic::Meaning(at(
            &field.span,
            &field.source,
            "Meaning before Card",
            MEANING_FORM,
        )),
    }
}

fn outside_line(hit: &Outside) -> Diagnostic {
    let (name, line) = match hit {
        Outside::Card(line) => ("Card", line),
        Outside::Asked(line) => ("Asked", line),
        Outside::Picked(line) => ("Picked", line),
    };
    Diagnostic::OutsideDecision(at(
        &line.span,
        &line.source,
        format!("{name} line"),
        SECTION_FORM,
    ))
}

fn anchor(draft: &Draft) -> (&Span, &str) {
    if let Some(asked) = draft.asked.first() {
        (&asked.span, asked.source.as_str())
    } else {
        (&draft.card.span, draft.card.source.as_str())
    }
}

fn meaning_anchor(draft: &Draft) -> (&Span, &str) {
    if let Some(pick) = draft.picked.last() {
        (&pick.span, pick.source.as_str())
    } else {
        anchor(draft)
    }
}

fn at(span: &Span, source: &str, found: impl Into<String>, expected: &str) -> Finding {
    Finding {
        path: span.path.clone(),
        line: span.line,
        column: span.column,
        source: source.to_owned(),
        found: found.into(),
        expected: expected.to_owned(),
    }
}

fn excerpt(text: &str) -> String {
    let mut chars = text.chars();
    let body: String = chars.by_ref().take(80).collect();
    if chars.next().is_some() {
        format!("{body}...")
    } else {
        body
    }
}

fn listed(count: usize) -> String {
    if count == 1 {
        "Asked lists 1 option".to_owned()
    } else {
        format!("Asked lists {count} options")
    }
}

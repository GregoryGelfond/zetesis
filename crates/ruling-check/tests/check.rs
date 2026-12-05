//! Each test states one proposition about Decision-card checking.

use ruling_check::{
    Asked, Card, Decision, Diagnostic, Fault, Limits, Meaning, Meridiem, Picked, TimeOfDay,
    Timestamp, check, check_within, parse, parse_entry, render, report,
};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

#[cfg(unix)]
use std::os::unix::ffi::OsStringExt;
#[cfg(unix)]
use std::os::unix::fs::{PermissionsExt, symlink};

struct Temp {
    path: PathBuf,
}

impl Temp {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "ruling-check-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }

    fn write(&self, name: &str, text: &str) -> PathBuf {
        let path = self.path.join(name);
        fs::write(&path, text).unwrap();
        path
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        #[cfg(unix)]
        {
            let _ = fs::set_permissions(&self.path, fs::Permissions::from_mode(0o700));
            if let Ok(entries) = fs::read_dir(&self.path) {
                for entry in entries.flatten() {
                    let _ = fs::set_permissions(entry.path(), fs::Permissions::from_mode(0o700));
                }
            }
        }
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn fixture(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name);
    fs::read_to_string(path).unwrap()
}

fn check_fixture(name: &str) -> (Temp, Vec<Diagnostic>) {
    let temp = Temp::new();
    temp.write(name, &fixture(name));
    let found = check(temp.path()).unwrap();
    (temp, found)
}

fn note(text: &str) -> (Temp, Vec<Diagnostic>) {
    let temp = Temp::new();
    temp.write("note.md", text);
    let found = check(temp.path()).unwrap();
    (temp, found)
}

#[test]
fn a_typed_entry_passes() {
    let (_temp, found) = check_fixture("typed_passes.md");
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn a_later_typed_pick_is_checked() {
    let (_temp, found) = check_fixture("typed_fails.md");
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].rule(), "typed entry");
    assert_eq!(
        found[0].finding().found,
        "Picked \"a card pick\" is an option pick"
    );
    assert_eq!(found[0].finding().line, 5);
}

#[test]
fn an_earlier_typed_pick_is_checked() {
    let (_temp, found) = check_fixture("typed_first_pick_fails.md");
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].rule(), "typed entry");
    assert_eq!(found[0].finding().line, 4);
}

#[test]
fn a_card_entry_with_two_options_passes() {
    let (_temp, found) = check_fixture("card_passes.md");
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn a_card_entry_with_three_options_passes() {
    let (_temp, found) = check_fixture("card_three.md");
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn one_option_needs_a_typed_pick_or_another() {
    let temp = Temp::new();
    let path = temp.write("card_one_option.md", &fixture("card_one_option.md"));
    let found = check(temp.path()).unwrap();
    assert_eq!(found.len(), 1, "{found:?}");
    let diagnostic = &found[0];
    assert_eq!(diagnostic.rule(), "card entry");
    let source = "Asked: Where next? Options: \"Only\"";
    let expected = format!(
        "error: card entry: Asked lists 1 option; a card entry needs Options: with at least two, or a typed Picked\n --> {}:3:1\n  |\n3 | {source}\n  | {carets}\n",
        path.display(),
        carets = "^".repeat(source.chars().count()),
    );
    assert_eq!(diagnostic.to_string(), expected);
}

#[test]
fn a_typed_non_choice_is_a_card_pick() {
    let (_temp, found) = check_fixture("picked_typed_no_option.md");
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn a_pick_must_match_an_option_byte_for_byte() {
    let (_temp, found) = check_fixture("picked_drift.md");
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].rule(), "picked");
    assert_eq!(
        found[0].finding().found,
        "Picked \"Defer cuda\" matches no option"
    );
}

#[test]
fn meaning_names_an_operationalizing_agent() {
    let (_temp, found) = check_fixture("meaning_fails.md");
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].rule(), "meaning");
    assert!(
        found[0]
            .finding()
            .found
            .starts_with("Meaning starts with recommendation he selected"),
        "{found:?}"
    );
    assert_eq!(
        found[0].finding().expected,
        "operationalization by <agent name>:"
    );
}

#[test]
fn card_lines_outside_decision_are_rejected() {
    let (_temp, found) = check_fixture("outside_fails.md");
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].rule(), "decision section");
    assert_eq!(found[0].finding().found, "Card line");
    assert_eq!(found[0].finding().line, 2);
    assert_eq!(
        found[0].finding().expected,
        "Card, Asked and Picked lines only under ## Decision"
    );
}

#[test]
fn meaning_outside_decision_is_not_a_violation() {
    let (_temp, found) = note(
        "\
## Context
Meaning: operationalization by Zetesis Architect: context
## Decision
Card: none (typed)
Asked: none (typed)
Picked, 8:50 AM America/Chicago: \"inside\"
Meaning: operationalization by Zetesis Architect: inside
",
    );
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn a_wrapped_option_joins_on_one_space() {
    let temp = Temp::new();
    let text = fixture("continuation.md");
    let path = temp.write("continuation.md", &text);
    let entries = parse(&path, &text);
    assert_eq!(entries.len(), 1);
    let Asked::Question { options, .. } = &entries[0].asked.value else {
        panic!("{:?}", entries[0].asked.value);
    };
    assert_eq!(
        options.as_slice(),
        [
            "Rent NVIDIA cloud time when it's ready",
            "Wait for DGX access",
            "Defer CUDA entirely for now",
        ]
    );
    let Meaning::Operationalization { text, .. } = &entries[0].meaning.value else {
        panic!("{:?}", entries[0].meaning.value);
    };
    assert_eq!(text, "the choice stands");
    assert!(check(temp.path()).unwrap().is_empty());
}

#[test]
fn crlf_notes_parse_as_lf_notes() {
    let lf = fixture("continuation.md");
    let crlf = lf.replace('\n', "\r\n");
    let left = parse(Path::new("lf.md"), &lf);
    let right = parse(Path::new("crlf.md"), &crlf);
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].decision(), right[0].decision());
    assert_eq!(left[0].card.span.line, right[0].card.span.line);
    assert_eq!(left[0].asked.span.line, right[0].asked.span.line);
}

#[test]
fn non_utf8_notes_are_a_fault() {
    let temp = Temp::new();
    fs::write(temp.path().join("note.md"), [0xff, 0xfe]).unwrap();
    let fault = check(temp.path()).unwrap_err();
    assert!(matches!(fault, Fault::NotUtf8 { .. }), "{fault}");
    assert_eq!(
        fault.to_string(),
        format!("{}: not UTF-8", temp.path().join("note.md").display())
    );
}

#[test]
#[cfg(unix)]
fn an_unreadable_fault_exposes_its_io_error() {
    let temp = Temp::new();
    let missing = temp.path().join("absent");
    let fault = check(&missing).unwrap_err();
    let source = std::error::Error::source(&fault).expect("io error");
    assert!(!source.to_string().is_empty());
}

#[test]
fn an_unreadable_directory_is_a_fault() {
    let temp = Temp::new();
    fs::set_permissions(temp.path(), fs::Permissions::from_mode(0o000)).unwrap();
    let fault = check(temp.path()).unwrap_err();
    assert!(matches!(fault, Fault::Unreadable { .. }), "{fault}");
}

#[test]
#[cfg(unix)]
fn an_unreadable_note_is_a_fault() {
    let temp = Temp::new();
    let path = temp.write("note.md", "Card: none (typed)\n");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();
    let fault = check(temp.path()).unwrap_err();
    assert!(matches!(fault, Fault::Unreadable { .. }), "{fault}");
}

#[test]
fn a_missing_directory_is_a_fault() {
    let temp = Temp::new();
    let missing = temp.path().join("absent");
    let fault = check(&missing).unwrap_err();
    assert!(matches!(fault, Fault::Unreadable { .. }), "{fault}");
    assert!(
        fault
            .to_string()
            .starts_with(&missing.display().to_string())
    );
}

#[test]
#[cfg(unix)]
fn a_markdown_symlink_is_not_followed() {
    let temp = Temp::new();
    let real = temp.write("real.md", "Card: none (typed)\n");
    let link = temp.path().join("note.md");
    symlink(&real, &link).unwrap();
    let fault = check(temp.path()).unwrap_err();
    match fault {
        Fault::SymbolicLink { path } => assert_eq!(path, link),
        other => panic!("{other}"),
    }
}

#[test]
#[cfg(unix)]
fn a_symlink_directory_is_not_followed() {
    let temp = Temp::new();
    let real = temp.path().join("real");
    fs::create_dir(&real).unwrap();
    fs::write(real.join("note.md"), b"## Decision\n").unwrap();
    let link = temp.path().join("link");
    symlink(&real, &link).unwrap();
    let fault = check(&link).unwrap_err();
    match fault {
        Fault::SymbolicLink { path } => assert_eq!(path, link),
        other => panic!("{other}"),
    }
}

#[test]
fn notes_are_only_md_files() {
    let temp = Temp::new();
    temp.write("notes.txt", "Card: none (typed)\n");
    temp.write("README.MD", "Card: none (typed)\n");
    assert!(check(temp.path()).unwrap().is_empty());
}

#[test]
#[cfg(unix)]
fn a_non_markdown_symlink_is_ignored() {
    let temp = Temp::new();
    symlink(temp.path().join("missing"), temp.path().join("notes.txt")).unwrap();
    temp.write("note.md", &fixture("typed_passes.md"));
    assert!(check(temp.path()).unwrap().is_empty());
}

#[test]
fn a_directory_named_like_a_note_is_a_fault() {
    let temp = Temp::new();
    fs::create_dir(temp.path().join("foo.md")).unwrap();
    let fault = check(temp.path()).unwrap_err();
    match fault {
        Fault::Unreadable { source, .. } => assert_eq!(source.to_string(), "not a file"),
        other => panic!("{other}"),
    }
}

#[test]
fn a_file_is_not_a_ruling_directory() {
    let temp = Temp::new();
    let path = temp.write("note.md", "");
    let fault = check(&path).unwrap_err();
    match fault {
        Fault::Unreadable { source, .. } => assert_eq!(source.to_string(), "not a directory"),
        other => panic!("{other}"),
    }
}

#[test]
fn file_byte_limit_is_exclusive_past_the_bound() {
    let temp = Temp::new();
    let path = temp.write("note.md", "abcd");
    let limits = |file_bytes| Limits {
        file_bytes,
        ..Limits::default()
    };
    assert!(check_within(temp.path(), limits(5)).unwrap().is_empty());
    assert!(check_within(temp.path(), limits(4)).unwrap().is_empty());
    match check_within(temp.path(), limits(3)).unwrap_err() {
        Fault::Limit {
            resource: "file bytes",
            limit: 3,
            path: found,
        } => assert_eq!(found, path),
        other => panic!("{other}"),
    }
}

#[test]
fn total_byte_limit_is_exclusive_past_the_bound() {
    let temp = Temp::new();
    temp.write("a.md", "aaa");
    temp.write("b.md", "bbb");
    let limits = |total_bytes| Limits {
        total_bytes,
        ..Limits::default()
    };
    assert!(check_within(temp.path(), limits(7)).unwrap().is_empty());
    assert!(check_within(temp.path(), limits(6)).unwrap().is_empty());
    match check_within(temp.path(), limits(5)).unwrap_err() {
        Fault::Limit {
            resource: "total bytes",
            limit: 5,
            ..
        } => {}
        other => panic!("{other}"),
    }
}

#[test]
fn entry_limit_counts_every_directory_entry() {
    let empty = Temp::new();
    let zero = Limits {
        entries: 0,
        ..Limits::default()
    };
    assert!(check_within(empty.path(), zero).unwrap().is_empty());

    let one = Temp::new();
    one.write("note.md", "");
    assert!(
        check_within(
            one.path(),
            Limits {
                entries: 2,
                ..Limits::default()
            }
        )
        .unwrap()
        .is_empty()
    );
    assert!(
        check_within(
            one.path(),
            Limits {
                entries: 1,
                ..Limits::default()
            }
        )
        .unwrap()
        .is_empty()
    );
    assert!(matches!(
        check_within(one.path(), zero).unwrap_err(),
        Fault::Limit {
            resource: "directory entries",
            limit: 0,
            ..
        }
    ));

    let both = Temp::new();
    both.write("note.md", "");
    both.write("note.txt", "");
    assert!(
        check_within(
            both.path(),
            Limits {
                entries: 2,
                ..Limits::default()
            }
        )
        .unwrap()
        .is_empty()
    );
    assert!(matches!(
        check_within(
            both.path(),
            Limits {
                entries: 1,
                ..Limits::default()
            }
        )
        .unwrap_err(),
        Fault::Limit {
            resource: "directory entries",
            limit: 1,
            ..
        }
    ));
}

#[test]
fn an_empty_directory_is_clean() {
    let temp = Temp::new();
    assert!(check(temp.path()).unwrap().is_empty());
}

#[test]
fn an_empty_note_has_no_diagnostics() {
    let (_temp, found) = note("");
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn the_card_timestamp_is_a_real_america_chicago_time() {
    let cases = [
        ("2024-02-29 8:00 AM America/Chicago", true),
        ("2023-02-29 8:00 AM America/Chicago", false),
        ("1900-02-29 8:00 AM America/Chicago", false),
        ("2000-02-29 12:00 PM America/Chicago", true),
        ("2024-02-30 8:00 AM America/Chicago", false),
        ("2024-04-31 8:00 AM America/Chicago", false),
        ("2024-00-10 8:00 AM America/Chicago", false),
        ("2026-12-04 10:55 AM America/New_York", false),
        ("2026-12-04 0:55 AM America/Chicago", false),
        ("2026-12-04 13:00 PM America/Chicago", false),
        ("2026-12-04 8:5 AM America/Chicago", false),
        ("2026-12-04 08:50 AM America/Chicago", true),
    ];
    for (stamp, accepts) in cases {
        let text = format!(
            "## Decision\nCard: \"Title\", {stamp}\nAsked: Where? Options: \"a\" / \"b\"\nPicked: \"a\"\nMeaning: operationalization by Zetesis Architect: ok\n"
        );
        let (_temp, found) = note(&text);
        let rejected = found.iter().any(|diagnostic| {
            diagnostic.rule() == "card entry" && diagnostic.finding().found.starts_with("Card is")
        });
        assert_eq!(!rejected, accepts, "{stamp}: {found:?}");
    }
}

#[test]
fn hour_eight_is_not_zero_padded() {
    let text = r#"## Decision
Card: none (typed)
Asked: none (typed)
Picked, 08:50 AM America/Chicago: "our "real floor" stays"
Meaning: operationalization by Zetesis Architect: ok
"#;
    let path = Path::new("note.md");
    let entries = parse(path, text);
    let Picked::TypedAt { time, text } = &entries[0].picked[0].value else {
        panic!("{:?}", entries[0].picked);
    };
    assert_eq!(time.hour, 8);
    assert_eq!(time.minute, 50);
    assert_eq!(time.meridiem, Meridiem::Am);
    assert_eq!(text, "our \"real floor\" stays");
    assert_eq!(
        render(&entries[0].decision()),
        "\
Card: none (typed)
Asked: none (typed)
Picked, 8:50 AM America/Chicago: \"our \"real floor\" stays\"
Meaning: operationalization by Zetesis Architect: ok"
    );
}

#[test]
fn a_withdrawn_suffix_is_not_an_option_pick() {
    let (_temp, found) = note(
        "\
## Decision
Card: \"Title\", 2026-12-04 10:55 AM America/Chicago
Asked: Where? Options: \"Extract a versioned corpus\" / \"Leave it\"
Picked: \"Extract a versioned corpus\" (withdrawn)
Meaning: operationalization by Zetesis Architect: later
",
    );
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].rule(), "picked");
    assert!(
        found[0].finding().found.contains("(withdrawn)"),
        "{found:?}"
    );
}

#[test]
fn a_bullet_mentioning_card_is_not_a_field() {
    let (_temp, found) = note(
        "\
- `Card:` names the card
- `Asked:` names the question
- `Picked:` names the choice
",
    );
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn a_blank_line_does_not_end_a_field() {
    let text = "\
## Decision
Card: none (typed)
Asked: none (typed)
Picked, 8:50 AM America/Chicago: \"inside\"
Meaning: operationalization by Zetesis Architect: the choice

stands
";
    let entries = parse(Path::new("note.md"), text);
    let Meaning::Operationalization { text, .. } = &entries[0].meaning.value else {
        panic!("{:?}", entries[0].meaning);
    };
    assert_eq!(text, "the choice stands");
}

#[test]
fn a_third_level_heading_does_not_end_decision() {
    let (_temp, found) = note(
        "\
## Decision
Card: none (typed)
Asked: none (typed)
Picked, 8:50 AM America/Chicago: \"inside\"
Meaning: operationalization by Zetesis Architect: inside
### Notes
Card: none (typed)
Asked: none (typed)
Picked, 9:07 PM America/Chicago: \"still inside\"
Meaning: operationalization by Zetesis Architect: still
",
    );
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn decision_provenance_is_not_the_decision_section() {
    let (_temp, found) = note(
        "\
## Decision provenance
Card: none (typed)
",
    );
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].rule(), "decision section");
}

#[test]
fn a_missing_meaning_is_reported() {
    let (_temp, found) = note(
        "\
## Decision
Card: none (typed)
Asked: none (typed)
Picked, 8:50 AM America/Chicago: \"inside\"
",
    );
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].rule(), "meaning");
    assert_eq!(found[0].finding().found, "no Meaning line");
}

#[test]
fn a_parenthetical_agent_is_not_the_agent_form() {
    let (_temp, found) = note(
        "\
## Decision
Card: none (typed)
Asked: none (typed)
Picked, 8:50 AM America/Chicago: \"inside\"
Meaning: operationalization by Zetesis Architect (design of record): stay
",
    );
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].rule(), "meaning");
}

#[test]
fn fenced_card_lines_are_still_fields() {
    let (_temp, found) = note(
        "\
## Context
```
Card: none (typed)
```
",
    );
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].rule(), "decision section");
    assert_eq!(found[0].finding().source, "Card: none (typed)");
}

#[test]
fn trailing_junk_is_not_an_option_list() {
    let (_temp, found) = note(
        "\
## Decision
Card: \"Title\", 2026-12-04 10:55 AM America/Chicago
Asked: Where? Options: \"a\" / \"b\" leftover
Picked, typed (no option chosen): \"a\"
Meaning: operationalization by Zetesis Architect: ok
",
    );
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].rule(), "card entry");
    assert!(found[0].finding().found.contains("leftover"), "{found:?}");
}

#[test]
fn an_indented_label_points_at_its_column() {
    let temp = Temp::new();
    let path = temp.write(
        "note.md",
        "\
## Decision
  Card: \"Title\", 2026-12-04 10:55 AM America/Chicago
  Asked: Where? Options: \"Only\"
  Picked: \"Only\"
  Meaning: operationalization by Zetesis Architect: ok
",
    );
    let found = check(temp.path()).unwrap();
    assert_eq!(found.len(), 1, "{found:?}");
    let source = "  Asked: Where? Options: \"Only\"";
    let expected = format!(
        "error: card entry: Asked lists 1 option; a card entry needs Options: with at least two, or a typed Picked\n --> {}:3:3\n  |\n3 | {source}\n  |   {carets}\n",
        path.display(),
        carets = "^".repeat(source.chars().count() - 2),
    );
    assert_eq!(found[0].to_string(), expected);
}

#[test]
fn diagnostics_are_separated_by_a_blank_line() {
    let (_temp, found) = note(
        "\
## Context
Card: none (typed)
## Decision
Card: none (typed)
Asked: none (typed)
Picked, 8:50 AM America/Chicago: \"inside\"
Meaning: recommendation, not an operationalization
",
    );
    assert_eq!(found.len(), 2, "{found:?}");
    assert_eq!(found[0].rule(), "decision section");
    assert_eq!(found[1].rule(), "meaning");
    let rendered = report(&found);
    assert!(
        rendered.starts_with("error: decision section:"),
        "{rendered}"
    );
    assert!(rendered.contains("\n\nerror: meaning:"), "{rendered}");
    assert!(rendered.ends_with('\n'));
    assert!(!rendered.ends_with("\n\n"));
}

#[test]
fn a_second_level_heading_ends_a_field() {
    let text = "\
## Decision
Card: none (typed)
Asked: none (typed)
Picked, 8:50 AM America/Chicago: \"x\"
Meaning: operationalization by Zetesis Architect: stays
## Context
not part of the meaning
";
    let entries = parse(Path::new("note.md"), text);
    let Meaning::Operationalization { text, .. } = &entries[0].meaning.value else {
        panic!("{:?}", entries[0].meaning);
    };
    assert_eq!(text, "stays");
}

#[test]
fn a_second_asked_line_is_not_a_complete_entry() {
    let text = "\
## Decision
Card: none (typed)
Asked: none (typed)
Asked: also asked
Picked, 8:50 AM America/Chicago: \"x\"
Meaning: operationalization by Zetesis Architect: x
";
    assert!(parse(Path::new("note.md"), text).is_empty());
}

#[test]
fn text_after_an_entry_is_not_part_of_the_entry() {
    let text = "\
Card: none (typed)
Asked: none (typed)
Picked, 8:50 AM America/Chicago: \"x\"
Meaning: operationalization by Zetesis Architect: x
## Context
Card: none (typed)
";
    assert!(parse_entry(text).is_err());
}

#[test]
fn an_empty_meaning_has_no_trailing_space() {
    let rendered = render(&Decision {
        card: Card::Typed,
        asked: Asked::Typed,
        picked: vec![Picked::TypedAt {
            time: TimeOfDay {
                hour: 8,
                minute: 0,
                meridiem: Meridiem::Am,
            },
            text: "x".to_owned(),
        }],
        meaning: Meaning::Operationalization {
            agent: "Zetesis Architect".to_owned(),
            text: String::new(),
        },
    });
    assert!(rendered.ends_with("Meaning: operationalization by Zetesis Architect:"));
    assert!(!rendered.ends_with(' '));
}

#[test]
fn a_card_date_uses_fixed_widths() {
    for stamp in [
        "20261-12-04 8:00 AM America/Chicago",
        "2026-012-04 8:00 AM America/Chicago",
        "2026-12-004 8:00 AM America/Chicago",
        "2026-12-04-01 8:00 AM America/Chicago",
    ] {
        let text = format!(
            "## Decision\nCard: \"Title\", {stamp}\nAsked: Where? Options: \"a\" / \"b\"\nPicked: \"a\"\nMeaning: operationalization by Zetesis Architect: ok\n"
        );
        let (_temp, found) = note(&text);
        assert!(
            found
                .iter()
                .any(|diagnostic| diagnostic.rule() == "card entry"),
            "{stamp}: {found:?}"
        );
    }
}

#[test]
fn a_clock_rejects_a_signed_minute() {
    let (_temp, found) = note(
        "\
## Decision
Card: none (typed)
Asked: none (typed)
Picked, 8:+0 AM America/Chicago: \"x\"
Meaning: operationalization by Zetesis Architect: ok
",
    );
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].rule(), "typed entry");
}

#[test]
fn an_option_separator_has_space_after_the_slash() {
    let (_temp, found) = note(
        "\
## Decision
Card: \"Title\", 2026-12-04 10:55 AM America/Chicago
Asked: Where? Options: \"a\" /\"b\"
Picked, typed (no option chosen): \"x\"
Meaning: operationalization by Zetesis Architect: ok
",
    );
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].rule(), "card entry");
}

#[test]
fn an_agent_name_is_single_spaced_words() {
    let (_temp, found) = note(
        "\
## Decision
Card: none (typed)
Asked: none (typed)
Picked, 8:50 AM America/Chicago: \"x\"
Meaning: operationalization by Zetesis  Architect: stay
",
    );
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].rule(), "meaning");
}

#[test]
fn notes_are_reported_in_path_order() {
    let temp = Temp::new();
    temp.write("b.md", &fixture("outside_fails.md"));
    temp.write("a.md", &fixture("meaning_fails.md"));
    let found = check(temp.path()).unwrap();
    let paths: Vec<_> = found
        .iter()
        .map(|diagnostic| diagnostic.finding().path.clone())
        .collect();
    let mut sorted = paths.clone();
    sorted.sort();
    assert_eq!(paths, sorted);
    assert!(paths.first().unwrap().ends_with("a.md"));
}

#[test]
#[cfg(unix)]
fn a_non_utf8_file_name_is_a_fault() {
    let temp = Temp::new();
    let mut bytes = vec![0xff];
    bytes.extend(b".md");
    let path = temp.path().join(std::ffi::OsString::from_vec(bytes));
    // APFS refuses the name with EILSEQ (84 on Linux, 92 on Darwin) and stores no entry.
    match fs::write(&path, b"ok") {
        Ok(()) => {
            let fault = check(temp.path()).unwrap_err();
            assert!(matches!(fault, Fault::NotUtf8 { .. }), "{fault}");
        }
        Err(error) => {
            let code = error.raw_os_error();
            assert!(code == Some(84) || code == Some(92), "{error}");
            assert!(check(temp.path()).unwrap().is_empty());
        }
    }
}

fn round_trip(decision: &Decision) {
    let text = render(decision);
    let entry = parse_entry(&text).unwrap_or_else(|diagnostics| {
        panic!("render did not parse:\n{text}\n{diagnostics:?}");
    });
    assert_eq!(&entry.decision(), decision);
    assert_eq!(entry.card.span.path, PathBuf::from("<entry>"));
    assert_eq!(entry.card.span.line, 1);
    assert_eq!(entry.card.span.column, 1);
    assert_eq!(entry.asked.span.line, 2);
    assert_eq!(entry.asked.span.column, 1);
    for (index, pick) in entry.picked.iter().enumerate() {
        assert_eq!(pick.span.line, 3 + u32::try_from(index).unwrap());
        assert_eq!(pick.span.column, 1);
        assert_eq!(pick.span.path, PathBuf::from("<entry>"));
    }
    let meaning_line = 3 + u32::try_from(entry.picked.len()).unwrap();
    assert_eq!(entry.meaning.span.line, meaning_line);
    assert_eq!(entry.meaning.span.column, 1);
    assert_eq!(entry.meaning.span.path, PathBuf::from("<entry>"));
}

proptest::proptest! {
    #[test]
    fn a_typed_entry_round_trips(
        hours in proptest::collection::vec(1_u8..=12, 1..=4),
        minutes in proptest::collection::vec(0_u8..=59, 1..=4),
        meridiems in proptest::collection::vec(proptest::prop_oneof![proptest::prelude::Just(Meridiem::Am), proptest::prelude::Just(Meridiem::Pm)], 1..=4),
        texts in proptest::collection::vec("[a-z]{0,24}", 1..=4),
        agent in "[A-Z][a-z]{1,8}( [A-Z][a-z]{1,8}){0,2}",
        sentence in "[a-z]{0,30}",
    ) {
        let count = hours.len().min(minutes.len()).min(meridiems.len()).min(texts.len());
        let picked = (0..count)
            .map(|index| Picked::TypedAt {
                time: TimeOfDay {
                    hour: hours[index],
                    minute: minutes[index],
                    meridiem: meridiems[index],
                },
                text: texts[index].clone(),
            })
            .collect();
        round_trip(&Decision {
            card: Card::Typed,
            asked: Asked::Typed,
            picked,
            meaning: Meaning::Operationalization {
                agent,
                text: sentence,
            },
        });
    }
}

proptest::proptest! {
    #[test]
    fn a_card_entry_round_trips(
        title in "[a-z]{0,20}",
        question in "[a-z]{0,20}",
        options in proptest::collection::hash_set("[a-z]{1,8}", 2..=4),
        year in 2000_u16..=2099,
        month in 1_u8..=12,
        day in 1_u8..=28,
        hour in 1_u8..=12,
        minute in 0_u8..=59,
        meridiem in proptest::prop_oneof![proptest::prelude::Just(Meridiem::Am), proptest::prelude::Just(Meridiem::Pm)],
        agent in "[A-Z][a-z]{1,8}( [A-Z][a-z]{1,8}){0,2}",
        sentence in "[a-z]{0,30}",
        aside in "[a-z]{0,20}",
        picks in proptest::collection::vec(0_usize..=3, 1..=3),
        typed in proptest::collection::vec(proptest::bool::ANY, 1..=3),
    ) {
        let mut listed: Vec<String> = options.into_iter().collect();
        listed.sort();
        let count = picks.len().min(typed.len());
        let picked = (0..count)
            .map(|index| {
                if typed[index] {
                    Picked::TypedNoOption(aside.clone())
                } else {
                    Picked::Option(listed[picks[index] % listed.len()].clone())
                }
            })
            .collect();
        round_trip(&Decision {
            card: Card::Card {
                title,
                timestamp: Timestamp {
                    year,
                    month,
                    day,
                    time: TimeOfDay {
                        hour,
                        minute,
                        meridiem,
                    },
                },
            },
            asked: Asked::Question {
                text: question,
                options: listed,
            },
            picked,
            meaning: Meaning::Operationalization {
                agent,
                text: sentence,
            },
        });
    }
}

//! A run file is read into a checked configuration, or refused.

use sha2::Digest as _;
use zetesis_bench::config::{
    CommandProblem, Configuration, DEFAULT_CAPTURE_BYTES, Error, Reads, System, ValueProblem,
};

use crate::support::table::assert_rows;

const CLINGO: &str = r#"
[[system]]
name = "clingo"
command = ["clingo", "{program}", "--models=0", "--outf=2"]
reads = "clingo-json"
version = ["clingo", "--version"]
expect_version = "5.8.3"
"#;

fn parse(text: &str) -> Result<Configuration, Error> {
    Configuration::parse(text.as_bytes())
}

fn with_head(head: &str) -> String {
    format!("{head}\n{CLINGO}")
}

fn refusal(text: &str) -> Error {
    parse(text).expect_err("the file is refused")
}

/// A file of one system `s` whose `command` and further keys are as given.
fn system_file(command: &str, keys: &str) -> String {
    format!(
        "batch = \"b\"\nrounds = 1\n[[system]]\nname = \"s\"\n\
         command = {command}\nreads = \"none\"\n{keys}"
    )
}

/// A refusal with the causes of the libraries it reports dropped, so that
/// a table can state it.
#[derive(Debug, PartialEq)]
enum Refused {
    Utf8,
    Toml,
    Value(ValueProblem),
    System(String, CommandProblem),
}

/// How `text` is refused, or `None` when it is read.
fn refused(text: &[u8]) -> Option<Refused> {
    Some(match Configuration::parse(text).err()? {
        Error::Utf8(_) => Refused::Utf8,
        Error::Toml(_) => Refused::Toml,
        Error::Value(problem) => Refused::Value(problem),
        Error::System { system, problem } => Refused::System(system, problem),
    })
}

#[test]
fn each_faulty_run_file_is_refused_as_tabled() {
    let value = |problem| Some(Refused::Value(problem));
    let command = |problem| Some(Refused::System("s".into(), problem));
    let program = "[\"s\", \"{program}\"]";
    let rows: [(&str, Vec<u8>, Option<Refused>); 19] = [
        ("not UTF-8", vec![0xff, 0xfe], Some(Refused::Utf8)),
        (
            "an unknown key",
            with_head("batch = \"b\"\nrounds = 1\nrepeat = 2").into(),
            Some(Refused::Toml),
        ),
        (
            "no systems",
            b"batch = \"b\"\nrounds = 1".to_vec(),
            Some(Refused::Toml),
        ),
        (
            "an unknown system key",
            system_file(program, "flags = 1\n").into(),
            Some(Refused::Toml),
        ),
        (
            "an unknown reader",
            system_file(program, "")
                .replace("\"none\"", "\"text\"")
                .into(),
            Some(Refused::Toml),
        ),
        (
            "zero rounds",
            with_head("batch = \"b\"\nrounds = 0").into(),
            value(ValueProblem::Zero("rounds")),
        ),
        (
            "a zero capture allowance",
            with_head("batch = \"b\"\nrounds = 1\ncapture_bytes = 0").into(),
            value(ValueProblem::Zero("capture_bytes")),
        ),
        (
            "a claim, in this version",
            with_head("batch = \"b\"\nrounds = 3\nclaim = true").into(),
            value(ValueProblem::ClaimUnsupported),
        ),
        (
            "an empty list of systems",
            b"batch = \"b\"\nrounds = 1\nsystem = []".to_vec(),
            value(ValueProblem::NoSystem),
        ),
        (
            "a repeated system name",
            format!("batch = \"b\"\nrounds = 1\n{CLINGO}{CLINGO}").into(),
            value(ValueProblem::RepeatedSystem("clingo".into())),
        ),
        (
            "an empty system name",
            system_file(program, "").replace("\"s\"\n", "\"\"\n").into(),
            value(ValueProblem::EmptyName),
        ),
        (
            "a reference that names no system",
            with_head("batch = \"b\"\nrounds = 1\nreference = \"gringo\"").into(),
            value(ValueProblem::UnknownReference("gringo".into())),
        ),
        (
            "an empty command",
            system_file("[]", "").into(),
            command(CommandProblem::Empty),
        ),
        (
            "a command without the program",
            system_file("[\"s\", \"x.lp\"]", "").into(),
            command(CommandProblem::ProgramPlaceholder(0)),
        ),
        (
            "a command naming the program twice",
            system_file("[\"s\", \"{program}\", \"{program}\"]", "").into(),
            command(CommandProblem::ProgramPlaceholder(2)),
        ),
        (
            "one argument holding the program twice",
            system_file("[\"s\", \"{program}{program}\"]", "").into(),
            command(CommandProblem::ProgramPlaceholder(2)),
        ),
        (
            "the program in the executable",
            system_file("[\"{program}\", \"x\"]", "").into(),
            command(CommandProblem::ProgramInExecutable),
        ),
        (
            "a version command with the program",
            system_file(program, &format!("version = {program}\n")).into(),
            command(CommandProblem::VersionCommand),
        ),
        (
            "an empty version command",
            system_file(program, "version = []\n").into(),
            command(CommandProblem::VersionCommand),
        ),
    ];
    assert_rows(rows.map(|(row, text, expected)| (row, refused(&text), expected)));
}

#[test]
fn a_minimal_file_names_its_batch() {
    let configuration = parse(&with_head("batch = \"panel\"\nrounds = 3")).unwrap();
    assert_eq!(configuration.batch(), "panel");
}

#[test]
fn a_minimal_file_keeps_its_rounds() {
    let configuration = parse(&with_head("batch = \"panel\"\nrounds = 3")).unwrap();
    assert_eq!(configuration.rounds().get(), 3);
}

#[test]
fn warmups_default_to_none() {
    let configuration = parse(&with_head("batch = \"b\"\nrounds = 1")).unwrap();
    assert_eq!(configuration.warmups(), 0);
}

#[test]
fn the_capture_allowance_defaults_to_its_stated_value() {
    let configuration = parse(&with_head("batch = \"b\"\nrounds = 1")).unwrap();
    assert_eq!(configuration.capture_bytes(), DEFAULT_CAPTURE_BYTES);
}

#[test]
fn a_stated_capture_allowance_is_kept() {
    let text = with_head("batch = \"b\"\nrounds = 1\ncapture_bytes = 4096");
    assert_eq!(parse(&text).unwrap().capture_bytes(), 4096);
}

#[test]
fn an_exploratory_claim_flag_is_accepted() {
    let text = with_head("batch = \"b\"\nrounds = 3\nclaim = false");
    assert!(parse(&text).is_ok());
}

#[test]
fn the_program_replaces_its_placeholder_inside_an_argument() {
    let text = "batch = \"b\"\nrounds = 1\n[[system]]\nname = \"s\"\n\
                command = [\"s\", \"--file={program}\", \"-q\"]\nreads = \"none\"\n";
    let configuration = parse(text).unwrap();
    let command = configuration.systems()[0].command();
    assert_eq!(
        command.arguments("corpus/a.lp"),
        ["--file=corpus/a.lp", "-q"].map(std::ffi::OsString::from)
    );
}

#[test]
fn the_executable_is_the_first_word() {
    let configuration = parse(&with_head("batch = \"b\"\nrounds = 1")).unwrap();
    assert_eq!(configuration.systems()[0].command().executable(), "clingo");
}

#[test]
fn a_reference_names_a_system() {
    let configuration = parse(&with_head(
        "batch = \"b\"\nrounds = 1\nreference = \"clingo\"",
    ))
    .unwrap();
    assert_eq!(configuration.reference().map(System::name), Some("clingo"));
}

#[test]
fn an_expected_version_without_a_command_asks_the_executable() {
    let text = "batch = \"b\"\nrounds = 1\n[[system]]\nname = \"z\"\n\
                command = [\"zetesis\", \"{program}\"]\nreads = \"zetesis-json\"\n\
                expect_version = \"0.9.0\"\n";
    let configuration = parse(text).unwrap();
    let version = configuration.systems()[0].version().unwrap();
    assert_eq!(version.command(), ["zetesis", "--version"]);
}

#[test]
fn a_system_without_a_version_check_has_none() {
    let text = "batch = \"b\"\nrounds = 1\n[[system]]\nname = \"z\"\n\
                command = [\"z\", \"{program}\"]\nreads = \"none\"\n";
    assert!(parse(text).unwrap().systems()[0].version().is_none());
}

#[test]
fn the_file_keeps_its_bytes() {
    let text = with_head("batch = \"b\"\nrounds = 1");
    assert_eq!(parse(&text).unwrap().file().text(), text);
}

#[test]
fn the_file_keeps_its_digest() {
    let text = with_head("batch = \"b\"\nrounds = 1");
    let digest = format!("{:x}", sha2::Sha256::digest(text.as_bytes()));
    assert_eq!(parse(&text).unwrap().file().sha256(), digest);
}

#[test]
fn each_reader_is_spelled_as_the_file_spells_it() {
    assert_rows(
        [
            ("zetesis", Reads::ZetesisJson, "zetesis-json"),
            ("clingo", Reads::ClingoJson, "clingo-json"),
            ("none", Reads::None, "none"),
        ]
        .map(|(row, reads, spelling)| (row, reads.to_string(), spelling.to_owned())),
    );
}

#[test]
fn a_claim_refusal_names_the_missing_build_record() {
    assert!(
        Error::Value(ValueProblem::ClaimUnsupported)
            .to_string()
            .contains("build record")
    );
}

#[test]
fn a_command_refusal_names_its_system() {
    let error = refusal(&system_file("[\"s\", \"x.lp\"]", ""));
    assert!(error.to_string().starts_with("system s: "), "{error}");
}

fn system_error(problem: CommandProblem) -> Error {
    Error::System {
        system: "s".into(),
        problem,
    }
}

// A refusal of the file's reading keeps the libraries' cause; a refusal
// of its values is the bench's own and has none.
#[test]
fn refusals_keep_their_causes_as_tabled() {
    use std::error::Error as _;
    let rows = [
        ("TOML", refusal("batch = 1"), true),
        ("UTF-8", Configuration::parse(&[0xff]).unwrap_err(), true),
        ("a value", Error::Value(ValueProblem::NoSystem), false),
        ("a command", system_error(CommandProblem::Empty), false),
    ];
    assert_rows(rows.map(|(row, error, expected)| (row, error.source().is_some(), expected)));
}

#[test]
fn each_refusal_has_its_own_message() {
    let refusals = [
        refusal("batch = 1"),
        Configuration::parse(&[0xff]).unwrap_err(),
        Error::Value(ValueProblem::ClaimUnsupported),
        Error::Value(ValueProblem::Zero("rounds")),
        Error::Value(ValueProblem::NoSystem),
        Error::Value(ValueProblem::EmptyName),
        Error::Value(ValueProblem::RepeatedSystem("s".into())),
        Error::Value(ValueProblem::UnknownReference("s".into())),
        system_error(CommandProblem::Empty),
        system_error(CommandProblem::ProgramInExecutable),
        system_error(CommandProblem::ProgramPlaceholder(0)),
        system_error(CommandProblem::VersionCommand),
    ];
    let messages: std::collections::BTreeSet<String> =
        refusals.iter().map(ToString::to_string).collect();
    assert_eq!(messages.len(), refusals.len());
}

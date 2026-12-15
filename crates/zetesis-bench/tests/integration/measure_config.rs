//! A run file is read into a checked configuration, or refused.

use sha2::Digest as _;
use zetesis_bench::config::{
    CommandProblem, Configuration, DEFAULT_CAPTURE_BYTES, Error, Reads, System, ValueProblem,
};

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
fn a_zero_capture_allowance_is_refused() {
    let text = with_head("batch = \"b\"\nrounds = 1\ncapture_bytes = 0");
    assert!(matches!(
        refusal(&text),
        Error::Value(ValueProblem::Zero("capture_bytes"))
    ));
}

#[test]
fn zero_rounds_are_refused() {
    let text = with_head("batch = \"b\"\nrounds = 0");
    assert!(matches!(
        refusal(&text),
        Error::Value(ValueProblem::Zero("rounds"))
    ));
}

#[test]
fn an_unknown_key_is_refused() {
    let text = with_head("batch = \"b\"\nrounds = 1\nrepeat = 2");
    assert!(matches!(refusal(&text), Error::Toml(_)));
}

#[test]
fn an_unknown_system_key_is_refused() {
    let text = "batch = \"b\"\nrounds = 1\n[[system]]\nname = \"s\"\n\
                command = [\"s\", \"{program}\"]\nreads = \"none\"\nflags = 1\n";
    assert!(matches!(refusal(text), Error::Toml(_)));
}

#[test]
fn an_unknown_reader_is_refused() {
    let text = "batch = \"b\"\nrounds = 1\n[[system]]\nname = \"s\"\n\
                command = [\"s\", \"{program}\"]\nreads = \"text\"\n";
    assert!(matches!(refusal(text), Error::Toml(_)));
}

#[test]
fn a_file_that_is_not_utf8_is_refused() {
    assert!(matches!(
        Configuration::parse(&[0xff, 0xfe]),
        Err(Error::Utf8(_))
    ));
}

#[test]
fn a_claim_run_is_refused_in_this_version() {
    let text = with_head("batch = \"b\"\nrounds = 3\nclaim = true");
    assert!(matches!(
        refusal(&text),
        Error::Value(ValueProblem::ClaimUnsupported)
    ));
}

#[test]
fn an_exploratory_claim_flag_is_accepted() {
    let text = with_head("batch = \"b\"\nrounds = 3\nclaim = false");
    assert!(parse(&text).is_ok());
}

#[test]
fn a_file_without_a_system_is_refused() {
    assert!(matches!(
        refusal("batch = \"b\"\nrounds = 1\nsystem = []"),
        Error::Value(ValueProblem::NoSystem)
    ));
}

#[test]
fn a_file_that_omits_the_systems_is_refused() {
    assert!(matches!(
        refusal("batch = \"b\"\nrounds = 1"),
        Error::Toml(_)
    ));
}

#[test]
fn a_repeated_system_name_is_refused() {
    let text = format!("batch = \"b\"\nrounds = 1\n{CLINGO}{CLINGO}");
    assert!(
        matches!(refusal(&text), Error::Value(ValueProblem::RepeatedSystem(name)) if name == "clingo")
    );
}

#[test]
fn an_empty_system_name_is_refused() {
    let text = "batch = \"b\"\nrounds = 1\n[[system]]\nname = \"\"\n\
                command = [\"s\", \"{program}\"]\nreads = \"none\"\n";
    assert!(matches!(
        refusal(text),
        Error::Value(ValueProblem::EmptyName)
    ));
}

#[test]
fn an_empty_command_is_refused() {
    let text = "batch = \"b\"\nrounds = 1\n[[system]]\nname = \"s\"\n\
                command = []\nreads = \"none\"\n";
    assert!(matches!(
        refusal(text),
        Error::System { system, problem: CommandProblem::Empty } if system == "s"
    ));
}

fn placeholder_refusal(command: &str) -> Error {
    let text = format!(
        "batch = \"b\"\nrounds = 1\n[[system]]\nname = \"s\"\n\
         command = {command}\nreads = \"none\"\n"
    );
    refusal(&text)
}

#[test]
fn a_command_without_the_program_is_refused() {
    assert!(matches!(
        placeholder_refusal("[\"s\", \"x.lp\"]"),
        Error::System {
            problem: CommandProblem::ProgramPlaceholder(0),
            ..
        }
    ));
}

#[test]
fn a_command_naming_the_program_twice_is_refused() {
    assert!(matches!(
        placeholder_refusal("[\"s\", \"{program}\", \"{program}\"]"),
        Error::System {
            problem: CommandProblem::ProgramPlaceholder(2),
            ..
        }
    ));
}

#[test]
fn one_argument_holding_the_program_twice_is_refused() {
    assert!(matches!(
        placeholder_refusal("[\"s\", \"{program}{program}\"]"),
        Error::System {
            problem: CommandProblem::ProgramPlaceholder(2),
            ..
        }
    ));
}

#[test]
fn the_program_in_the_executable_is_refused() {
    assert!(matches!(
        placeholder_refusal("[\"{program}\", \"x\"]"),
        Error::System {
            problem: CommandProblem::ProgramInExecutable,
            ..
        }
    ));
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
fn a_reference_that_names_no_system_is_refused() {
    let text = with_head("batch = \"b\"\nrounds = 1\nreference = \"gringo\"");
    assert!(
        matches!(refusal(&text), Error::Value(ValueProblem::UnknownReference(name)) if name == "gringo")
    );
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
fn a_version_command_with_the_program_is_refused() {
    let text = "batch = \"b\"\nrounds = 1\n[[system]]\nname = \"z\"\n\
                command = [\"z\", \"{program}\"]\nreads = \"none\"\n\
                version = [\"z\", \"{program}\"]\n";
    assert!(matches!(
        refusal(text),
        Error::System { system, problem: CommandProblem::VersionCommand } if system == "z"
    ));
}

#[test]
fn an_empty_version_command_is_refused() {
    let text = "batch = \"b\"\nrounds = 1\n[[system]]\nname = \"z\"\n\
                command = [\"z\", \"{program}\"]\nreads = \"none\"\nversion = []\n";
    assert!(matches!(
        refusal(text),
        Error::System { system, problem: CommandProblem::VersionCommand } if system == "z"
    ));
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
    for (reads, spelling) in [
        (Reads::ZetesisJson, "zetesis-json"),
        (Reads::ClingoJson, "clingo-json"),
        (Reads::None, "none"),
    ] {
        assert_eq!(reads.to_string(), spelling);
    }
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
    let error = placeholder_refusal("[\"s\", \"x.lp\"]");
    assert!(error.to_string().starts_with("system s: "), "{error}");
}

fn system_error(problem: CommandProblem) -> Error {
    Error::System {
        system: "s".into(),
        problem,
    }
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

#[test]
fn a_reading_refusal_keeps_its_cause() {
    use std::error::Error as _;
    assert!(refusal("batch = 1").source().is_some());
    assert!(
        Configuration::parse(&[0xff])
            .unwrap_err()
            .source()
            .is_some()
    );
}

#[test]
fn a_value_refusal_has_no_cause() {
    use std::error::Error as _;
    assert!(Error::Value(ValueProblem::NoSystem).source().is_none());
}

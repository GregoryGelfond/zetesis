//! Task-scoped CLI parsing. All solving arguments reuse the legacy typed options.

use std::ffi::OsString;
use std::num::NonZeroUsize;

use clap::{Arg, ArgAction, ArgMatches, Command, CommandFactory, FromArgMatches, Subcommand};

use crate::testing::TestCommand;
use crate::{Options, StatisticsView};

#[cfg(test)]
mod tests;

pub(crate) const VERSION_INFORMATION: &str = concat!(
    env!("CARGO_PKG_VERSION"),
    " | Copyright (c) 2026 Gregory Gelfond | MIT License"
);

/// One parsed user task. Parsing does not load a source or initialize a device.
#[derive(Debug)]
pub enum Invocation {
    /// Solve the supplied source roots using the library's typed settings.
    Solve(Box<Options>),
    /// List available execution devices.
    Devices,
    /// Run a selected conformance check.
    Test(Box<TestCommand>),
}

impl Invocation {
    /// Parse commands and the retained file-first/option-first solving syntax.
    ///
    /// Bare invocation displays help. An explicit `solve` requires a file or
    /// `-` for standard input; legacy solving keeps its standard-input default.
    /// `bench` stays a reserved word, never a file-first source, and is refused
    /// with a pointer to the separate `zetesis-bench` tool.
    /// Help and version requests return clap's successful display errors, before
    /// any command can perform I/O other than rendering that text.
    ///
    /// # Errors
    /// Returns argument diagnostics, or `DisplayHelp`/`DisplayVersion` for a
    /// requested informational view. The caller owns writing these diagnostics.
    pub fn try_parse_from<I, T>(arguments: I) -> Result<Self, clap::Error>
    where
        I: IntoIterator<Item = T>,
        T: Into<OsString>,
    {
        let mut arguments: Vec<OsString> = arguments.into_iter().map(Into::into).collect();
        if arguments.is_empty() {
            arguments.push("zetesis".into());
        }
        if arguments.len() == 1 {
            arguments.push("--help".into());
        }
        let first = arguments[1].to_str();
        // Reserved rather than read as a file-first source: it names the tool.
        if first == Some("bench") {
            return Err(bench());
        }
        let legacy = !matches!(
            first,
            Some(
                "solve"
                    | "test"
                    | "devices"
                    | "help"
                    | "version"
                    | "-h"
                    | "--help"
                    | "--help-all"
                    | "-V"
                    | "--version"
            )
        );
        if legacy || first == Some("--help-all") {
            arguments.insert(1, "solve".into());
        }
        let matches = command(legacy).try_get_matches_from(arguments)?;
        match matches.subcommand() {
            Some(("solve", matches)) => solve(matches, legacy),
            Some(("devices", _)) => Ok(Self::Devices),
            Some(("test", matches)) => {
                TestCommand::from_arg_matches(matches).map(|command| Self::Test(Box::new(command)))
            }
            Some(("help", matches)) => Err(help(matches)),
            // Use clap's informational formatter, not a raw error message.
            // This fixed flag exits parsing before subcommand dispatch.
            Some(("version", _)) => Self::try_parse_from(["zetesis", "--version"]),
            _ => Err(command(legacy).error(
                clap::error::ErrorKind::MissingSubcommand,
                "choose solve, test, devices, help or version",
            )),
        }
    }
}

fn command(legacy: bool) -> Command {
    Command::new("zetesis")
        .version(VERSION_INFORMATION)
        .propagate_version(true)
        .about("An answer-set solver")
        .subcommand_required(true)
        .disable_help_subcommand(true)
        .subcommand(solve_command(legacy))
        .subcommand(
            TestCommand::augment_subcommands(
                Command::new("test")
                    .subcommand_required(true)
                    .arg_required_else_help(true),
            )
            .about("Check example programs or an execution device"),
        )
        .subcommand(Command::new("devices").about("List available execution devices"))
        .subcommand(
            Command::new("help")
                .about("Show help for a command")
                .arg(Arg::new("topic").value_name("COMMAND").num_args(0..))
                .arg(
                    Arg::new("advanced")
                        .long("advanced")
                        .action(ArgAction::SetTrue)
                        .help("Show every solve control and its resource contract"),
                ),
        )
        .subcommand(Command::new("version").about("Show the program version"))
        .after_help(
            "Start with: zetesis solve program.lp\nUse 'zetesis help solve' for solving options.",
        )
}

fn solve_command(legacy: bool) -> Command {
    let options = Options::command();
    Command::new("solve")
        .about("Find answer sets; use - explicitly for standard input")
        .disable_help_flag(true)
        .args(options.get_arguments().cloned().map(solve_argument))
        .mut_arg("input", |argument| {
            if legacy {
                argument.index(1)
            } else {
                argument.index(1).default_value(None::<&str>).required(true)
            }
        })
        .mut_arg("additional_inputs", |argument| argument.index(2))
        .arg(
            Arg::new("answers")
                .long("answers")
                .value_name("N")
                .value_parser(clap::value_parser!(NonZeroUsize))
                .conflicts_with_all(["all", "models", "count"])
                .help_heading("Answers")
                .help("Display at most N answer sets [default: 1]")
                .long_help("Display at most N answer sets (default: 1). Without objectives, stop after this many answers. Optimization still seeks a proved optimum, then displays up to N tied optima; an interrupted run may report unproved incumbents."),
        )
        .arg(
            Arg::new("all")
                .long("all")
                .action(ArgAction::SetTrue)
                .conflicts_with_all(["answers", "models", "count"])
                .help_heading("Answers")
                .help("Enumerate all answer sets, or all tied optima when optimizing"),
        )
        .after_help("Examples:\n  zetesis solve program.lp --all\n  zetesis solve - --answers 3\n  zetesis help solve --advanced\n\nResource limits and interruption leave enumeration incomplete; they do not prove unsatisfiability.")
}

fn solve_argument(argument: Arg) -> Arg {
    let name = argument.get_id().as_str();
    match name {
        "models" => argument.hide(true),
        "backend" => argument
            .value_name("BACKEND")
            .help("Choose the execution backend: cpu (the default) or gpu")
            .help_heading("Execution"),
        "workers" => argument
            .visible_alias(None::<&str>)
            .long("threads")
            .alias("workers")
            .hide_short_help(false)
            .help_heading("Execution"),
        "grounder" => argument.help_heading("Execution"),
        "memory" => argument
            .visible_alias(None::<&str>)
            .long("memory")
            .alias("memory-budget")
            .help_heading("Limits"),
        "time_limit" => argument.help_heading("Limits"),
        "stats" | "json" | "count" | "color" => argument.help_heading("Output"),
        "input" | "additional_inputs" | "constants" => argument,
        "help" | "help-all" => argument.help_heading("Help"),
        _ => argument.help_heading("Advanced controls"),
    }
}

fn solve(matches: &ArgMatches, legacy: bool) -> Result<Invocation, clap::Error> {
    let mut options = Options::from_arg_matches(matches)?;
    if let Some(answers) = matches.get_one::<NonZeroUsize>("answers") {
        options.models = answers.get();
    } else if matches.get_flag("all") {
        options.models = 0;
    }
    if !legacy && !options.json {
        options.statistics_view = StatisticsView::Human;
    }
    // The complete set, under the configured limits, before any input is read.
    if let Err(error) = options.constant_bindings() {
        return Err(clap::Error::raw(
            clap::error::ErrorKind::ValueValidation,
            format!("{error}\n"),
        ));
    }
    Ok(Invocation::Solve(Box::new(options)))
}

/// The refusal of the retired `bench` command, in place of clap's generic
/// unrecognized-subcommand message.
fn bench() -> clap::Error {
    command(false).error(
        clap::error::ErrorKind::InvalidSubcommand,
        "`bench` is not a zetesis command; benchmarking is the separate `zetesis-bench` tool \
         (see INSTALL.md). To solve a file named `bench`, run `zetesis solve bench`.",
    )
}

fn help(matches: &ArgMatches) -> clap::Error {
    let mut arguments = vec![OsString::from("zetesis")];
    if let Some(topics) = matches.get_many::<String>("topic") {
        if topics.clone().next().is_some_and(|topic| topic == "bench") {
            return bench();
        }
        arguments.extend(topics.map(OsString::from));
    }
    arguments.push(
        if matches.get_flag("advanced") {
            "--help-all"
        } else {
            "--help"
        }
        .into(),
    );
    match command(false).try_get_matches_from(arguments) {
        Err(error) => error,
        Ok(_) => clap::Error::raw(
            clap::error::ErrorKind::DisplayHelp,
            command(false).render_help(),
        ),
    }
}

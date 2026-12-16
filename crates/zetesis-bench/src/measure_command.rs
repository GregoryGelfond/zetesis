//! `zetesis-bench measure FILE`: the command line's view of [`measure`].
//!
//! The run file is the whole run: no option changes what is measured. The
//! batch is read under the current directory, which must be the repository
//! root, and a bare executable name is looked up on `PATH`.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use clap::Args;
use zetesis_corpus::test::report::Destination;
use zetesis_validation::files;

use crate::config::{Configuration, RUN_FILE_BYTES};
use crate::host::{self, Host};
use crate::measure::{self, Environment, measure};
use crate::report::Report;
use crate::{Completion, Error, ViewOptions, summary};

/// Measure the systems of a run file on its batch.
#[derive(Clone, Debug, Args)]
pub struct MeasureOptions {
    /// The run file, a TOML document that names the batch, the rounds and
    /// the systems.
    pub file: PathBuf,
    /// Write the JSON report to this new file; an existing file is never
    /// replaced.
    #[arg(long)]
    pub report: Option<PathBuf>,
    /// View policy.
    #[command(flatten)]
    pub view: ViewOptions,
}

/// Run `options` and write its view to `output`: the JSON report with
/// `--json`, the terminal summary otherwise.
pub(crate) fn execute(
    options: &MeasureOptions,
    output: &mut impl io::Write,
    cancelled: &AtomicBool,
) -> Result<Completion, Error> {
    let configuration = configuration(&options.file)?;
    let destination = options.report.as_deref().map(destination).transpose()?;
    let environment = environment(cancelled)?;
    let report = measure(&configuration, environment, cancelled).map_err(Error::Measure)?;
    publish(&report, destination.as_ref(), &options.view, output)?;
    Ok(if report.passes() {
        Completion::Passed
    } else {
        Completion::NonPass
    })
}

/// Write the report to its new file, when there is one, then its view to
/// `output`: the JSON report with `--json`, the terminal summary otherwise.
fn publish(
    report: &Report,
    destination: Option<&Destination>,
    view: &ViewOptions,
    output: &mut impl io::Write,
) -> Result<(), Error> {
    // The JSON document is built only for the view or the file that holds it.
    if view.json || destination.is_some() {
        let document = report.to_json().map_err(Error::Json)?;
        if let Some(destination) = destination {
            destination
                .publish(&document)
                .map_err(|error| at(destination.path(), &error))?;
        }
        if view.json {
            return write_json(&document, output);
        }
    }
    write_summary(report, destination, output).map_err(Error::Io)
}

/// The terminal summary, and the report's path when one was written.
fn write_summary(
    report: &Report,
    destination: Option<&Destination>,
    output: &mut impl io::Write,
) -> io::Result<()> {
    summary::write(report, output)?;
    match destination {
        Some(destination) => writeln!(output, "\nreport: {}", destination.path().display()),
        None => Ok(()),
    }
}

/// The run file at `path`, a regular file of at most [`RUN_FILE_BYTES`]
/// bytes, read and checked.
fn configuration(path: &Path) -> Result<Configuration, Error> {
    let bytes = files::read(path, RUN_FILE_BYTES).map_err(|error| match error {
        files::Error::Io(error) => at(path, &error),
        files::Error::Refused(refusal) => Error::RunFile(refusal),
    })?;
    Configuration::parse(&bytes).map_err(Error::Configuration)
}

/// The report's new file, checked before the run.
fn destination(path: &Path) -> Result<Destination, Error> {
    Destination::check(path).map_err(|error| at(path, &error))
}

/// The command line's environment: the current directory as the repository
/// root, `PATH`, this executable and this host.
fn environment(cancelled: &AtomicBool) -> Result<Environment, Error> {
    Ok(Environment {
        root: std::env::current_dir().map_err(Error::Io)?,
        search_path: std::env::var_os("PATH"),
        tool: measure::tool().map_err(Error::Measure)?,
        host: Host::read(cancelled).map_err(host_error)?,
    })
}

/// A failed reading of the host: cancelled, it ends the command as a run
/// cancelled before its first process does.
fn host_error(error: host::Error) -> Error {
    match error {
        host::Error::Cancelled => Error::Measure(measure::Error::Cancelled),
        error @ host::Error::Unreaped { .. } => Error::Host(error),
    }
}

fn write_json(document: &serde_json::Value, output: &mut impl io::Write) -> Result<(), Error> {
    serde_json::to_writer_pretty(&mut *output, document).map_err(Error::Json)?;
    writeln!(output).map_err(Error::Io)
}

/// `error`, with the path it concerns.
fn at(path: &Path, error: &io::Error) -> Error {
    Error::Io(io::Error::new(
        error.kind(),
        format!("{}: {error}", path.display()),
    ))
}

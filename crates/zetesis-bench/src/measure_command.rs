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

use crate::config::Configuration;
use crate::host::Host;
use crate::measure::{self, Environment, measure};
use crate::report::RunStatus;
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
    let bytes = std::fs::read(&options.file).map_err(|error| at(&options.file, &error))?;
    let configuration = Configuration::parse(&bytes).map_err(Error::Configuration)?;
    let destination = options
        .report
        .as_deref()
        .map(|path| Destination::check(path).map_err(|error| at(path, &error)))
        .transpose()?;
    let environment = Environment {
        root: std::env::current_dir().map_err(Error::Io)?,
        search_path: std::env::var_os("PATH"),
        tool: measure::tool().map_err(Error::Io)?,
        host: Host::read(),
    };
    let report = measure(&configuration, environment, cancelled).map_err(Error::Measure)?;
    let document = report.to_json().map_err(Error::Json)?;
    if let Some(destination) = &destination {
        destination
            .publish(&document)
            .map_err(|error| at(destination.path(), &error))?;
    }
    if options.view.json {
        serde_json::to_writer_pretty(&mut *output, &document).map_err(Error::Json)?;
        writeln!(output).map_err(Error::Io)?;
    } else {
        summary::write(&report, output).map_err(Error::Io)?;
        if let Some(destination) = &destination {
            writeln!(output, "\nreport: {}", destination.path().display()).map_err(Error::Io)?;
        }
    }
    Ok(match report.status() {
        RunStatus::Complete => Completion::Passed,
        RunStatus::Cancelled | RunStatus::ChildNotReaped { .. } => Completion::NonPass,
    })
}

/// `error`, with the path it concerns.
fn at(path: &Path, error: &io::Error) -> Error {
    Error::Io(io::Error::new(
        error.kind(),
        format!("{}: {error}", path.display()),
    ))
}

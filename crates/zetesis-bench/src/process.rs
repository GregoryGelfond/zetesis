//! Process adapter: arguments, terminal evidence, interrupts and exit status.

use crate::{Cli, Completion};
use clap::Parser;
use std::fmt;
use std::io::{self, BufWriter, IsTerminal, Write};
use std::process::ExitCode;
use std::sync::{Arc, atomic::AtomicBool};
use zetesis_presentation::{ColorMode, Layout, Role, Streams, color_disabled, terminal_width};

// Fixed staging for redirected output; terminal bytes bypass it.
const OUTPUT_BUFFER_BYTES: usize = 8 * 1024;

/// Run the command named by the process arguments.
///
/// Exit 0 means the command completed and, for a campaign, every position
/// passed; 1 means a completed campaign retained non-passing positions, or a
/// run was cancelled before its first process; 2 is a usage, measurement,
/// publication or output error. SIGINT and SIGTERM cancel
/// a run, which then publishes its cancelled positions. Standard
/// output is flushed before returning; a flush failure is an output error.
#[must_use]
pub fn entry() -> ExitCode {
    let command = match parsed() {
        Ok(command) => command,
        Err(status) => return status,
    };
    let output = io::stdout().lock();
    let output_terminal = output.is_terminal();
    let mut diagnostics = io::stderr().lock();
    let no_color = std::env::var_os("NO_COLOR");
    let term = std::env::var_os("TERM");
    let streams = Streams::resolve(
        command.color().human(command.json()),
        output_terminal,
        diagnostics.is_terminal(),
        color_disabled(no_color.as_deref(), term.as_deref()),
    );
    let columns = std::env::var("COLUMNS").ok();
    let layout = Layout::new(terminal_width(columns.as_deref()), streams.output);
    let mut output = BufWriter::with_capacity(output_buffer_bytes(output_terminal), output);
    let cancelled = Arc::new(AtomicBool::new(false));
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    let _interrupts = match interrupts(&command, &cancelled) {
        Ok(interrupts) => interrupts,
        Err(error) => {
            let _ = report(&mut diagnostics, streams.diagnostics, &error);
            return ExitCode::from(2);
        }
    };
    let result = crate::execute_with_cancellation(
        &command,
        layout,
        &mut output,
        &mut diagnostics,
        &cancelled,
    );
    if let Err(error) = &result {
        let _ = report(&mut diagnostics, streams.diagnostics, error);
    }
    let flushed = output.flush();
    // Do not retry a failed buffered write invisibly from BufWriter::drop.
    let _ = output.into_parts();
    match flushed {
        Ok(()) => exit_status(&result),
        Err(error) => {
            let _ = report(
                &mut diagnostics,
                streams.diagnostics,
                &format_args!("output flush: {error}"),
            );
            ExitCode::from(2)
        }
    }
}

/// The output's buffer: none on a terminal, which shows each line as it is
/// written, and [`OUTPUT_BUFFER_BYTES`] elsewhere.
const fn output_buffer_bytes(terminal: bool) -> usize {
    if terminal { 0 } else { OUTPUT_BUFFER_BYTES }
}

/// The command line, or the exit status of a parse that ends the process:
/// a request for help or the version succeeds, a refused command line exits
/// 2, and so does a failure to print either.
fn parsed() -> Result<crate::Command, ExitCode> {
    let error = match Cli::try_parse() {
        Ok(cli) => return Ok(cli.command),
        Err(error) => error,
    };
    let status = if error.use_stderr() {
        ExitCode::from(2)
    } else {
        ExitCode::SUCCESS
    };
    Err(if error.print().is_ok() {
        status
    } else {
        ExitCode::from(2)
    })
}

/// The interrupt handlers of a command that honours cancellation; `None`
/// for any other command.
#[cfg(any(target_os = "linux", target_os = "macos"))]
fn interrupts(
    command: &crate::Command,
    cancelled: &Arc<AtomicBool>,
) -> io::Result<Option<zetesis_validation::process::interrupts::Interrupts>> {
    if matches!(command, crate::Command::Run(_) | crate::Command::Measure(_)) {
        zetesis_validation::process::interrupts::Interrupts::install(cancelled).map(Some)
    } else {
        Ok(None)
    }
}

/// The exit status of a command's result: 0 when it passed; 1 when it did
/// not pass, or when a run was cancelled before its first process; 2 for
/// every other error.
fn exit_status(result: &Result<Completion, crate::Error>) -> ExitCode {
    match result {
        Ok(Completion::Passed) => ExitCode::SUCCESS,
        Ok(Completion::NonPass) => ExitCode::FAILURE,
        Err(error) if error.is_cancellation() => ExitCode::FAILURE,
        Err(_) => ExitCode::from(2),
    }
}

fn report(
    diagnostics: &mut impl Write,
    color: ColorMode,
    error: &impl fmt::Display,
) -> io::Result<()> {
    color.styled(diagnostics, Role::Label, format_args!("zetesis-bench:"))?;
    writeln!(diagnostics, " {error}")
}

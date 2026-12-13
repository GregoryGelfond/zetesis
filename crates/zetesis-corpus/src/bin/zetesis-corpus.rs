//! The corpus's commands: the registry's, thin views of `corpus_index`, and
//! `test`, a thin view of [`zetesis_corpus::test`].
use clap::{Parser, Subcommand};
use std::io::{self, Write};
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use zetesis_algebra::Cancellation;
use zetesis_corpus::test::{self, view};
use zetesis_validation::corpus_index;
#[cfg(any(target_os = "linux", target_os = "macos"))]
use zetesis_validation::process::interrupts::Interrupts;

#[derive(Parser)]
#[command(
    version,
    about = "Keep the ASP corpus's registry and check the corpus against it"
)]
struct Options {
    #[command(subcommand)]
    command: Action,
}
#[derive(Subcommand)]
enum Action {
    /// Check the corpus without running a solver: the index and the tree
    /// agree, every include and origin is in order, every header contract
    /// parses and every batch names live ids. Writes nothing.
    Check {
        /// Repository root.
        #[arg(default_value = ".")]
        root: PathBuf,
    },
    /// Register a runnable program of corpus/ under a new id, with its origin;
    /// for a domain or shared file, record its origin only.
    Add(Box<AddArgs>),
    /// Run zetesis on every program of a batch and judge each contract.
    /// Exits 0 when every case passed and the outputs were written, 1 when
    /// the run did not pass, 2 when it could not be made or written.
    Test {
        /// The batch, `corpus/batches/BATCH.json`.
        batch: String,
        /// Repository root.
        #[arg(long, default_value = ".")]
        root: PathBuf,
        /// Solver worker threads for each case.
        #[arg(long, default_value_t = NonZeroUsize::MIN)]
        threads: NonZeroUsize,
        /// Write the JSON report to standard output in place of the table.
        #[arg(long)]
        json: bool,
        /// Write the JSON report to this new file.
        #[arg(long)]
        report: Option<PathBuf>,
    },
    /// Retire ids of corpus/index.json, together, and rewrite the index.
    Retire {
        /// The ids to retire; one change that affects several retires them
        /// together.
        #[arg(required = true)]
        ids: Vec<String>,
        /// Why it is retired; kept in the index.
        #[arg(long)]
        reason: String,
        /// Repository root.
        #[arg(long, default_value = ".")]
        root: PathBuf,
    },
}
/// The origin and links of a program `add` registers.
#[derive(clap::Args)]
struct AddArgs {
    /// Repository-relative path of the program, under corpus/instances/ or
    /// corpus/standalone/, or of a file under corpus/domains/ or
    /// corpus/shared/.
    program: String,
    /// How the program came to be.
    #[arg(long, value_enum)]
    kind: Kind,
    /// For a taken program: the source repository or publication.
    #[arg(long)]
    upstream: Option<String>,
    /// For a taken program: the source's revision.
    #[arg(long)]
    revision: Option<String>,
    /// For a taken program: where it is in the source.
    #[arg(long)]
    source_path: Option<String>,
    /// For a taken program: its licence and notice file under corpus/licenses/.
    #[arg(long)]
    license: Option<String>,
    /// For a taken program: SHA-256 of its bytes as taken.
    #[arg(long)]
    taken_sha256: Option<String>,
    /// For a taken program: one edit made since, in plain words; repeat for each.
    #[arg(long = "edit")]
    edits: Vec<String>,
    /// For a generated program: the generator, its parameters and the commit
    /// it ran at.
    #[arg(long)]
    generator: Option<String>,
    /// An earlier path or name of the program; repeat for each.
    #[arg(long = "alias")]
    aliases: Vec<String>,
    /// The id this program replaces; it is retired with a link to the new id.
    #[arg(long, requires = "reason")]
    replaces: Option<String>,
    /// Why the replaced id is retired; kept in the index.
    #[arg(long, requires = "replaces")]
    reason: Option<String>,
    /// Repository root.
    #[arg(long, default_value = ".")]
    root: PathBuf,
}

#[derive(Clone, Copy, clap::ValueEnum)]
enum Kind {
    Authored,
    Taken,
    Generated,
}

impl AddArgs {
    /// The source of a taken program: every option it requires, and its edits.
    fn source(&mut self) -> Result<corpus_index::Source, String> {
        Ok(corpus_index::Source {
            upstream: required(self.upstream.take(), "--upstream")?,
            revision: required(self.revision.take(), "--revision")?,
            path: required(self.source_path.take(), "--source-path")?,
            license: required(self.license.take(), "--license")?,
            taken_sha256: required(self.taken_sha256.take(), "--taken-sha256")?,
            edits: std::mem::take(&mut self.edits),
        })
    }

    fn registration(mut self) -> Result<corpus_index::Registration, String> {
        if !matches!(self.kind, Kind::Taken) && !self.edits.is_empty() {
            return Err("--edit applies to a taken program only".into());
        }
        let origin = match self.kind {
            Kind::Authored => corpus_index::Origin::Authored,
            Kind::Taken => corpus_index::Origin::Taken {
                source: self.source()?,
            },
            Kind::Generated => corpus_index::Origin::Generated {
                generator: required(self.generator, "--generator")?,
            },
        };
        Ok(corpus_index::Registration {
            program: self.program,
            origin,
            aliases: self.aliases,
            replaces: self.replaces.zip(self.reason),
        })
    }
}

/// The value of an option that the program's origin kind requires.
fn required(value: Option<String>, option: &str) -> Result<String, String> {
    value.ok_or_else(|| format!("{option} is required for this --kind"))
}

fn execute(options: Options) -> Result<ExitCode, Box<dyn std::error::Error>> {
    match options.command {
        Action::Check { root } => check(&root),
        Action::Add(arguments) => add(*arguments),
        Action::Retire { ids, reason, root } => retire(&root, &ids, &reason),
        Action::Test {
            batch,
            root,
            threads,
            json,
            report,
        } => run(
            &test::Request {
                root,
                batch,
                threads,
                runner: runner(),
            },
            json,
            report.as_deref(),
        ),
    }
}

/// `zetesis-corpus test`: run the batch and present its report.
fn run(
    request: &test::Request,
    json: bool,
    path: Option<&Path>,
) -> Result<ExitCode, Box<dyn std::error::Error>> {
    // Refuse a report path before any case runs; nothing is created yet.
    let destination = path.map(destination).transpose()?;
    let cancellation = Cancellation::default();
    let interrupted = Arc::new(AtomicBool::new(false));
    // Elsewhere no handler is installed: an interrupt ends the process, and
    // the run reports nothing and does not pass.
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    let _interrupts = Interrupts::install(&interrupted)?;
    let report = watched(request, &interrupted, &cancellation)?;
    let document = view::json(&report);
    // The report is fixed from here. An interrupt that arrives while it is
    // written is not the run's: it ends the command after the step that
    // sees it, with exit 2, never success.
    if let Some(destination) = destination {
        publish(&destination, &document, &interrupted)?;
    }
    present(&report, &document, json)?;
    not_interrupted(&interrupted)?;
    Ok(if report.passed() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}

/// Write the report's document to its destination.
fn publish(
    destination: &test::report::Destination,
    document: &serde_json::Value,
    interrupted: &AtomicBool,
) -> Result<(), Box<dyn std::error::Error>> {
    destination
        .publish(document)
        .map_err(|error| format!("{}: {error}", destination.path().display()))?;
    Ok(not_interrupted(interrupted)?)
}

/// Refuse to end a written report as success once an interrupt arrived.
fn not_interrupted(interrupted: &AtomicBool) -> Result<(), &'static str> {
    if interrupted.load(Ordering::Acquire) {
        Err("interrupted while the report was written")
    } else {
        Ok(())
    }
}

/// The report's destination, refused when its path cannot take one.
fn destination(path: &Path) -> Result<test::report::Destination, String> {
    test::report::Destination::check(path).map_err(|error| format!("{}: {error}", path.display()))
}

/// Run the batch while a watcher turns an interrupt into `cancellation`.
/// The run's interrupt is consumed here, also one that arrived during the
/// watcher's last sleep and reached no case: the run was interrupted and
/// does not pass.
fn watched(
    request: &test::Request,
    interrupted: &Arc<AtomicBool>,
    cancellation: &Cancellation,
) -> Result<test::Report, Box<dyn std::error::Error>> {
    let finished = Arc::new(AtomicBool::new(false));
    let watcher = {
        let (interrupted, finished, cancellation) = (
            Arc::clone(interrupted),
            Arc::clone(&finished),
            cancellation.clone(),
        );
        zetesis_algebra::threads::spawn("interrupt watcher", move || {
            while !finished.load(Ordering::Acquire) {
                if interrupted.load(Ordering::Acquire) {
                    cancellation.cancel();
                    return;
                }
                std::thread::sleep(Duration::from_millis(50));
            }
        })?
    };
    let report = test::run(request, cancellation, |case| {
        let _ = writeln!(io::stderr().lock(), "{}", view::started(case));
    });
    finished.store(true, Ordering::Release);
    let _ = watcher.join();
    let mut report = report?;
    report.cancelled |= interrupted.swap(false, Ordering::AcqRel);
    Ok(report)
}

/// Write the report to standard output: its JSON document or its table.
fn present(report: &test::Report, document: &serde_json::Value, json: bool) -> io::Result<()> {
    let stdout = io::stdout();
    let mut output = stdout.lock();
    if json {
        serde_json::to_writer(&mut output, document)?;
        output.write_all(b"\n")?;
    } else {
        output.write_all(view::table(report).as_bytes())?;
    }
    output.flush()
}

/// This program's version and the digest of its executable.
fn runner() -> test::Runner {
    use sha2::{Digest, Sha256};
    let executable_sha256 = std::env::current_exe()
        .and_then(std::fs::read)
        .ok()
        .map(|bytes| format!("{:x}", Sha256::digest(bytes)));
    test::Runner {
        version: env!("CARGO_PKG_VERSION").to_owned(),
        executable_sha256,
    }
}

/// `zetesis-corpus add`: register one program and report its id.
fn add(arguments: AddArgs) -> Result<ExitCode, Box<dyn std::error::Error>> {
    let root = arguments.root.clone();
    let registration = arguments.registration()?;
    let program = registration.program.clone();
    let index = corpus_index::add_with(&root, vec![registration], &header)?;
    let id = index
        .entries
        .iter()
        .find(|entry| entry.program == program)
        .map(|entry| entry.id.clone());
    done(&serde_json::json!({
        "schema": 1,
        "index": corpus_index::INDEX_PATH,
        "program": program,
        "id": id,
    }))
}

/// `zetesis-corpus retire`: retire ids together, for one reason.
fn retire(
    root: &Path,
    ids: &[String],
    reason: &str,
) -> Result<ExitCode, Box<dyn std::error::Error>> {
    let index = corpus_index::retire(root, ids, reason)?;
    let retired: Vec<_> = index
        .retired
        .iter()
        .filter(|record| ids.contains(&record.id))
        .map(|record| serde_json::json!({"id": record.id, "replaced_by": record.replaced_by}))
        .collect();
    done(&serde_json::json!({
        "schema": 1,
        "index": corpus_index::INDEX_PATH,
        "retired": retired,
    }))
}

/// `zetesis-corpus check`: check the corpus against its registry.
fn check(root: &Path) -> Result<ExitCode, Box<dyn std::error::Error>> {
    let summary = corpus_index::check_with(root, &header)?;
    done(&serde_json::json!({
        "schema": 1,
        "index": corpus_index::INDEX_PATH,
        "integrity": "verified",
        "entries": summary.entries,
        "files": summary.files,
        "retired": summary.retired,
    }))
}

/// A program's header contract, read as elenctic 1.1.0 reads it.
fn header(text: &str) -> Result<(), String> {
    match zetesis_corpus::contract::read(text) {
        Ok(Some(_)) => Ok(()),
        Ok(None) => Err("no contract".into()),
        Err(error) => Err(error.to_string()),
    }
}

/// Print `report` and succeed.
fn done(report: &serde_json::Value) -> Result<ExitCode, Box<dyn std::error::Error>> {
    write_json(report)?;
    Ok(ExitCode::SUCCESS)
}

fn write_json(report: &serde_json::Value) -> io::Result<()> {
    let stdout = io::stdout();
    let mut output = stdout.lock();
    serde_json::to_writer(&mut output, report)?;
    output.write_all(b"\n")
}
fn main() -> ExitCode {
    match execute(Options::parse()) {
        Ok(code) => code,
        Err(error) => {
            let _ = writeln!(io::stderr().lock(), "zetesis-corpus: {error}");
            ExitCode::from(2)
        }
    }
}

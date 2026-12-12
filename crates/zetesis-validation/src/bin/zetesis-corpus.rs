//! Thin views of curated verification and selected comparisons.
use clap::{Parser, Subcommand};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use zetesis_validation::curated::{self, Limits};
use zetesis_validation::{corpus_index, examples, selected};

#[derive(Parser)]
#[command(
    version,
    about = "Verify retained ASP fixtures and compare complete solver results"
)]
struct Options {
    #[command(subcommand)]
    command: Action,
}
#[derive(Subcommand)]
enum Action {
    /// Load a batch: check the corpus index, every file's digest and every
    /// program's contract. Runs no solver.
    VerifyBatch {
        /// The batch's name, a file of corpus/batches/.
        #[arg(default_value = examples::CORRECTNESS)]
        batch: String,
        /// Repository root.
        #[arg(long, default_value = ".")]
        root: PathBuf,
    },
    /// Compare all 24 selected sources against clingo and pinned full-model contracts.
    Compare {
        /// Repository root: the curated manifest and the corpus programs it names.
        root: PathBuf,
        /// Independent clingo executable path.
        #[arg(long)]
        clingo: PathBuf,
        /// Native zetesis executable path.
        #[arg(long)]
        zetesis: PathBuf,
        /// New evidence file; existing paths are never replaced.
        #[arg(long)]
        report: PathBuf,
    },
    /// Verify retained source bytes, license, assertion excerpts and model contracts.
    Verify {
        /// Repository root: the curated manifest and the corpus programs it names.
        root: PathBuf,
    },
    /// Refresh corpus/index.json from the tree: derived fields, and the new
    /// place of a program moved with unchanged bytes. Registers nothing.
    Index {
        /// Repository root.
        #[arg(default_value = ".")]
        root: PathBuf,
    },
    /// Register a runnable program of corpus/ under a new id, with its origin;
    /// for a domain or shared file, record its origin only.
    Add(Box<AddArgs>),
    /// Retire ids of corpus/index.json, together, and rewrite the index; the
    /// programs may be gone or changed.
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
    /// Require corpus/index.json to match the tree; writes nothing.
    Check {
        /// Repository root.
        #[arg(default_value = ".")]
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
    fn registration(self) -> Result<corpus_index::Registration, String> {
        if !matches!(self.kind, Kind::Taken) && !self.edits.is_empty() {
            return Err("--edit applies to a taken program only".into());
        }
        let origin = match self.kind {
            Kind::Authored => corpus_index::Origin::Authored,
            Kind::Taken => corpus_index::Origin::Taken {
                source: corpus_index::Source {
                    upstream: required(self.upstream, "--upstream")?,
                    revision: required(self.revision, "--revision")?,
                    path: required(self.source_path, "--source-path")?,
                    license: required(self.license, "--license")?,
                    taken_sha256: required(self.taken_sha256, "--taken-sha256")?,
                    edits: self.edits,
                },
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
    let corpus = match options.command {
        Action::VerifyBatch { batch, root } => {
            let corpus = examples::load(&root, &batch, examples::Limits::default())?;
            let report = serde_json::json!({
                "schema": 1,
                "integrity": "verified",
                "semantic_solver_run": false,
                "batch": corpus.batch(),
                "batch_sha256": corpus.batch_sha256(),
                "index_sha256": corpus.index_sha256(),
                "files": corpus.files().len(),
                "cases": corpus.cases().len(),
            });
            write_json(&report)?;
            return Ok(ExitCode::SUCCESS);
        }
        Action::Compare {
            root,
            clingo,
            zetesis,
            report,
        } => {
            let reference = std::path::absolute(clingo)?;
            let native = std::path::absolute(zetesis)?;
            let result = selected::run(&selected::Request {
                corpus: &root,
                reference: &reference,
                native: &native,
                report: &report,
                execution: selected::NativeExecution::default(),
                limits: selected::Limits::default(),
            })?;
            result.publish()?;
            writeln!(
                io::stdout().lock(),
                "{}: {} selected cases; evidence {}",
                if result.passed() { "pass" } else { "fail" },
                result.cases().len(),
                report.display()
            )?;
            return Ok(if result.passed() {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            });
        }
        Action::Verify { root } => curated::open(&root, Limits::default())?,
        Action::Index { root } => return index(&root),
        Action::Add(arguments) => return add(*arguments),
        Action::Retire { ids, reason, root } => return retire(&root, &ids, &reason),
        Action::Check { root } => return check(&root),
    };
    let report = serde_json::json!({"schema":1,"integrity":"verified","semantic_solver_run":false,"manifest_sha256":curated::MANIFEST_SHA256,"cases":corpus.cases().len(),"full_model_occurrences":corpus.cases().iter().map(|case|case.contract().full_models().len()).sum::<usize>()});
    write_json(&report)?;
    Ok(ExitCode::SUCCESS)
}

/// `zetesis-corpus index`: refresh the derived fields of the committed index.
fn index(root: &Path) -> Result<ExitCode, Box<dyn std::error::Error>> {
    let index = corpus_index::write(root)?;
    done(&serde_json::json!({
        "schema": 1,
        "index": corpus_index::INDEX_PATH,
        "entries": index.entries.len(),
        "retired": index.retired.len(),
    }))
}

/// `zetesis-corpus add`: register one program and report its id.
fn add(arguments: AddArgs) -> Result<ExitCode, Box<dyn std::error::Error>> {
    let root = arguments.root.clone();
    let registration = arguments.registration()?;
    let program = registration.program.clone();
    let index = corpus_index::add(&root, vec![registration])?;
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

/// `zetesis-corpus check`: require the committed index to be current.
fn check(root: &Path) -> Result<ExitCode, Box<dyn std::error::Error>> {
    let summary = corpus_index::check(root)?;
    done(&serde_json::json!({
        "schema": 1,
        "index": corpus_index::INDEX_PATH,
        "integrity": "verified",
        "entries": summary.entries,
        "files": summary.files,
        "retired": summary.retired,
    }))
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

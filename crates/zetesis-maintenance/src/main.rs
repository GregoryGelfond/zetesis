//! Thin command views of repository assurance libraries.
use clap::{Parser, Subcommand, ValueEnum};
use std::{
    io::{self, Write},
    path::PathBuf,
    process::ExitCode,
};
use zetesis_backend::GpuApi;
use zetesis_maintenance::{
    Error, book,
    coverage::{self, Floor, Metadata, Mode, Observation, Physical, Tool},
    ignored, inventory, proofs,
};

#[derive(Parser)]
#[command(
    version,
    about = "Check repository assurance records without substituting for their execution"
)]
struct Options {
    #[command(subcommand)]
    command: Action,
}

/// The physical stage a coverage run names: its API with its table, both or
/// neither, as the command's arguments require.
fn physical_stage(api: Option<GpuApi>, table: Option<&str>) -> Option<Physical<'_>> {
    Some(Physical {
        api: api?,
        table: table?,
    })
}

#[derive(Clone, Copy, ValueEnum)]
enum InventoryView {
    Inventory,
    Index,
    Audit,
}
#[derive(Subcommand)]
enum Action {
    /// Publish only libraries named by the current successful Cargo build.
    BookLibraries {
        #[arg(long)]
        messages: PathBuf,
        #[arg(long)]
        build_directory: PathBuf,
        #[arg(long)]
        destination: PathBuf,
        #[arg(long = "crate", required = true)]
        required_crates: Vec<String>,
    },
    /// Observe Lean source declarations; no proof success is inferred.
    ProofInventory {
        #[arg(long, default_value = "proofs")]
        proofs_dir: PathBuf,
        #[arg(long, value_enum, default_value = "inventory")]
        view: InventoryView,
    },
    /// Run pinned kernel checks and transactionally refresh their record.
    ProofCapture {
        #[arg(long, default_value = ".")]
        repository: PathBuf,
        /// Existing empty directory outside the repository, retained on failure.
        #[arg(long)]
        evidence: PathBuf,
        /// Actual Lean toolchain bin directory, not an elan shim directory.
        #[arg(long)]
        lean_bin: PathBuf,
        /// Actual Rust 1.97.1 bin directory, not a rustup shim directory.
        #[arg(long)]
        rust_bin: PathBuf,
    },
    /// Check a retained Lean record; run pinned kernel checks separately.
    ProofRecord {
        #[arg(long, default_value = "proofs")]
        proofs_dir: PathBuf,
        #[arg(long, default_value = "verification.json")]
        record: String,
        /// Complete stdout of a newly successful strict Audit command.
        #[arg(long)]
        live_audit: Option<PathBuf>,
    },
    /// Validate a committed coverage floor.
    CoverageFloor {
        #[arg(long)]
        mode: String,
        #[arg(long)]
        path: PathBuf,
    },
    /// Select the previous GitHub commit for the coverage-floor check.
    CoveragePrevious {
        #[arg(long)]
        event: PathBuf,
    },
    /// Refuse a reduction of a previously measured coverage floor.
    CoverageRatchet {
        #[arg(long)]
        previous: PathBuf,
        #[arg(long)]
        current: PathBuf,
    },
    /// Validate observed tool identities and serialize coverage metadata.
    CoverageMetadata {
        #[arg(long)]
        mode: String,
        #[arg(long)]
        floor: String,
        #[arg(long)]
        rustc_version: String,
        #[arg(long)]
        cargo_llvm_cov_version: String,
        #[arg(long)]
        llvm_cov: PathBuf,
        #[arg(long)]
        llvm_cov_version: String,
        #[arg(long)]
        llvm_profdata: PathBuf,
        #[arg(long)]
        llvm_profdata_version: String,
        /// The filename filter the reports and floors pass.
        #[arg(long)]
        project_filter: String,
        /// The backend of the physical stage.
        #[arg(long, value_enum, requires = "physical_table")]
        physical_backend: Option<GpuApi>,
        /// The backend's reviewed selection, as the stage reads it.
        #[arg(long, requires = "physical_backend")]
        physical_table: Option<String>,
    },
    /// Require every selected physical test and its complete passing summary.
    CoveragePhysical {
        #[arg(long)]
        log: PathBuf,
        #[arg(long)]
        group: String,
        #[arg(long)]
        table: String,
    },
    /// Hash the declared Rust/WGSL workspace source inventory.
    Sources {
        #[arg(long)]
        root: PathBuf,
    },
    /// Check Decision cards in a directory of ruling notes.
    CheckRulings {
        /// Directory whose `*.md` notes are checked.
        dir: PathBuf,
    },
    /// Require each oracle campaign's recorded run to have run at least one
    /// test, and exactly the ignored tests its filters select.
    OracleRuns {
        /// The repository whose gate script and sources the campaigns ran.
        #[arg(long)]
        root: PathBuf,
        /// Each campaign's harness output, `N.log` for campaign N from one.
        #[arg(long)]
        records: PathBuf,
    },
}
/// Check the oracle gate's recorded runs against the campaigns of `root`'s
/// gate script and the ignored tests of its sources.
fn oracle_runs(root: &std::path::Path, records: &std::path::Path) -> Result<Vec<u8>, Error> {
    let campaigns = ignored::campaigns(&text(&root.join("scripts/check.sh"))?)?;
    let sources: Vec<PathBuf> = inventory::authored(root, inventory::Limits::default())?
        .into_iter()
        .map(|source| root.join(source))
        .collect();
    let tests = ignored::ignored(root, &sources).map_err(|source| Error::Io {
        path: root.to_path_buf(),
        source,
    })?;
    let outputs = (1..=campaigns.len())
        .map(|index| text(&records.join(format!("{index}.log"))))
        .collect::<Result<Vec<_>, _>>()?;
    ignored::check_runs(&campaigns, &tests, &outputs)?;
    Ok(format!(
        "oracle campaigns: each of {} ran exactly the tests it selects\n",
        campaigns.len()
    )
    .into_bytes())
}
fn text(path: &std::path::Path) -> Result<String, Error> {
    String::from_utf8(inventory::read(path, 16_777_216)?)
        .map_err(|_| Error::Invalid(format!("invalid UTF-8: {}", path.display())))
}
fn proof_record(
    directory: &std::path::Path,
    record: &str,
    live_audit: Option<&std::path::Path>,
) -> Result<Vec<u8>, Error> {
    let limits = proofs::Limits::default();
    let result = if let Some(path) = live_audit {
        let bytes = inventory::read(path, limits.file_bytes)?;
        proofs::verify_with_audit(directory, record, &bytes, limits)?
    } else {
        proofs::verify(directory, record, limits)?
    };
    Ok(format!(
        "Proof record: PASS: {} theorems; {} semantic modules; {} source/configuration files\n",
        result.theorems, result.semantic_modules, result.source_files
    )
    .into_bytes())
}
fn book_libraries(
    messages: &std::path::Path,
    build: &std::path::Path,
    destination: &std::path::Path,
    roots: &[String],
) -> Result<Vec<u8>, Error> {
    let limits = book::Limits::default();
    let bytes = inventory::read(messages, limits.message_bytes)?;
    let required: Vec<_> = roots.iter().map(String::as_str).collect();
    let libraries = book::select(&bytes, &required, limits)?;
    libraries.publish(build, destination)?;
    Ok(format!(
        "Book libraries: {} current artifacts\n",
        libraries.paths().len()
    )
    .into_bytes())
}
fn proof_capture(
    repository: &std::path::Path,
    evidence: &std::path::Path,
    lean_bin: &std::path::Path,
    rust_bin: &std::path::Path,
) -> Result<Vec<u8>, Error> {
    let maintenance = std::env::current_exe().map_err(|source| Error::Io {
        path: "<current executable>".into(),
        source,
    })?;
    let summary = proofs::capture::capture(proofs::capture::Request {
        repository,
        evidence,
        lean_bin,
        rust_bin,
        maintenance: &maintenance,
        command_limits: zetesis_validation::process::Limits {
            timeout: std::time::Duration::from_mins(5),
            max_output_bytes: 16 * 1024 * 1024,
            cleanup_timeout: std::time::Duration::from_secs(2),
        },
    })
    .map_err(|error| Error::Invalid(error.to_string()))?;
    Ok(format!(
        "Proof capture: PASS: {} theorems; {} semantic modules; evidence {}\n",
        summary.theorems,
        summary.semantic_modules,
        evidence.display()
    )
    .into_bytes())
}
/// A maintenance failure, or a ruling check that already printed its own report.
enum Outcome {
    Maintenance(Error),
    Ruling,
}

impl From<Error> for Outcome {
    fn from(error: Error) -> Self {
        Self::Maintenance(error)
    }
}

fn rulings(dir: &std::path::Path) -> Result<(), Outcome> {
    match ruling_check::check(dir) {
        Ok(found) if found.is_empty() => Ok(()),
        Ok(found) => {
            eprint!("{}", ruling_check::report(&found));
            Err(Outcome::Ruling)
        }
        Err(fault) => {
            eprintln!("{fault}");
            Err(Outcome::Ruling)
        }
    }
}

struct CoverageFlags<'a> {
    mode: &'a str,
    floor: &'a str,
    rustc_version: &'a str,
    cargo_llvm_cov_version: &'a str,
    llvm_cov: &'a std::path::Path,
    llvm_cov_version: &'a str,
    llvm_profdata: &'a std::path::Path,
    llvm_profdata_version: &'a str,
    project_filter: &'a str,
    physical_backend: Option<GpuApi>,
    physical_table: Option<&'a str>,
}

fn coverage_metadata(flags: &CoverageFlags<'_>) -> Result<Vec<u8>, Error> {
    let (cov_path, cov_hash) = coverage::executable_identity(flags.llvm_cov)?;
    let (prof_path, prof_hash) = coverage::executable_identity(flags.llvm_profdata)?;
    let request = Metadata {
        mode: Mode::parse(flags.mode)?,
        floor: flags.floor,
        filter: flags.project_filter,
        physical: physical_stage(flags.physical_backend, flags.physical_table),
        observation: Observation {
            rustc: flags.rustc_version,
            cargo_llvm_cov: flags.cargo_llvm_cov_version,
            llvm_cov: Tool {
                path: &cov_path,
                sha256: &cov_hash,
                version: flags.llvm_cov_version,
            },
            llvm_profdata: Tool {
                path: &prof_path,
                sha256: &prof_hash,
                version: flags.llvm_profdata_version,
            },
        },
    };
    coverage::render(&coverage::metadata(request)?)
}

fn execute(action: Action, output: &mut impl Write) -> Result<(), Outcome> {
    let value = match action {
        Action::BookLibraries {
            messages,
            build_directory,
            destination,
            required_crates,
        } => book_libraries(&messages, &build_directory, &destination, &required_crates)?,
        Action::ProofInventory { proofs_dir, view } => {
            let inventory = proofs::inventory(&proofs_dir, proofs::Limits::default())?;
            match view {
                InventoryView::Inventory => {
                    coverage::render(&serde_json::to_value(&inventory).map_err(Error::Json)?)?
                }
                InventoryView::Index => inventory.theorem_index()?,
                InventoryView::Audit => inventory.audit_source().into_bytes(),
            }
        }
        Action::ProofCapture {
            repository,
            evidence,
            lean_bin,
            rust_bin,
        } => proof_capture(&repository, &evidence, &lean_bin, &rust_bin)?,
        Action::ProofRecord {
            proofs_dir,
            record,
            live_audit,
        } => proof_record(&proofs_dir, &record, live_audit.as_deref())?,
        Action::CoverageFloor { mode, path } => {
            let source = text(&path)?;
            Floor::parse(&source)?.admit(Mode::parse(&mode)?)?;
            format!("{}\n", source.trim()).into_bytes()
        }
        Action::CoveragePrevious { event } => {
            coverage::previous_revision(&inventory::read(&event, 16_777_216)?)?
                .map_or_else(Vec::new, |revision| format!("{revision}\n").into_bytes())
        }
        Action::CoverageRatchet { previous, current } => {
            coverage::ratchet(
                Floor::parse(&text(&previous)?)?,
                Floor::parse(&text(&current)?)?,
            )?;
            Vec::new()
        }
        Action::CoverageMetadata {
            mode,
            floor,
            rustc_version,
            cargo_llvm_cov_version,
            llvm_cov,
            llvm_cov_version,
            llvm_profdata,
            llvm_profdata_version,
            project_filter,
            physical_backend,
            physical_table,
        } => coverage_metadata(&CoverageFlags {
            mode: &mode,
            floor: &floor,
            rustc_version: &rustc_version,
            cargo_llvm_cov_version: &cargo_llvm_cov_version,
            llvm_cov: &llvm_cov,
            llvm_cov_version: &llvm_cov_version,
            llvm_profdata: &llvm_profdata,
            llvm_profdata_version: &llvm_profdata_version,
            project_filter: &project_filter,
            physical_backend,
            physical_table: physical_table.as_deref(),
        })?,
        Action::CoveragePhysical { log, group, table } => {
            let groups = coverage::selection(&table)?.groups;
            let selected = groups
                .iter()
                .find(|entry| entry.group == group)
                .ok_or_else(|| Error::Invalid("unknown physical group".into()))?;
            coverage::physical_result(&text(&log)?, selected)?;
            Vec::new()
        }
        Action::Sources { root } => {
            let sources = inventory::sources(&root, inventory::Limits::default())?;
            coverage::render(&serde_json::to_value(sources).map_err(Error::Json)?)?
        }
        Action::OracleRuns { root, records } => oracle_runs(&root, &records)?,
        Action::CheckRulings { dir } => {
            rulings(&dir)?;
            Vec::new()
        }
    };
    output.write_all(&value).map_err(|source| Error::Io {
        path: "<stdout>".into(),
        source,
    })?;
    Ok(())
}
fn main() -> ExitCode {
    match execute(Options::parse().command, &mut io::stdout().lock()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(Outcome::Maintenance(error)) => {
            eprintln!("Maintenance: FAIL: {error}");
            ExitCode::FAILURE
        }
        Err(Outcome::Ruling) => ExitCode::FAILURE,
    }
}

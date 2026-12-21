//! Thin command views of repository assurance libraries.
use clap::{Args, Parser, Subcommand, ValueEnum};
use std::{
    io::{self, Write},
    path::PathBuf,
    process::ExitCode,
};
use zetesis_backend::GpuApi;
use zetesis_maintenance::{
    Error, book,
    coverage::{self, Floor, Metadata, Mode, Observation, Physical, Tool},
    ignored, inventory,
    proofs::{
        self,
        preservation::{self, Allowances, Loss, Record, Verdict},
    },
};
use zetesis_validation::release::{self, Release};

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
/// The files of one comparison of two commits' proof records.
#[derive(Args)]
struct Comparison {
    /// The earlier commit's `theorems.json`.
    #[arg(long)]
    earlier_index: PathBuf,
    /// The earlier commit's `axiom-audit.txt`.
    #[arg(long)]
    earlier_audit: PathBuf,
    #[arg(long, default_value = "proofs/theorems.json")]
    later_index: PathBuf,
    #[arg(long, default_value = "proofs/axiom-audit.txt")]
    later_audit: PathBuf,
    /// Each retired theorem name with its successor.
    #[arg(long, default_value = "proofs/renames.json")]
    renames: PathBuf,
    /// Each admitted axiom addition with its reason.
    #[arg(long, default_value = "proofs/axiom-exceptions.json")]
    exceptions: PathBuf,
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
        /// Actual Rust 1.100.1 bin directory, not a rustup shim directory.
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
    /// Refuse a later proof record that loses an earlier record's theorem.
    ProofPreserved(Comparison),
    /// Refuse a proof record file longer than the record readers admit.
    ProofFileAdmitted {
        /// The file's length in bytes.
        bytes: u64,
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
        /// The file that holds the floor admitting cargo-llvm-cov.
        #[arg(long)]
        cargo_llvm_cov_floor: PathBuf,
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
    bounded_text(path, 16_777_216)
}
/// The UTF-8 text of the file at `path`, refused above `limit` bytes.
fn bounded_text(path: &std::path::Path, limit: usize) -> Result<String, Error> {
    String::from_utf8(inventory::read(path, limit)?)
        .map_err(|_| Error::Invalid(format!("invalid UTF-8: {}", path.display())))
}
/// The floor release the floor file at `path` holds. The read stops one byte
/// past the longest floor file, so a longer one is refused by its length,
/// and a refusal shows no more of a file than a floor file holds.
fn release_floor(path: &std::path::Path) -> Result<Release, Error> {
    let shown = path.display();
    let source = match bounded_text(path, release::MAX_FLOOR_FILE_BYTES) {
        Err(error @ Error::Limit { .. }) => Err(Error::Invalid(format!("{shown}: {error}"))),
        read => read,
    }?;
    release::parse_floor_file(&source)
        .map_err(|error| Error::Invalid(format!("{shown}: {error}; found {source:?}")))
}
/// Render one view of the proof sources observed under `directory`.
fn proof_inventory(directory: &std::path::Path, view: InventoryView) -> Result<Vec<u8>, Error> {
    let inventory = proofs::inventory(directory, proofs::Limits::default())?;
    match view {
        InventoryView::Inventory => {
            coverage::render(&serde_json::to_value(&inventory).map_err(Error::Json)?)
        }
        InventoryView::Index => inventory.theorem_index(),
        InventoryView::Audit => Ok(inventory.audit_source().into_bytes()),
    }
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
/// Compare two commits' proof records under the reviewed allowances.
fn proof_preserved(files: &Comparison) -> Result<Vec<u8>, Error> {
    let limit = proofs::Limits::default().file_bytes;
    let read = |path: &PathBuf| inventory::read(path, limit);
    let verdict = preservation::preserved(
        Record {
            index: &read(&files.earlier_index)?,
            audit: &read(&files.earlier_audit)?,
        },
        Record {
            index: &read(&files.later_index)?,
            audit: &read(&files.later_audit)?,
        },
        Allowances {
            renames: &read(&files.renames)?,
            exceptions: &read(&files.exceptions)?,
        },
    )?;
    preservation_report(verdict)
}
/// What the comparison prints for `verdict`: the counts of what is kept, or
/// the losses as its failure.
fn preservation_report(verdict: Verdict) -> Result<Vec<u8>, Error> {
    match verdict {
        Verdict::Preserved(kept) => Ok(format!(
            "Proof preservation: PASS: {} theorems kept; {} by rename; {} by axiom exception\n",
            kept.theorems, kept.renamed, kept.excepted
        )
        .into_bytes()),
        Verdict::Lost(losses) => Err(Error::Invalid(lost(&losses))),
    }
}
/// The failure text for `losses`: the count of the theorems lost, then one
/// line for each loss.
fn lost(losses: &[Loss]) -> String {
    let theorems: usize = losses.iter().map(Loss::theorems).sum();
    let noun = if theorems == 1 { "theorem" } else { "theorems" };
    let lines: Vec<String> = losses.iter().map(Loss::to_string).collect();
    format!("proof record loses {theorems} {noun}\n{}", lines.join("\n"))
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
fn execute(action: Action, output: &mut impl Write) -> Result<(), Error> {
    let value = match action {
        Action::BookLibraries {
            messages,
            build_directory,
            destination,
            required_crates,
        } => book_libraries(&messages, &build_directory, &destination, &required_crates)?,
        Action::ProofInventory { proofs_dir, view } => proof_inventory(&proofs_dir, view)?,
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
        Action::ProofPreserved(files) => proof_preserved(&files)?,
        Action::ProofFileAdmitted { bytes } => {
            proofs::Limits::default().admit_file(bytes)?;
            Vec::new()
        }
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
            cargo_llvm_cov_floor,
            llvm_cov,
            llvm_cov_version,
            llvm_profdata,
            llvm_profdata_version,
            project_filter,
            physical_backend,
            physical_table,
        } => {
            let (cov_path, cov_hash) = coverage::executable_identity(&llvm_cov)?;
            let (prof_path, prof_hash) = coverage::executable_identity(&llvm_profdata)?;
            let request = Metadata {
                mode: Mode::parse(&mode)?,
                floor: &floor,
                filter: &project_filter,
                physical: physical_stage(physical_backend, physical_table.as_deref()),
                cargo_llvm_cov_floor: release_floor(&cargo_llvm_cov_floor)?,
                observation: Observation {
                    rustc: &rustc_version,
                    cargo_llvm_cov: &cargo_llvm_cov_version,
                    llvm_cov: Tool {
                        path: &cov_path,
                        sha256: &cov_hash,
                        version: &llvm_cov_version,
                    },
                    llvm_profdata: Tool {
                        path: &prof_path,
                        sha256: &prof_hash,
                        version: &llvm_profdata_version,
                    },
                },
            };
            coverage::render(&coverage::metadata(request)?)?
        }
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
    };
    output.write_all(&value).map_err(|source| Error::Io {
        path: "<stdout>".into(),
        source,
    })
}
fn main() -> ExitCode {
    match execute(Options::parse().command, &mut io::stdout().lock()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Maintenance: FAIL: {error}");
            ExitCode::FAILURE
        }
    }
}

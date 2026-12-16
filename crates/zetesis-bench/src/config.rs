//! The run file: one TOML document that is the whole run.
//!
//! [`Configuration::parse`] reads the file once, where it enters, and
//! returns a value whose every part is legal: at least one round, at least
//! one system, unique system names, each command naming the case's program
//! exactly once outside its executable, and a reference that names one of
//! the systems. Nothing downstream checks these again.
//!
//! A sketch of the form (`docs/0.10.0/bench.md`, section 4):
//!
//! ```toml
//! batch = "panel"              # corpus/batches/panel.json
//! rounds = 3                   # measured rounds; 1 is a screen
//! warmups = 0                  # optional, default 0
//! reference = "clingo"         # optional; names one system below
//! capture_bytes = 268435456    # optional; see DEFAULT_CAPTURE_BYTES
//!
//! [[system]]
//! name = "clingo"
//! command = ["clingo", "{program}", "--models=0", "--opt-mode=optN", "--outf=2"]
//! reads = "clingo-json"        # zetesis-json, clingo-json or none
//! version = ["clingo", "--version"]
//! expect_version = "5.8.3"
//! ```
//!
//! `claim = true` is refused: a claim run needs the build record of the
//! `zetesis` executable, which does not exist yet.

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fmt;
use std::num::NonZeroU32;

use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};

/// The placeholder a command spells for the case's program.
pub const PROGRAM: &str = "{program}";

/// Raw output bytes a process may write, stdout and stderr together, when the
/// run file states no `capture_bytes`.
///
/// 256 MiB. zetesis's JSON carries every atom of each answer set, `#show`
/// hidden or not, so its document can be many times the displays that the
/// batch profile's answer bytes bound; the allowance leaves room for that at
/// the corpus profiles' 8 MiB. Captured bytes are held in memory until the
/// process is read.
pub const DEFAULT_CAPTURE_BYTES: usize = 256 * 1024 * 1024;

/// The most bytes a run file may hold: 1 MiB.
///
/// A run file names a batch, its rounds and its systems, a few kilobytes;
/// the ceiling keeps a mistaken path from being read whole before it is
/// refused.
pub const RUN_FILE_BYTES: usize = 1024 * 1024;

/// A run file as written: its text and the SHA-256 of its bytes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RunFile {
    text: String,
    sha256: String,
}

impl RunFile {
    fn new(text: String) -> Self {
        let sha256 = format!("{:x}", Sha256::digest(text.as_bytes()));
        Self { text, sha256 }
    }

    /// The file's text, exactly as read.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// SHA-256 of the file's bytes, in lowercase hexadecimal.
    #[must_use]
    pub fn sha256(&self) -> &str {
        &self.sha256
    }
}

/// How a system's output and exit status become a family of answer sets.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Reads {
    /// zetesis's JSON document (`zetesis solve --json`).
    ZetesisJson,
    /// clingo's JSON document (`--outf=2`), and clingo's exit statuses.
    ClingoJson,
    /// Not read: the process is timed and its time is unchecked.
    None,
}

impl fmt::Display for Reads {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::ZetesisJson => "zetesis-json",
            Self::ClingoJson => "clingo-json",
            Self::None => "none",
        })
    }
}

/// A system's command: its executable and arguments, one of which holds
/// [`PROGRAM`] exactly once.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandLine {
    words: Vec<String>,
}

impl CommandLine {
    /// The executable as written: a name looked up on `PATH`, or a path.
    #[must_use]
    pub fn executable(&self) -> &str {
        &self.words[0]
    }

    /// The command as written, executable first.
    #[must_use]
    pub fn words(&self) -> &[String] {
        &self.words
    }

    /// The arguments, executable excluded, with [`PROGRAM`] replaced by
    /// `program`.
    #[must_use]
    pub fn arguments(&self, program: &str) -> Vec<OsString> {
        self.words[1..]
            .iter()
            .map(|word| OsString::from(word.replace(PROGRAM, program)))
            .collect()
    }

    /// Check a written command: not empty, and [`PROGRAM`] once in its
    /// arguments and never in its executable.
    fn new(system: &str, words: Vec<String>) -> Result<Self, Error> {
        let Some((executable, arguments)) = words.split_first() else {
            return Err(Error::system(system, CommandProblem::Empty));
        };
        if executable.contains(PROGRAM) {
            return Err(Error::system(system, CommandProblem::ProgramInExecutable));
        }
        let occurrences = arguments
            .iter()
            .map(|word| word.matches(PROGRAM).count())
            .sum();
        if occurrences != 1 {
            return Err(Error::system(
                system,
                CommandProblem::ProgramPlaceholder(occurrences),
            ));
        }
        Ok(Self { words })
    }
}

/// The command that reports a system's version, and the version expected.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VersionCheck {
    command: Vec<String>,
    expected: Option<String>,
}

impl VersionCheck {
    /// The version command as written, executable first; never empty.
    #[must_use]
    pub fn command(&self) -> &[String] {
        &self.command
    }

    /// The version the system must report, when the file states one.
    #[must_use]
    pub fn expected(&self) -> Option<&str> {
        self.expected.as_deref()
    }
}

/// One named system of a run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct System {
    name: String,
    command: CommandLine,
    reads: Reads,
    version: Option<VersionCheck>,
}

impl System {
    /// The system's name, unique in its run.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The command that solves one case.
    #[must_use]
    pub const fn command(&self) -> &CommandLine {
        &self.command
    }

    /// How the system's output is read.
    #[must_use]
    pub const fn reads(&self) -> Reads {
        self.reads
    }

    /// The version check, when the file asks for one.
    #[must_use]
    pub const fn version(&self) -> Option<&VersionCheck> {
        self.version.as_ref()
    }
}

/// A checked run file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Configuration {
    file: RunFile,
    batch: String,
    rounds: NonZeroU32,
    warmups: u32,
    reference: Option<usize>,
    capture_bytes: usize,
    systems: Vec<System>,
}

impl Configuration {
    /// Read a run file's bytes.
    ///
    /// # Errors
    /// Refuses bytes that are not UTF-8, TOML that does not have the run
    /// file's form (an unknown key included), and each illegal value that
    /// [`Error`] names.
    pub fn parse(bytes: &[u8]) -> Result<Self, Error> {
        let text = std::str::from_utf8(bytes).map_err(Error::Utf8)?;
        let raw: RawFile = toml::from_str(text).map_err(|error| Error::Toml(Box::new(error)))?;
        if raw.claim {
            return Err(Error::Value(ValueProblem::ClaimUnsupported));
        }
        let rounds =
            NonZeroU32::new(raw.rounds).ok_or(Error::Value(ValueProblem::Zero("rounds")))?;
        let capture_bytes = capture_bytes(raw.capture_bytes)?;
        let systems = systems(raw.system)?;
        let reference = raw
            .reference
            .map(|name| position(&systems, name))
            .transpose()?;
        Ok(Self {
            file: RunFile::new(text.to_owned()),
            batch: raw.batch,
            rounds,
            warmups: raw.warmups,
            reference,
            capture_bytes,
            systems,
        })
    }

    /// The run file as read.
    #[must_use]
    pub const fn file(&self) -> &RunFile {
        &self.file
    }

    /// The corpus batch, `corpus/batches/BATCH.json`.
    #[must_use]
    pub fn batch(&self) -> &str {
        &self.batch
    }

    /// Measured rounds.
    #[must_use]
    pub const fn rounds(&self) -> NonZeroU32 {
        self.rounds
    }

    /// Warmup rounds, run before the measured ones.
    #[must_use]
    pub const fn warmups(&self) -> u32 {
        self.warmups
    }

    /// The reference system, when the file names one.
    #[must_use]
    pub fn reference(&self) -> Option<&System> {
        self.reference.map(|index| &self.systems[index])
    }

    /// Raw output bytes one process may write, stdout and stderr together.
    #[must_use]
    pub const fn capture_bytes(&self) -> usize {
        self.capture_bytes
    }

    /// The systems, in the file's order; never empty.
    #[must_use]
    pub fn systems(&self) -> &[System] {
        &self.systems
    }
}

/// A run file that cannot be run.
#[derive(Debug)]
pub enum Error {
    /// The file is not UTF-8.
    Utf8(std::str::Utf8Error),
    /// The file is not TOML of the run file's form.
    Toml(Box<toml::de::Error>),
    /// A value of the file is illegal.
    Value(ValueProblem),
    /// A system's command cannot be run.
    System {
        /// The system.
        system: String,
        /// What is wrong with its command.
        problem: CommandProblem,
    },
}

/// What is wrong with a value of the run file, apart from a command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ValueProblem {
    /// `claim = true`, which needs the build record of the `zetesis`
    /// executable.
    ClaimUnsupported,
    /// This count is zero, and must be at least 1: `rounds` or
    /// `capture_bytes`.
    Zero(&'static str),
    /// No `[[system]]`.
    NoSystem,
    /// A system with an empty name.
    EmptyName,
    /// Two systems share this name.
    RepeatedSystem(String),
    /// The reference names no system.
    UnknownReference(String),
}

/// What is wrong with a system's command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommandProblem {
    /// The command is empty.
    Empty,
    /// The executable holds [`PROGRAM`].
    ProgramInExecutable,
    /// The arguments hold [`PROGRAM`] this many times, not once.
    ProgramPlaceholder(usize),
    /// The version command is empty or holds [`PROGRAM`].
    VersionCommand,
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Utf8(error) => write!(formatter, "the run file is not UTF-8: {error}"),
            Self::Toml(error) => write!(formatter, "the run file: {error}"),
            Self::Value(problem) => problem.fmt(formatter),
            Self::System { system, problem } => write!(formatter, "system {system}: {problem}"),
        }
    }
}

impl fmt::Display for ValueProblem {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ClaimUnsupported => formatter.write_str(
                "claim = true needs the build record of the zetesis executable, \
                 which this version does not have; leave claim out",
            ),
            Self::Zero(key) => write!(formatter, "{key} must be at least 1"),
            Self::NoSystem => formatter.write_str("the run file names no [[system]]"),
            Self::EmptyName => formatter.write_str("a system's name is empty"),
            Self::RepeatedSystem(name) => write!(formatter, "two systems are named {name}"),
            Self::UnknownReference(name) => {
                write!(formatter, "the reference {name} names no system")
            }
        }
    }
}

impl fmt::Display for CommandProblem {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => formatter.write_str("the command is empty"),
            Self::ProgramInExecutable => write!(formatter, "the executable holds {PROGRAM}"),
            Self::ProgramPlaceholder(occurrences) => write!(
                formatter,
                "the arguments hold {PROGRAM} {occurrences} times, not once"
            ),
            Self::VersionCommand => {
                write!(formatter, "the version command is empty or holds {PROGRAM}")
            }
        }
    }
}

impl Error {
    fn system(system: &str, problem: CommandProblem) -> Self {
        Self::System {
            system: system.to_owned(),
            problem,
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Utf8(error) => Some(error),
            Self::Toml(error) => Some(error.as_ref()),
            _ => None,
        }
    }
}

/// The run file as TOML spells it, before its values are checked.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawFile {
    batch: String,
    rounds: u32,
    #[serde(default)]
    warmups: u32,
    reference: Option<String>,
    #[serde(default)]
    claim: bool,
    capture_bytes: Option<usize>,
    system: Vec<RawSystem>,
}

/// One `[[system]]` table as TOML spells it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawSystem {
    name: String,
    command: Vec<String>,
    reads: Reads,
    version: Option<Vec<String>>,
    expect_version: Option<String>,
}

/// The capture allowance the file states, or the default.
fn capture_bytes(stated: Option<usize>) -> Result<usize, Error> {
    match stated {
        None => Ok(DEFAULT_CAPTURE_BYTES),
        Some(0) => Err(Error::Value(ValueProblem::Zero("capture_bytes"))),
        Some(bytes) => Ok(bytes),
    }
}

/// The position of the system named `name`.
fn position(systems: &[System], name: String) -> Result<usize, Error> {
    systems
        .iter()
        .position(|system| system.name == name)
        .ok_or(Error::Value(ValueProblem::UnknownReference(name)))
}

/// Check every system and that their names are unique.
fn systems(raw: Vec<RawSystem>) -> Result<Vec<System>, Error> {
    if raw.is_empty() {
        return Err(Error::Value(ValueProblem::NoSystem));
    }
    let mut names = BTreeSet::new();
    let mut systems = Vec::with_capacity(raw.len());
    for system in raw {
        let system = System::new(system)?;
        if !names.insert(system.name.clone()) {
            return Err(Error::Value(ValueProblem::RepeatedSystem(system.name)));
        }
        systems.push(system);
    }
    Ok(systems)
}

impl System {
    fn new(raw: RawSystem) -> Result<Self, Error> {
        if raw.name.is_empty() {
            return Err(Error::Value(ValueProblem::EmptyName));
        }
        let command = CommandLine::new(&raw.name, raw.command)?;
        let version = VersionCheck::new(&raw.name, &command, raw.version, raw.expect_version)?;
        Ok(Self {
            name: raw.name,
            command,
            reads: raw.reads,
            version,
        })
    }
}

impl VersionCheck {
    /// The check a system asks for. An expected version without a command
    /// asks the system's executable with `--version`.
    fn new(
        system: &str,
        solving: &CommandLine,
        command: Option<Vec<String>>,
        expected: Option<String>,
    ) -> Result<Option<Self>, Error> {
        let command = match (command, &expected) {
            (None, None) => return Ok(None),
            (None, Some(_)) => vec![solving.executable().to_owned(), "--version".to_owned()],
            (Some(command), _) => command,
        };
        if command.is_empty() || command.iter().any(|word| word.contains(PROGRAM)) {
            return Err(Error::system(system, CommandProblem::VersionCommand));
        }
        Ok(Some(Self { command, expected }))
    }
}

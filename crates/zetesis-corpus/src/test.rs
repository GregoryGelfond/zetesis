//! `zetesis-corpus test`: run zetesis on every program of a batch and judge
//! each program's contract (`docs/0.10.0/corpus-runner.md`).
//!
//! Each case runs on its own thread under a token linked to the run's, with
//! the batch profile's deadline. A case that has not returned by its deadline
//! plus [`GRACE`] is an error; the run then starts nothing more and returns
//! its report while that thread may still run: the caller ends the process.
//! A panic is that case's error. Cases run one at a time, in batch order.

mod case;
pub mod report;
pub mod view;

use std::num::NonZeroUsize;
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use zetesis_algebra::{Cancellation, Stop as Signal};
use zetesis_validation::examples::{self, Corpus};

/// How long past its deadline a case may take to return before the run gives
/// up on it.
pub const GRACE: Duration = Duration::from_secs(10);

/// What to run.
#[derive(Clone, Debug)]
pub struct Request {
    /// The repository root, holding `corpus/`.
    pub root: PathBuf,
    /// The batch's name, `corpus/batches/<batch>.json`.
    pub batch: String,
    /// Solver worker threads for each case.
    pub threads: NonZeroUsize,
    /// The runner's identity, recorded in the report.
    pub runner: Runner,
}

/// The program that ran, as the report records it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Runner {
    /// Its version.
    pub version: String,
    /// SHA-256 of its executable, when it could be read.
    pub executable_sha256: Option<String>,
}

/// The limits every case runs under, from the batch profile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Profile {
    /// Each case's deadline, from its start.
    pub deadline: Duration,
    /// Bytes of display text a case's searches may yield in all.
    pub answer_bytes: u64,
}

impl From<examples::Profile> for Profile {
    /// The profile's case deadline and answer budget.
    fn from(profile: examples::Profile) -> Self {
        Self {
            deadline: Duration::from_secs(profile.deadline_seconds),
            answer_bytes: profile.answer_bytes,
        }
    }
}

/// A run's record: what ran, under which limits, and each case's result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    /// The batch's name.
    pub batch: String,
    /// SHA-256 of the batch file.
    pub batch_sha256: String,
    /// SHA-256 of the corpus index.
    pub index_sha256: String,
    /// The runner.
    pub runner: Runner,
    /// The batch's limits.
    pub profile: Profile,
    /// Solver worker threads for each case.
    pub threads: NonZeroUsize,
    /// Whether the run was cancelled.
    pub cancelled: bool,
    /// One result per case, in batch order.
    pub cases: Vec<CaseResult>,
}

impl Report {
    /// Whether the run passed: not cancelled, and every case passed.
    #[must_use]
    pub fn passed(&self) -> bool {
        !self.cancelled
            && self
                .cases
                .iter()
                .all(|case| case.outcome == Outcome::Passed)
    }
}

/// One case's result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CaseResult {
    /// The program's corpus id.
    pub id: String,
    /// The program, relative to the repository root.
    pub path: String,
    /// Each file the case read, the program first, with the SHA-256 of its
    /// bytes.
    pub files: Vec<(String, String)>,
    /// What happened.
    pub outcome: Outcome,
    /// Every complete family the case read.
    pub families: Vec<Summary>,
}

/// A case's one outcome.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Every family read is complete and every claim holds.
    Passed,
    /// Every family read is complete and this claim does not hold.
    Failed(Mismatch),
    /// zetesis refused the program, or the contract needs clingcon.
    Refused(Refusal),
    /// A family read is not complete.
    Inconclusive(Stop),
    /// A misread contract, a solver failure, a panic, or a case that did not
    /// return.
    Error(Fault),
    /// The run stopped before the case began.
    NotStarted,
}

/// The first claim that does not hold.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mismatch {
    /// The line of the claim's tag.
    pub line: usize,
    /// What the claim states.
    pub expected: String,
    /// What zetesis found.
    pub found: String,
}

/// Why zetesis did not judge a program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Admission refused it.
    Admission(String),
    /// Its contract is checked with clingcon.
    Clingcon,
}

/// Why a family is not complete.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stop {
    /// The case's deadline passed.
    Deadline,
    /// The run was cancelled.
    Cancelled,
    /// The displays exceeded the profile's answer budget.
    AnswerBudget,
    /// A named allowance was exhausted, or the search stopped for this reason.
    Allowance(String),
}

/// A case that could not be judged.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fault {
    /// The contract is misread.
    Contract(String),
    /// The program's files could not be assembled.
    Bundle(String),
    /// zetesis failed.
    Solver(String),
    /// A claim could not be judged.
    Check(String),
    /// The case panicked.
    Panic(String),
    /// The case had not returned by its deadline plus [`GRACE`].
    DidNotReturn,
    /// The case's deadline was beyond the clock when it started.
    Deadline,
    /// The case's thread could not be started.
    Thread(String),
}

/// A complete family a case read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Summary {
    /// The scenario's assumptions, as written: `p` or `not p`.
    pub scenario: Vec<String>,
    /// Whether it is the optimal family.
    pub optimal: bool,
    /// Whether it has an answer set.
    pub satisfiable: bool,
    /// Its answer sets.
    pub answer_sets: u64,
    /// Its distinct displays: the shown values of an answer set, repetitions
    /// kept, as clingo prints them.
    pub displays: u64,
    /// Its distinct shown sets, as `@count` counts them: each display's
    /// classical literals, as a set.
    pub shown_sets: u64,
    /// The optimum's cost, for an optimal family with an objective.
    pub cost: Option<Vec<i64>>,
}

/// A run that could not start.
#[derive(Debug)]
pub enum Error {
    /// The batch could not be loaded.
    Corpus(examples::Error),
    /// The profile's deadline plus [`GRACE`] is beyond what the clock can
    /// represent from now.
    Deadline(Duration),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Corpus(error) => write!(f, "corpus refused: {error}"),
            Self::Deadline(deadline) => write!(
                f,
                "a case deadline of {} s is beyond the clock",
                deadline.as_secs()
            ),
        }
    }
}

impl std::error::Error for Error {}

/// A case about to run: its position in the batch, from 1, of `total`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Started<'a> {
    /// The case's position, counted from 1.
    pub position: usize,
    /// The number of cases in the batch.
    pub total: usize,
    /// The case's id.
    pub id: &'a str,
}

/// Run every case of `request`'s batch, telling `progress` of each case as
/// it starts; a case that never starts is not announced, and outcomes are
/// the report's. Cancelling `cancellation` stops the running case at its
/// next poll and starts no other.
///
/// # Errors
/// [`Error::Corpus`] when the batch cannot be loaded; every fault of a case is
/// that case's result.
pub fn run(
    request: &Request,
    cancellation: &Cancellation,
    mut progress: impl FnMut(Started<'_>),
) -> Result<Report, Error> {
    let corpus = examples::load_sources(&request.root, &request.batch, examples::Limits::default())
        .map_err(Error::Corpus)?;
    let profile = Profile::from(corpus.profile());
    if bound(Instant::now(), profile.deadline).is_none() {
        return Err(Error::Deadline(profile.deadline));
    }
    let mut cases = Vec::with_capacity(corpus.cases().len());
    let mut abandoned = false;
    let total = corpus.cases().len();
    for (index, case) in corpus.cases().iter().enumerate() {
        let started = !abandoned && cancellation.poll().is_ok();
        let mut result = CaseResult {
            id: case.id().to_owned(),
            path: case.path().to_owned(),
            files: digests(&corpus, case),
            outcome: Outcome::NotStarted,
            families: Vec::new(),
        };
        if started {
            progress(Started {
                position: index + 1,
                total,
                id: case.id(),
            });
            let input = case::Input::new(&corpus, case);
            let ran = supervise(input, request.threads, profile, cancellation);
            abandoned = ran.outcome == Outcome::Error(Fault::DidNotReturn);
            result.outcome = ran.outcome;
            result.families = ran.families;
        }
        cases.push(result);
    }
    Ok(Report {
        batch: corpus.batch().to_owned(),
        batch_sha256: corpus.batch_sha256().to_owned(),
        index_sha256: corpus.index_sha256().to_owned(),
        runner: request.runner.clone(),
        profile,
        threads: request.threads,
        cancelled: cancellation.poll() == Err(Signal::Cancelled),
        cases,
    })
}

/// Each file `case` reads, the program first, with its digest.
fn digests(corpus: &Corpus<()>, case: &examples::Case<()>) -> Vec<(String, String)> {
    case.transitive_source_paths()
        .iter()
        .filter_map(|path| corpus.files().iter().find(|file| file.path() == path))
        .map(|file| (file.path().to_owned(), file.source_sha256().to_owned()))
        .collect()
}

/// Run one case on its own thread, bounded by its deadline plus [`GRACE`].
fn supervise(
    input: case::Input,
    threads: NonZeroUsize,
    profile: Profile,
    cancellation: &Cancellation,
) -> case::Ran {
    let start = Instant::now();
    // `run` checked the bound at its start; a later start can still pass it.
    let Some((until, wait)) = bound(start, profile.deadline) else {
        return case::Ran::outcome(Outcome::Error(Fault::Deadline));
    };
    let token = cancellation.until(until);
    let (sender, receiver) = mpsc::channel();
    // A counted thread: the calling thread only waits while it runs.
    let thread = zetesis_algebra::threads::spawn(format!("case {}", input.id()), move || {
        let ran = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            case::run(&input, threads, profile, &token, until)
        }));
        // The receiver is gone only once the run has given up on this case.
        let _ = sender.send(ran);
    });
    if let Err(error) = thread {
        return case::Ran::outcome(Outcome::Error(Fault::Thread(error.to_string())));
    }
    match receiver.recv_timeout(wait) {
        Ok(Ok(ran)) => ran,
        Ok(Err(panic)) => case::Ran::outcome(Outcome::Error(Fault::Panic(message(&*panic)))),
        Err(mpsc::RecvTimeoutError::Timeout) => {
            case::Ran::outcome(Outcome::Error(Fault::DidNotReturn))
        }
        Err(mpsc::RecvTimeoutError::Disconnected) => case::Ran::outcome(Outcome::Error(
            Fault::Panic("the case ended without a result".into()),
        )),
    }
}

/// A case's deadline from `start`, and how long to wait for it: `deadline`
/// plus [`GRACE`]. `None` when either is beyond the clock.
fn bound(start: Instant, deadline: Duration) -> Option<(Instant, Duration)> {
    let wait = deadline.checked_add(GRACE)?;
    start.checked_add(wait)?;
    Some((start.checked_add(deadline)?, wait))
}

/// A panic's message, when it has one.
fn message(panic: &(dyn std::any::Any + Send)) -> String {
    panic
        .downcast_ref::<&str>()
        .map(|text| (*text).to_owned())
        .or_else(|| panic.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "a panic without a message".into())
}

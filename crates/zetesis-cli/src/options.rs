use clap::builder::{PossibleValue, PossibleValuesParser, TypedValueParser};
use clap::{Parser, Subcommand};
use std::num::NonZeroUsize;
use std::path::PathBuf;

use crate::{Backend, Grounder, Oracle};

#[cfg(any(target_os = "linux", test))]
mod cgroup;
mod values;

#[cfg(test)]
mod tests;

/// Commands that do not read an answer-set program.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Subcommand)]
pub enum Command {
    /// List compiled GPU APIs and detected adapters with their capabilities.
    Devices,
}

/// CLI configuration using the shared ordinary resource policy.
#[derive(Clone, Debug, Parser)]
#[command(
    name = "zetesis",
    version,
    disable_help_flag = true,
    arg(clap::Arg::new("help").short('h').long("help").global(true).action(clap::ArgAction::HelpShort).help("Show everyday solving options")),
    arg(clap::Arg::new("help-all").long("help-all").global(true).action(clap::ArgAction::HelpLong).help("Show all execution and output options")),
    args_conflicts_with_subcommands = true,
    about = "An answer-set solver"
)]
#[non_exhaustive]
pub struct Options {
    /// Statistics presentation selected by the invocation adapter.
    /// Legacy library/parser callers retain the line-oriented record view.
    #[arg(skip)]
    pub statistics_view: crate::StatisticsView,
    /// Read an explicit versioned benchmark request for a bounded GPU residual sample artifact.
    #[arg(long, value_name = "FILE", hide_short_help = true)]
    pub residual_evidence_request: Option<PathBuf>,
    /// Optional device inventory command; no source input is read for it.
    #[command(subcommand)]
    pub command: Option<Command>,
    /// First original input file, or `-` alone for standard input.
    #[arg(default_value = "-", value_name = "FILE")]
    pub input: PathBuf,
    /// Additional original input files, in argument order.
    ///
    /// Standard input
    /// cannot be combined with file roots in this source-bundle profile.
    #[arg(value_name = "FILE")]
    pub additional_inputs: Vec<PathBuf>,
    /// Give a program constant a value, as clingo's `-c`; repeatable.
    ///
    /// The value replaces every `#const NAME = ...` of the program and
    /// defines NAME when the program has none. It is one term without
    /// variables, such as `10`, `a`, `"text"`, `(1,b)` or `m+1`, and may name
    /// other constants. Each name may be given once.
    #[arg(short = 'c', long = "const", value_name = "NAME=VALUE")]
    pub constants: Vec<String>,
    /// Execution backend: cpu (the default) or gpu.
    // clap lists an argument's possible values in both helps or hides them from
    // both, and the everyday help must not offer `metal` or `vulkan`; so the
    // values are hidden and the full help lists them by hand, from the backend
    // vocabulary. The long help replaces the help, so it restates the summary
    // line above.
    #[arg(long, value_parser = zetesis_backend::BackendParser, default_value = "cpu", hide_possible_values = true, long_help = backend_long_help())]
    pub backend: Backend,
    /// Grounding mode, independent of execution backend.
    ///
    /// `eager` instantiates every rule before solving. `lazy` instantiates on
    /// demand: a producer core checked by the selected backend. Integrity
    /// constraints whose instances fit in the formula's share of the memory
    /// allowance are grounded with that core; only the rest are streamed on the
    /// host, which saves memory but joins them again in every search region.
    /// Terminal definitions (derived predicates nothing reads) can be
    /// reconstructed per answer.
    /// Objectives require complete constraint checks before scoring and disable
    /// terminal deferral. Table joins are refused. `auto` instantiates an eager
    /// base and defers terminal definitions; it never streams constraints.
    /// Resource allowances still apply.
    #[arg(long, value_parser = grounder_parser(), default_value = "auto")]
    pub grounder: Grounder,
    /// Positive joins during eager formula grounding.
    ///
    /// Table reuses support masks for eligible flat patterns. Support-growth
    /// rounds retain indexed joins. Preparation consumes the configured support
    /// storage and records grounding work.
    #[arg(long, value_parser = formula_joins_parser(), default_value = "indexed", hide_short_help = true)]
    pub formula_joins: zetesis_themelios::JoinStrategy,
    /// Advanced oracle selection. Auto preserves answer-set semantics while
    /// selecting an applicable reduct procedure. Explicit hardware and grounder
    /// requests are always honored or refused.
    #[arg(long, value_parser = oracle_parser(), default_value = "auto", hide_short_help = true)]
    pub oracle: Oracle,
    /// Print grounding, solving and execution statistics on stderr.
    ///
    /// Report version, settings, completion, available counters and total driver
    /// elapsed time on stderr. Answer-set output on stdout is unchanged.
    #[arg(long)]
    pub stats: bool,
    /// Stream a versioned JSON document with full models, shown channels and coverage.
    #[arg(long)]
    pub json: bool,
    /// Print only the complete number of answer sets, or all optimal ties.
    ///
    /// Counts full answer identities independently of #show and #project.
    /// Interrupted or failed searches print no count. Accept the total only on
    /// successful exit; output can fail after writing bytes. Statistics remain on stderr.
    #[arg(long, conflicts_with_all = ["json", "models"])]
    pub count: bool,
    /// Style human headings and solve metadata.
    ///
    /// Auto follows each stream's terminal capability, `NO_COLOR` and `TERM`.
    /// JSON is always plain.
    #[arg(long, value_enum, default_value_t)]
    pub color: crate::ColorMode,
    /// Cooperative process deadline after input loading: seconds, or a whole number with s, m or h.
    ///
    /// Zero requests an immediate stop. No deadline is imposed when omitted.
    /// Checked work boundaries observe the deadline as they observe
    /// cancellation, reading the clock once every 64 polls on each thread; no
    /// thread is started for it. Blocking source I/O,
    /// frontend operations and a running GPU kernel cannot be preempted.
    /// Library callers supply their own Cancellation instead of this process option.
    #[arg(long, value_name = "DURATION", value_parser = values::seconds)]
    pub time_limit: Option<u64>,
    /// Memory allowance in bytes, or a whole number with KiB, MiB, GiB or TiB.
    ///
    /// Bounds named capacities during input, grounding, solving and publication;
    /// it is not a resident-memory limit. The default is half of the memory
    /// available to the process: physical memory, or on Linux the memory limit
    /// of its control group when that is lower; two gibibytes when the host
    /// does not report it.
    #[arg(long, visible_alias = "memory-budget", value_name = "SIZE", value_parser = zetesis_backend::parse_memory, default_value_t = host_memory_allowance(), hide_default_value = true, hide_short_help = true)]
    pub memory: u64,
    /// Maximum models to display; 0 requests all.
    ///
    /// Without objectives this stops
    /// search early. Optimization seeks exhaustion and then displays this many
    /// tied optima; interrupted runs may display incumbents without proving an optimum.
    #[arg(long, default_value_t = crate::SolveConfig::DEFAULT.models, display_order = 0)]
    pub models: usize,
    /// Host threads; auto uses available parallelism, falling back to one.
    ///
    /// A hard cap: at most this many solver threads run at once, the main
    /// thread included, across grounding, search and completion. A GPU
    /// backend may add its device-discovery thread and the driver's threads.
    ///
    /// The shared policy assigns worker and scratch capacity within the memory
    /// allowance. Parallel answer order can vary; the answer-set family does not.
    #[arg(long = "threads", visible_alias = "workers", value_name = "auto|N", value_parser = zetesis_backend::parse_threads, default_value = "auto")]
    pub workers: NonZeroUsize,
    /// Disable every learned-row source. Answers are unchanged; only pruning
    /// is lost. Measurement use.
    #[arg(
        long = "disable-learning",
        hide = true,
        default_value = "false",
        default_missing_value = "true",
        num_args = 0,
        value_parser = parse_hidden_disable
    )]
    pub disable_learning: HiddenDisable,
    /// How a refuted region's decided literals are reduced to a core.
    /// Measurement use; the default records a full decided-literal core.
    #[arg(
        long = "learning-conflict-core",
        value_parser = conflict_core_parser(),
        default_value = "full",
        hide = true
    )]
    pub learning_conflict_core: zetesis_ferraris::ConflictCore,
    /// Optional Used-core event allowance in bytes; required explicitly with
    /// Used. Zero declines explanation capture. Not a process RSS limit.
    #[arg(
        long = "learning-conflict-event-bytes",
        hide = true,
        value_name = "BYTES",
        required_if_eq("learning_conflict_core", "used")
    )]
    pub learning_conflict_event_bytes: Option<u64>,
    /// Disable the refuted-region conflict source. Measurement use.
    #[arg(
        long = "disable-conflict-learning",
        hide = true,
        default_value = "false",
        default_missing_value = "true",
        num_args = 0,
        value_parser = parse_hidden_disable
    )]
    pub disable_conflict_learning: HiddenDisable,
    /// Disable the objective-bound source. Measurement use.
    #[arg(
        long = "disable-bound-learning",
        hide = true,
        default_value = "false",
        default_missing_value = "true",
        num_args = 0,
        value_parser = parse_hidden_disable
    )]
    pub disable_bound_learning: HiddenDisable,
    /// Keep attempt caps at the default 256 even when the memory allowance
    /// would raise them. Tier and store row caps still follow the allowance.
    /// Measurement use.
    #[arg(
        long = "no-learning-attempt-scaling",
        hide = true,
        default_value = "false",
        default_missing_value = "true",
        num_args = 0,
        value_parser = parse_hidden_disable
    )]
    pub no_learning_attempt_scaling: HiddenDisable,
}

/// Presence of a hidden measurement disable flag. The flag takes no value:
/// omitted leaves the ordinary policy in force, and present turns it off.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HiddenDisable {
    set: bool,
}

impl HiddenDisable {
    /// The flag was not given.
    pub const UNSET: Self = Self { set: false };

    /// Whether the flag was present.
    #[must_use]
    pub const fn is_set(self) -> bool {
        self.set
    }
}

impl std::fmt::Display for HiddenDisable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(if self.set { "true" } else { "false" })
    }
}

fn parse_hidden_disable(value: &str) -> Result<HiddenDisable, String> {
    match value {
        "true" => Ok(HiddenDisable { set: true }),
        "false" => Ok(HiddenDisable { set: false }),
        other => Err(format!("unexpected value {other}")),
    }
}

/// The full help's account of `--backend`: every value with its meaning, in the
/// vocabulary's order, so that each API's scope and limits are stated where the
/// expert values are offered.
fn backend_long_help() -> String {
    let values: Vec<String> = Backend::ALL
        .into_iter()
        .map(|backend| format!("  {:<7} {}", backend.label(), backend.help()))
        .collect();
    format!(
        "Execution backend: cpu (the default) or gpu.\n\nValues:\n{}\n\n\
         An unavailable GPU fails; device failure does not silently retry on CPU.",
        values.join("\n")
    )
}

/// The memory available to the process in bytes, read once per process on
/// first use. Building the command uses it, since the default allowance
/// derives from it, so every invocation reads it, even one with an explicit
/// `--memory`; a caller that builds `Options` itself first reads it when the
/// statistics header prints it. The header prints this same reading, the one
/// any default allowance came from.
pub(crate) fn host_memory() -> Option<u64> {
    static HOST_MEMORY: std::sync::OnceLock<Option<u64>> = std::sync::OnceLock::new();
    *HOST_MEMORY.get_or_init(read_host_memory)
}

/// The memory available to the process in bytes, from the files Linux keeps.
#[cfg(target_os = "linux")]
fn read_host_memory() -> Option<u64> {
    available_memory(|path| std::fs::read_to_string(path).ok())
}

/// The memory available to the process in bytes, where `read` returns a file's
/// text: the host's physical memory from `/proc/meminfo`, lowered to the memory
/// limit of the process's control group when one is set, since inside a
/// container the host's figure is not the memory the process may use. Without
/// `/proc/meminfo` there is no reading, whatever a group states: a group's value
/// alone can be version 1's "unlimited", which only the comparison with
/// physical memory renders harmless.
#[cfg(any(target_os = "linux", test))]
fn available_memory(read: impl Fn(&std::path::Path) -> Option<String>) -> Option<u64> {
    let physical = memory_total(&read(std::path::Path::new("/proc/meminfo"))?)?;
    let limit = read(std::path::Path::new("/proc/self/cgroup"))
        .and_then(|groups| cgroup::memory_limit(&groups, &read));
    Some(limit.map_or(physical, |limit| limit.min(physical)))
}

/// Physical memory in bytes from the text of `/proc/meminfo`.
#[cfg(any(target_os = "linux", test))]
fn memory_total(meminfo: &str) -> Option<u64> {
    let kibibytes: u64 = meminfo
        .lines()
        .find_map(|line| line.strip_prefix("MemTotal:"))?
        .split_whitespace()
        .next()?
        .parse()
        .ok()?;
    kibibytes.checked_mul(1024)
}

/// The host's physical memory in bytes, from the kernel's `hw.memsize`
/// through one `sysctlbyname` call. macOS reports physical memory only through
/// system interfaces (`sysctl`, or Mach's `host_info`), each a foreign call;
/// this is the one in zetesis's own source, and it starts no process. The
/// kernel writes at most the eight bytes it is given and stores how many it
/// wrote; anything but a complete eight-byte reading is no reading.
#[cfg(target_os = "macos")]
#[expect(
    unsafe_code,
    reason = "macOS reports physical memory only through system interfaces: one sysctlbyname call into a fixed eight-byte buffer"
)]
fn read_host_memory() -> Option<u64> {
    use std::ffi::{c_char, c_int, c_void};
    unsafe extern "C" {
        fn sysctlbyname(
            name: *const c_char,
            oldp: *mut c_void,
            oldlenp: *mut usize,
            newp: *mut c_void,
            newlen: usize,
        ) -> c_int;
    }
    let mut memory = 0_u64;
    let mut length = size_of::<u64>();
    // SAFETY: the declaration matches sysctlbyname(3), `int sysctlbyname(const
    // char *name, void *oldp, size_t *oldlenp, void *newp, size_t newlen)`, with
    // `usize` for `size_t`. The name is a NUL-terminated string; `oldp` points
    // to `memory`, whose size `length` states, so the kernel writes at most
    // those eight bytes and stores the count it wrote in `length`; with a null
    // `newp` and a zero `newlen` nothing is set.
    let status = unsafe {
        sysctlbyname(
            c"hw.memsize".as_ptr(),
            (&raw mut memory).cast(),
            &raw mut length,
            std::ptr::null_mut(),
            0,
        )
    };
    (status == 0 && length == size_of::<u64>()).then_some(memory)
}

/// The host does not report its physical memory on this platform.
#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn read_host_memory() -> Option<u64> {
    None
}

/// The default allowance: half of the memory available to the process, or
/// the reference when the host does not report it.
fn host_memory_allowance() -> u64 {
    allowance(host_memory())
}

/// Half of `available` memory whenever there is a reading, so that the
/// allowance stays within what the process may use, a container's limit
/// included; the reference without one.
fn allowance(available: Option<u64>) -> u64 {
    available.map_or(crate::SolveConfig::REFERENCE_MEMORY, |memory| memory / 2)
}

impl Options {
    /// The checked `--const` bindings, applied to every source this
    /// invocation admits.
    ///
    /// # Errors
    /// Refuses a malformed definition or a name given twice.
    pub fn constant_bindings(
        &self,
    ) -> Result<zetesis_themelios::ConstantBindings, crate::RunError> {
        zetesis_themelios::ConstantBindings::parse(
            self.constants.iter().map(String::as_str),
            self.resources().admission_options(),
        )
        .map_err(|error| crate::RunError::Constants(Box::new(error)))
    }

    /// The same ordinary resource policy used by the library engine.
    #[must_use]
    pub fn resources(&self) -> zetesis_solve::Resources {
        zetesis_solve::Resources::new(self.memory, self.workers)
    }
}

impl From<&Options> for crate::SolveConfig {
    fn from(options: &Options) -> Self {
        Self {
            backend: options.backend,
            grounder: options.grounder,
            oracle: options.oracle,
            stats: options.stats,
            models: options.models,
            learning: !options.disable_learning.is_set(),
            conflict_core: options.learning_conflict_core,
            conflict_event_bytes: options.learning_conflict_event_bytes.unwrap_or(0),
            conflict_learning: if options.disable_conflict_learning.is_set() {
                zetesis_solve::LearningSwitch::Disabled
            } else {
                zetesis_solve::LearningSwitch::Enabled
            },
            bound_learning: if options.disable_bound_learning.is_set() {
                zetesis_solve::LearningSwitch::Disabled
            } else {
                zetesis_solve::LearningSwitch::Enabled
            },
            scale_learning_attempts: if options.no_learning_attempt_scaling.is_set() {
                zetesis_solve::LearningSwitch::Disabled
            } else {
                zetesis_solve::LearningSwitch::Enabled
            },
            ..options.resources().solve_config()
        }
    }
}

// The CLI owns each spelling/help mapping, while the parsed values remain the
// library's policies. Clap validates against the same table before mapping, so
// every accepted value has a typed entry. Case-insensitive lookup is safe here:
// PossibleValuesParser already enforces the argument's case-sensitivity policy.
fn policy_parser<T: Clone + Send + Sync + 'static, const N: usize>(
    choices: [(T, PossibleValue); N],
) -> impl TypedValueParser<Value = T> {
    PossibleValuesParser::new(choices.iter().map(|(_, value)| value.clone())).map(move |value| {
        choices
            .iter()
            .find(|(_, possible)| possible.matches(&value, true))
            .expect("clap validated this value against the same choice table")
            .0
            .clone()
    })
}

fn grounder_parser() -> impl TypedValueParser<Value = Grounder> {
    policy_parser([
        (Grounder::Auto, PossibleValue::new(Grounder::Auto.label()).help("Instantiate an eager base and defer terminal definitions, independently of hardware. Never streams constraints.")),
        (Grounder::Lazy, PossibleValue::new(Grounder::Lazy.label()).help("Ground an eager producer core with the constraints that fit the formula's memory share, stream the rest and reconstruct terminal definitions per answer.")),
        (Grounder::Eager, PossibleValue::new(Grounder::Eager.label()).help("Instantiate every formula before checking on CPU or GPU.")),
    ])
}

fn formula_joins_parser() -> impl TypedValueParser<Value = zetesis_themelios::JoinStrategy> {
    use zetesis_themelios::JoinStrategy;
    policy_parser([
        (
            JoinStrategy::Indexed,
            PossibleValue::new("indexed").help("Probe the shortest matching value posting."),
        ),
        (
            JoinStrategy::Table,
            PossibleValue::new("table")
                .help("Reuse finite-table masks over completed possible support."),
        ),
    ])
}

fn conflict_core_parser() -> impl TypedValueParser<Value = zetesis_ferraris::ConflictCore> {
    use zetesis_ferraris::ConflictCore;
    policy_parser([
        (
            ConflictCore::Off,
            PossibleValue::new("off").help("Skip conflict and objective-bound core capture."),
        ),
        (
            ConflictCore::Used,
            PossibleValue::new("used")
                .help("Retain the input decisions used by a fresh original-theory contradiction."),
        ),
        (
            ConflictCore::Full,
            PossibleValue::new("full").help("Record every decided literal of a refuted region."),
        ),
        (
            ConflictCore::Minimized,
            PossibleValue::new("minimized")
                .help("Drop decided literals a fresh carrier narrowing still refutes without."),
        ),
    ])
}

fn oracle_parser() -> impl TypedValueParser<Value = Oracle> {
    policy_parser([
        (
            Oracle::Auto,
            PossibleValue::new(Oracle::Auto.label())
                .help("Select checked tight support or general reduct checking."),
        ),
        (
            Oracle::Countermodel,
            PossibleValue::new(Oracle::Countermodel.label()).help(
                "Require eager Ferraris search: CPU, or GPU propagation with exact CPU residuals.",
            ),
        ),
    ])
}

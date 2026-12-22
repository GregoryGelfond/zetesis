//! Resident original formulas and candidate-local frozen constraint propagation.

mod device;
mod packing;
mod preparation;
mod profile;
mod node_kernel;
mod transport;

use std::time::Duration;

pub use device::{GpuFormulaOracle, PreparedFormulaSubmission};
pub use node_kernel::BinaryNodeKernel;
pub use profile::GpuFormulaProfile;
pub(crate) use profile::check_limits;

/// Bounds for one resident finite-formula propagation dispatch.
#[derive(Clone, Copy, Debug)]
pub struct FormulaLimits {
    /// Maximum candidate worlds, additionally bounded by device dispatch limits.
    pub max_candidates: usize,
    /// Conservative authored graph, transport, host packing and result bytes.
    /// Cold preparation bounds its numeric-row directory before allocating it,
    /// then admits a minimum envelope, followed by the complete
    /// schedule and actual retained node/root upload-vector element capacities.
    /// These staging buffers coexist with device copies during upload and are
    /// released afterward. The directory is charged by capacity and released once
    /// node packing finishes. Candidate upload scratch is retained only for an
    /// unchanged subject and batch shape, and charged by actual element capacity.
    /// Before submission, the host admits the decoded result vector's actual
    /// capacity, mask storage for every candidate and space to construct one
    /// region at a time.
    /// Caller-owned inputs, allocator overhead and driver-private allocations
    /// or deferred retirement are excluded; this is not an RSS bound.
    pub max_batch_bytes: u64,
    /// Maximum complete propagation sweeps per candidate. At zero, a candidate
    /// that satisfies the original theory returns a round-limit residual.
    pub max_rounds: u32,
    /// Maximum charged device work per candidate. Formula setup reserves
    /// `2*nodes+edges+atoms+roots+levels` for two node walks, all child occurrences, semantic-atom
    /// initialization, root visits and dependency-level synchronization.
    /// Result projection reserves another `atoms + 2*ceil(atoms/32)` units for
    /// one classification per atom and two mask stores per word. A terminal
    /// result skips classification and reports only the stores from this allowance.
    /// Pure chains and empty graphs select serial truth and charge zero levels;
    /// other DAGs charge their number of occupied dependency levels.
    /// Leaf nodes are visited but need no separate domain initialization store.
    /// A sweep reserves `9*nodes+2*edges+atoms+65+levels` units, including eight possible gate
    /// truth-table rows per binary node, two native operand walks, the dependency-level walk and
    /// a constant 65 for one strict-subset reduction, merging the invocations' summaries and
    /// applying one projection, whatever the workgroup size. Let `T=48*n+32`
    /// for a weighted row's `n` condition occurrences and let `g` count its live
    /// guards. Fresh setup reserves `min(g*T, T+H)` once per such source row,
    /// where `H=4*g+(64*g+8 if g>1, otherwise0)` is the existing guard allowance.
    /// The original truth pass still executes; setup retains its legacy checked
    /// overflow boundary before applying the row-sharing discount. Each sweep
    /// reserves `T+H` once per live weighted source row.
    /// Original and frozen extrema retain `24*n+16` per live guard. Repeated
    /// conditions and every live guard retain their occurrences; only statically
    /// constant guards carry no numeric row charge. These conservative four-limb
    /// policy units are not raw GPU instructions.
    /// Inactive nodes still consume their allowance.
    /// Opt-in changed-dependency execution additionally charges `2*W` setup
    /// and `W+nodes+4*variables+6*incidences` per sweep, where `W` is the
    /// ceiling of `nodes/32`. This bounds two-bit domain shrink events, their
    /// incident gate visits, active-word reads and generation clears. Each node
    /// is visited at most once per sweep; skipped gates and dependency levels
    /// do not earn a smaller charge. A smaller allowance can select dense execution.
    /// Incremental group reduction additionally reserves `4*nodes+6*group_edges+3*groups`
    /// setup units and `14*incidences+4*nodes` per sweep, covering initialized
    /// occurrence counts and uniquely removed-bit notifications. It retains
    /// the scanned-group allowance; it does not report actual active work.
    /// If this optional envelope cannot fit, groups retain direct scans.
    /// A budget below mandatory setup is refused before dispatch.
    pub max_work_per_candidate: u32,
    /// Maximum host wait for submitted work; not GPU preemption or a deadline
    /// for device initialization, compilation, allocation or error-scope drains.
    /// Must be positive for a nonempty batch; empty batches perform no wait.
    pub timeout: Duration,
}
impl Default for FormulaLimits {
    fn default() -> Self {
        Self {
            max_candidates: 1024,
            max_batch_bytes: 128 * 1024 * 1024,
            max_rounds: 64,
            max_work_per_candidate: 100_000_000,
            timeout: Duration::from_secs(30),
        }
    }
}

/// Why propagation leaves the exact proper-subset query unresolved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResidualReason {
    /// A full no-change sweep left unknowns or a satisfiable query. Quiescence
    /// never proves stability or the existence of a proper-subset witness.
    FixedPoint,
    /// The configured complete-sweep ceiling was reached.
    RoundLimit,
    /// The next full sweep would exceed charged work.
    WorkLimit,
}

/// A partial decision about the original candidate and its frozen reduct.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FormulaVerdict {
    /// The candidate violates an original asserted root.
    NotModel,
    /// Original roots hold, and sound propagation refutes every proper subset.
    NoProperSubset,
    /// Original roots hold. The returned region contains the remaining proper-subset queries.
    Residual(
        ResidualReason,
        zetesis_algebra::partial_interpretation::PartialInterpretation,
    ),
}

/// Charged work and completed sweeps for one candidate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FormulaStatistics {
    /// Performed setup and output projection plus the charge for completed sweeps.
    pub work: u32,
    /// Full cooperative propagation sweeps completed.
    pub rounds: u32,
}

/// Validated result for one candidate, preserving input order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormulaCheck {
    verdict: FormulaVerdict,
    statistics: FormulaStatistics,
}
impl FormulaCheck {
    /// Logical or residual result. No fixed-point result implies stability.
    #[must_use]
    pub const fn verdict(&self) -> &FormulaVerdict {
        &self.verdict
    }
    /// Move the authenticated outcome and any residual root into host completion.
    #[must_use]
    pub fn into_verdict(self) -> FormulaVerdict {
        self.verdict
    }
    /// Per-candidate propagation accounting.
    #[must_use]
    pub const fn statistics(&self) -> FormulaStatistics {
        self.statistics
    }
}

/// Residency and allocation diagnostics for a successful nonempty batch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct FormulaBatchStats {
    /// Actual gate scheduling after optional storage/work admission. This can
    /// be dense even when the profile requests changed dependencies.
    pub propagation: crate::GpuPropagation,
    /// Whether this call uploaded a different immutable Theory instance.
    pub theory_uploaded: bool,
    /// Whether this call allocated its exact candidate-count transport shape.
    pub transport_allocated: bool,
    /// Requested immutable node and root buffer bytes, including padding.
    /// The root buffer also holds the dependency schedule when levels are used.
    pub resident_theory_bytes: u64,
    /// Requested parameters, candidates, masks, domains, results and readback.
    pub resident_transport_bytes: u64,
    /// Conservative authored allocation sum checked against the batch ceiling.
    pub accounted_bytes: u64,
    /// The workgroup size dispatched, in invocations per candidate: the fixed
    /// size, or the size the theory's dependency schedule fits.
    pub workgroup_size: u32,
}

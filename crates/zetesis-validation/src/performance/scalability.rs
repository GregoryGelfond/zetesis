//! Maintained authored fixtures and a finite worker-scaling population.
//!
//! Parametric fixtures use the reviewed scalability manifest; fixed fixtures
//! carry their reviewed source digests and typed display contracts here. Workload
//! identities retain the actual contract and original/derived source hashes.
//! This is authored evidence, not upstream corpus-cleaning provenance or a
//! generated-family proof.

use std::{
    num::{NonZeroU64, NonZeroUsize},
    path::Path,
};

use serde::Deserialize;

use super::{
    Error, Limits,
    matrix::{self, AuthoredProgram, ConstantAmendment, Workload, WorkloadLimits},
};
use crate::{
    answers::native_json,
    examples,
    selected::{FormulaJoins, NativeExecution},
};

/// Per-invocation capture and decoding bytes for the maintained population.
/// Larger caller ceilings remain in force. This bounds measurement input, not
/// solver work, answer counts or memory.
pub const CAPTURE_BYTES: usize = 16 * 1024 * 1024;

/// Full atom occurrences accepted across one complete native report.
pub const NATIVE_ATOMS: usize = 4 * 1024 * 1024;

/// Value-node occurrences accepted across one complete native report.
pub const NATIVE_VALUE_NODES: usize = 8 * 1024 * 1024;

/// Raise per-invocation capture and reference-decoding ceilings for the entire
/// maintained population. Preserve larger caller ceilings, timeouts, campaign
/// capture/publication budgets and all solver profiles. Matrix execution honors
/// the resulting request exactly; these presets are an explicit caller choice.
#[must_use]
pub fn limits(mut base: Limits) -> Limits {
    base.process.max_output_bytes = base.process.max_output_bytes.max(CAPTURE_BYTES);
    base.answers.max_input_bytes = base.answers.max_input_bytes.max(CAPTURE_BYTES);
    base
}

/// Native normalization ceilings for the entire maintained population.
///
/// Compact schema-2 reports still charge full atom and value-node occurrences
/// when a record reuses the atom table. The population includes complete reports
/// with more than two million atoms and four million value nodes. Preserve
/// larger caller ceilings and the independent per-value construction limits.
/// The matrix report retains every resulting normalization ceiling.
#[must_use]
pub fn native_answers(mut base: native_json::Limits) -> native_json::Limits {
    base.report.max_input_bytes = base.report.max_input_bytes.max(CAPTURE_BYTES);
    base.max_atoms = base.max_atoms.max(NATIVE_ATOMS);
    base.max_value_nodes = base.max_value_nodes.max(NATIVE_VALUE_NODES);
    base
}

/// The scalability manifest: reviewed metadata for the default scalability
/// fixtures, relative to the repository root.
pub const MANIFEST_PATH: &str = "examples/scalability/manifest.json";
/// SHA-256 of [`MANIFEST_PATH`].
pub const MANIFEST_SHA256: &str =
    "837e4b4fa063da9dc99413954ed08528c500f1d0827081649da0c04eaaecdf7a";

/// The clingo release the sealed scalability manifest records.
///
/// It is that manifest's history, sealed by [`MANIFEST_SHA256`], and does not
/// follow the oracle's pin in `validation/clingo-version`.
const REFERENCE_TOOLCHAIN: &str = "clingo version 5.8.2";

pub(crate) const SUDOKU_SHA256: &str =
    "9ee5cb65a0ad7e563af9378a46e04b3a19762850ce7cb476ad7d9adbe27466ef";
pub(crate) const EINSTEIN_SHA256: &str =
    "d142a0b2f515954e6d4bbceeebac7f25f87f040ebc72897049c666dd9db1652b";
/// The Sudoku workload's entry, relative to the repository root.
pub(crate) const SUDOKU_ENTRY: &str = "corpus/standalone/sudoku/variant-01.lp";
/// The optional Einstein workload's entry, relative to the repository root.
pub(crate) const EINSTEIN_ENTRY: &str = "corpus/standalone/einstein-riddle/variant-01.lp";

/// One step of the suite, in its order; the optional Einstein case follows.
pub(crate) enum Step {
    /// The scalability manifest's fixture at this position, at each size of
    /// its scaling constant.
    Scaled {
        fixture: usize,
        sizes: &'static [i32],
    },
    /// An unchanged correctness case.
    Original(super::Case),
    /// The authored Sudoku grid.
    Sudoku,
}

/// The suite's twenty required workloads, in order.
pub(crate) const STEPS: [Step; 10] = [
    Step::Scaled {
        fixture: 0,
        sizes: &[8, 9, 10],
    },
    Step::Scaled {
        fixture: 1,
        sizes: &[5, 6, 7],
    },
    Step::Scaled {
        fixture: 2,
        sizes: &[5, 6, 8],
    },
    Step::Scaled {
        fixture: 3,
        sizes: &[8],
    },
    Step::Original(super::Case::Queens02),
    Step::Original(super::Case::Send),
    Step::Original(super::Case::TaskAllocation),
    Step::Sudoku,
    Step::Scaled {
        fixture: 4,
        sizes: &[30, 100, 300],
    },
    Step::Scaled {
        fixture: 5,
        sizes: &[12, 20, 30],
    },
];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    schema_version: u32,
    description: String,
    reference_toolchain: String,
    cases: Vec<Fixture>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Fixture {
    path: String,
    scaling_constant: String,
    default_value: i32,
    contract: examples::Contract,
    source_sha256: String,
}

/// Whether `toolchain` is [`REFERENCE_TOOLCHAIN`].
fn sealed_reference_toolchain(toolchain: &str) -> bool {
    toolchain == REFERENCE_TOOLCHAIN
}

/// Whether `manifest` is outside the reviewed scalability manifest contract.
fn unsupported(manifest: &Manifest) -> bool {
    manifest.schema_version != 1
        || manifest.description.is_empty()
        || !sealed_reference_toolchain(&manifest.reference_toolchain)
        || manifest.cases.len() != 6
}

fn fixtures(root: &Path, limits: WorkloadLimits) -> Result<Vec<Fixture>, Error> {
    let root = examples::Files::canonical(root).map_err(Error::Corpus)?;
    let path = examples::Files::confined(&root, MANIFEST_PATH).map_err(Error::Corpus)?;
    let bytes = examples::Files::read(
        &path,
        limits.metadata_bytes,
        examples::Resource::ManifestBytes,
    )
    .map_err(Error::Corpus)?;
    examples::Files::digest(MANIFEST_PATH, &bytes, MANIFEST_SHA256).map_err(Error::Corpus)?;
    let manifest: Manifest = serde_json::from_slice(&bytes)
        .map_err(|error| Error::Corpus(examples::Error::Json(error)))?;
    if unsupported(&manifest) {
        return Err(Error::Configuration("unsupported scalability manifest"));
    }
    Ok(manifest.cases)
}

fn workload(
    root: &Path,
    fixture: &Fixture,
    size: i32,
    limits: WorkloadLimits,
) -> Result<Workload, Error> {
    let entry = &fixture.path;
    let amendment = ConstantAmendment {
        source_path: entry,
        name: &fixture.scaling_constant,
        expected: fixture.default_value,
        replacement: size,
    };
    Workload::authored(
        AuthoredProgram {
            root,
            entry,
            sha256: &fixture.source_sha256,
            contract: &fixture.contract,
        },
        if size == fixture.default_value {
            &[]
        } else {
            std::slice::from_ref(&amendment)
        },
        limits,
    )
}

/// Admit the reviewed parametric programs at their default sizes, with
/// their original complete-family contracts.
/// `root` is the repository root.
///
/// # Errors
/// Refuses changed metadata/sources, unsupported syntax or admission limits.
pub fn defaults(root: &Path, limits: WorkloadLimits) -> Result<Vec<Workload>, Error> {
    fixtures(root, limits)?
        .iter()
        .map(|fixture| workload(root, fixture, fixture.default_value, limits))
        .collect()
}

/// Admit the authored Sudoku fixture with its unique complete grid display.
/// Eight given digits per row make this a grounding and language workload,
/// not a difficult Sudoku search instance. `root` is the repository root.
///
/// # Errors
/// Refuses changed source bytes, unsupported syntax or admission limits.
pub fn sudoku(root: &Path, limits: WorkloadLimits) -> Result<Workload, Error> {
    let grid = (1..=9)
        .flat_map(|row| {
            (1..=9).map(move |column| {
                let digit = ((row - 1) * 3 + (row - 1) / 3 + column - 1) % 9 + 1;
                format!("digit({row},{column},{digit})")
            })
        })
        .collect();
    let contract = examples::Contract::complete_family(NonZeroU64::MIN)
        .with_witnesses(vec![grid])
        .map_err(Error::Corpus)?;
    Workload::authored(
        AuthoredProgram {
            root,
            entry: SUDOKU_ENTRY,
            sha256: SUDOKU_SHA256,
            contract: &contract,
        },
        &[],
        limits,
    )
}

/// Admit the unchanged Einstein riddle with its unique five-house display.
///
/// # Errors
/// Refuses changed source bytes, unsupported syntax or admission limits.
pub fn einstein(root: &Path, limits: WorkloadLimits) -> Result<Workload, Error> {
    let witness = [
        r#"solution(1,"Yellow","The Norwegian","Fox","Water","Kools")"#,
        r#"solution(2,"Blue","The Ukrainian","Horse","Tea","Chesterfields")"#,
        r#"solution(3,"Red","The Englishman","Snail","Milk","Old Gold")"#,
        r#"solution(4,"Ivory","The Spaniard","Dog","Orange Juice","Lucky Strikes")"#,
        r#"solution(5,"Green","The Japanese","Zebra","Coffee","Parliaments")"#,
    ]
    .map(str::to_owned)
    .to_vec();
    let contract = examples::Contract::complete_family(NonZeroU64::MIN)
        .with_witnesses(vec![witness])
        .map_err(Error::Corpus)?;
    Workload::authored(
        AuthoredProgram {
            root,
            entry: EINSTEIN_ENTRY,
            sha256: EINSTEIN_SHA256,
            contract: &contract,
        },
        &[],
        limits,
    )
}

/// Queens at n=8/9/10, pigeonhole at h=5/6/7 and Mastermind at colors=5/6/8,
/// nested Mastermind at colors=8, followed by unchanged queens variant 02,
/// SEND+MORE=MONEY, task allocation and the authored Sudoku grid.
/// Prime sieve at n=30/100/300 and subset sum at n=12/20/30 follow these fourteen
/// workloads. Einstein is an optional twenty-first case. Amended sizes are
/// qualified against a complete reference enumeration.
///
/// # Errors
/// Refuses fixture/corpus identity changes and checked-amendment limits.
pub fn workloads(
    corpus: &examples::Corpus,
    root: &Path,
    include_einstein: bool,
    limits: WorkloadLimits,
) -> Result<Vec<Workload>, Error> {
    let fixtures = fixtures(root, limits)?;
    let mut result = Vec::with_capacity(21);
    for step in &STEPS {
        match step {
            Step::Scaled { fixture, sizes } => {
                let fixture = fixtures
                    .get(*fixture)
                    .ok_or(Error::Configuration("unsupported scalability manifest"))?;
                for &size in *sizes {
                    result.push(workload(root, fixture, size, limits)?);
                }
            }
            Step::Original(case) => {
                result.push(Workload::original(corpus, case.path(), limits)?);
            }
            Step::Sudoku => result.push(sudoku(root, limits)?),
        }
    }
    if include_einstein {
        result.push(einstein(root, limits)?);
    }
    Ok(result)
}

/// CPU eager/indexed region search at 1, 2, 4, 8 and 14 threads under the
/// ordinary resource policy. An explicit memory allowance is retained in every profile.
#[must_use]
pub fn profiles(memory_bytes: Option<u64>) -> Vec<NativeExecution> {
    const WORKERS: [NonZeroUsize; 5] = [
        NonZeroUsize::MIN,
        NonZeroUsize::new(2).unwrap(),
        NonZeroUsize::new(4).unwrap(),
        NonZeroUsize::new(8).unwrap(),
        NonZeroUsize::new(14).unwrap(),
    ];
    WORKERS
        .map(|workers| NativeExecution {
            threads: workers,
            formula_joins: Some(FormulaJoins::Indexed),
            memory_bytes,
            ..NativeExecution::default()
        })
        .to_vec()
}

/// Run the maintained scalability population through the shared matrix owner.
/// The request must select [`matrix::Suite::Scalability`]. Qualification-only
/// and measurement plans use the same workloads, provenance and complete-family
/// checks. All request limits are honored without raising them. Callers may apply
/// [`limits`] and [`native_answers`] before constructing the request. The caller owns
/// cancellation and publication of the returned report.
///
/// # Errors
/// Refuses a different suite, changed input identities, workload admission
/// limits, or the matrix's pre-launch configuration and source failures.
pub fn run_with_cancellation(
    request: &matrix::Request<'_>,
    root: &Path,
    include_einstein: bool,
    invocation: matrix::NativeInvocation,
    cancelled: &std::sync::atomic::AtomicBool,
) -> Result<matrix::Report, Error> {
    if request.plan.suite() != matrix::Suite::Scalability {
        return Err(Error::Configuration(
            "authored scalability requires the scalability suite",
        ));
    }
    let corpus = examples::load(request.corpus, examples::CORRECTNESS, request.limits.corpus)
        .map_err(Error::Corpus)?;
    let limits = WorkloadLimits {
        source_bytes: request.limits.corpus.source_bytes,
        total_source_bytes: request.limits.corpus.total_source_bytes,
        metadata_bytes: request.limits.corpus.manifest_bytes,
        ..WorkloadLimits::default()
    };
    let workloads = workloads(&corpus, root, include_einstein, limits)?;
    matrix::run_workloads_with_cancellation(request, &workloads, invocation, cancelled)
}

#[cfg(test)]
mod tests {
    use super::{Manifest, REFERENCE_TOOLCHAIN, sealed_reference_toolchain, unsupported};

    fn sealed() -> Manifest {
        serde_json::from_slice(include_bytes!(
            "../../../../examples/scalability/manifest.json"
        ))
        .expect("the reviewed manifest parses")
    }

    #[test]
    fn the_sealed_manifest_is_supported() {
        assert!(!unsupported(&sealed()));
    }

    #[test]
    fn another_schema_version_is_unsupported() {
        let mut manifest = sealed();
        manifest.schema_version = 2;
        assert!(unsupported(&manifest));
    }

    #[test]
    fn an_empty_description_is_unsupported() {
        let mut manifest = sealed();
        manifest.description.clear();
        assert!(unsupported(&manifest));
    }

    #[test]
    fn another_toolchain_is_unsupported() {
        let mut manifest = sealed();
        manifest.reference_toolchain = "clingo version 0.0.0".into();
        assert!(unsupported(&manifest));
    }

    #[test]
    fn another_case_count_is_unsupported() {
        let mut manifest = sealed();
        manifest.cases.pop();
        assert!(unsupported(&manifest));
    }

    #[test]
    fn the_scalability_gate_accepts_only_the_sealed_release() {
        assert_eq!(sealed().reference_toolchain, REFERENCE_TOOLCHAIN);
        assert!(sealed_reference_toolchain(REFERENCE_TOOLCHAIN));
        assert!(!sealed_reference_toolchain("clingo version 0.0.0"));
    }
}

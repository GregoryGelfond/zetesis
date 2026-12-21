//! Coverage metadata retains observed tool identities and disjoint populations.
use super::{Floor, Group, Mode, SUPPORT_SOURCES, selection};
use crate::{Error, files, require};
use regex::Regex;
use serde_json::{Value, json};
use std::{path::Path, sync::LazyLock};
use zetesis_validation::release::Release;

static RUST_LLVM: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^LLVM version: ([0-9]+\.[0-9]+\.[0-9]+)$").unwrap());
static TOOL_LLVM: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^[ \t]*LLVM version ([^\r\n]+)$").unwrap());
/// Observed identity of one named LLVM executable.
#[derive(Clone, Copy, Debug)]
pub struct Tool<'a> {
    /// Canonical executable path, resolved by the application.
    pub path: &'a Path,
    /// SHA-256 of the executable bytes actually read by the application.
    pub sha256: &'a str,
    /// Complete captured `--version` output.
    pub version: &'a str,
}
/// Version observations; no tool is executed by metadata construction.
#[derive(Clone, Copy, Debug)]
pub struct Observation<'a> {
    /// Pinned `rustc +1.100.1 -vV` output.
    pub rustc: &'a str,
    /// Complete observed `cargo +1.100.1 llvm-cov --version` output.
    pub cargo_llvm_cov: &'a str,
    /// Observed LLVM coverage executable.
    pub llvm_cov: Tool<'a>,
    /// Observed LLVM profile executable.
    pub llvm_profdata: Tool<'a>,
}
/// A physical coverage stage: the backend it runs and that backend's reviewed
/// selection, as the shell table the stage reads.
#[derive(Clone, Copy, Debug)]
pub struct Physical<'a> {
    /// The backend whose physical tests the stage runs.
    pub api: zetesis_backend::GpuApi,
    /// The backend's reviewed selection.
    pub table: &'a str,
}
/// Requested coverage policy and optional physical stage.
#[derive(Clone, Copy, Debug)]
pub struct Metadata<'a> {
    /// Whether this run will gate or establish a baseline.
    pub mode: Mode,
    /// The exact committed file spelling after whitespace removal.
    pub floor: &'a str,
    /// The filename filter the reports and floors pass, which must be the
    /// reviewed [`SUPPORT_SOURCES`].
    pub filter: &'a str,
    /// The physical stage, when physical tests are selected; absence means
    /// portable only.
    pub physical: Option<Physical<'a>>,
    /// The floor that admits the observed cargo-llvm-cov, as
    /// `validation/cargo-llvm-cov-version` holds it.
    pub cargo_llvm_cov_floor: Release,
    /// Versions and hashes observed at the command boundary.
    pub observation: Observation<'a>,
}
fn tools(observation: Observation<'_>) -> Result<Value, Error> {
    let captures = RUST_LLVM
        .captures(observation.rustc)
        .ok_or_else(|| Error::Invalid("pinned rustc did not report its LLVM version".into()))?;
    let llvm = &captures[1];
    let rust_build = format!("{llvm}-rust-1.100.1-stable");
    let mut result = serde_json::Map::new();
    for (name, tool) in [
        ("LLVM_COV", observation.llvm_cov),
        ("LLVM_PROFDATA", observation.llvm_profdata),
    ] {
        let matches: Vec<_> = TOOL_LLVM.captures_iter(tool.version).collect();
        require(
            matches.len() == 1 && matches[0][1].trim() == llvm
                || matches.len() == 1 && matches[0][1].trim() == rust_build,
            format!("{name} does not match rustc LLVM {llvm}"),
        )?;
        require(
            tool.path.is_absolute(),
            "LLVM tool identity requires an absolute path",
        )?;
        require(
            tool.sha256.len() == 64
                && tool
                    .sha256
                    .bytes()
                    .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)),
            "invalid LLVM tool digest",
        )?;
        result.insert(
            name.into(),
            json!({"path":tool.path,"sha256":tool.sha256,"version":tool.version.trim()}),
        );
    }
    Ok(Value::Object(result))
}
/// What a physical stage's 59 exact tests of `api` cover.
fn physical_scope(api: zetesis_backend::GpuApi) -> String {
    let (name, other) = match api {
        zetesis_backend::GpuApi::Metal => ("Metal", "Vulkan"),
        zetesis_backend::GpuApi::Vulkan => ("Vulkan", "Metal"),
    };
    format!(
        "59 exact {name} tests: native aggregate reduction, tight and formula oracles, their overlapping checks matching synchronous ones, ordinary formula CLI paths with partial coverage and writer errors, complete-world-view collection, bounded relation equality filtering with 8/16/32-bit column transport, shared-context composition with compute-pass timestamps attributed to their own batches, contention and shared failure handling, a stop during an overlapping check's production observing its submission and a panic there invalidating the context, caller-supplied session resources with policy and observer failures, observed complete collection on supplied contexts, explicit formula profiles with independent oracle state, compilation identity and each fitted workgroup size compiled once at its first dispatch (a refused compilation failing its check), fixed sizes compiled with their kernel, primitives selecting over a prefetched adapter enumeration as their independent constructors do, and combined language-consumer families with scored observations and optimum ties. Cooperative device control, interrupted preparation reuse and actual submission receipts are included, alongside completed-support table joins with actual GPU candidates and complete CPU/{name} answer families, and the quantified series' families through the batched completion with each residual root's inner preparation. Ordinary automatic membership sessions check complete tight families, the general device route for non-tight theories, and tight work refusal before dispatch. An ordinary session grows its adaptive candidate slates during steady enumeration, and an enumeration proposes its next slate while the device checks the current one, on each device route, with the CPU family. Terminal sessions check complete reconstruction from device-verified base answers. Hybrid device sessions check original acceptance, objective ties, constraint failures, queued cancellation and reconstruction after streamed host constraints. Unlisted tests and {other} are not selected."
    )
}
/// The banner that `output`, the complete output of `cargo llvm-cov
/// --version`, holds, and the release it names, when `floor` admits that
/// release. The banner is one line, `cargo-llvm-cov MAJOR.MINOR.PATCH`,
/// followed by the newline that 0.8.7 and 0.9.3 print or by nothing; any
/// other white space refuses the output.
fn admitted_banner(floor: Release, output: &str) -> Result<(&str, &str), Error> {
    let banner = output.strip_suffix('\n').unwrap_or(output);
    banner
        .strip_prefix("cargo-llvm-cov ")
        .filter(|text| text.parse().is_ok_and(|found| floor.admits(found)))
        .map(|release| (banner, release))
        .ok_or_else(|| {
            Error::Invalid(format!(
                "coverage requires cargo-llvm-cov {floor} or a later {}.x release; found {output:?}",
                floor.major()
            ))
        })
}
/// Compose the established metadata schema from explicit validated observations.
/// # Errors
/// Refuses invalid policy, a cargo-llvm-cov its floor does not admit, an
/// altered physical selection or one of another backend, incompatible LLVM
/// version strings or malformed executable identities.
/// This does not attest tool execution.
pub fn metadata(request: Metadata<'_>) -> Result<Value, Error> {
    for value in [
        request.floor,
        request.observation.rustc,
        request.observation.cargo_llvm_cov,
        request.observation.llvm_cov.version,
        request.observation.llvm_profdata.version,
    ] {
        super::input_bytes(value.len())?;
    }
    let (banner, version) = admitted_banner(
        request.cargo_llvm_cov_floor,
        request.observation.cargo_llvm_cov,
    )?;
    Floor::parse(request.floor)?.admit(request.mode)?;
    require(
        request.filter == SUPPORT_SOURCES,
        "coverage reports leave out exactly the test-support crates' sources",
    )?;
    // A stage records the reviewed selection of the backend it runs.
    let groups: Vec<Group> = match request.physical {
        None => Vec::new(),
        Some(physical) => {
            let selection = selection(physical.table)?;
            require(
                selection.api == physical.api,
                format!(
                    "the {} stage records the {} reviewed selection only",
                    physical.api.name(),
                    physical.api.name()
                ),
            )?;
            selection.groups
        }
    };
    let tests: Vec<_> = groups.iter().flat_map(|group| group.tests.iter()).collect();
    let api = request.physical.map(|physical| physical.api);
    Ok(json!({
        "mode":request.mode.label(),"committed_floor":request.floor,
        "rustc":request.observation.rustc.trim(),"cargo_llvm_cov":version,"cargo_llvm_cov_observation":banner,"llvm_tools":tools(request.observation)?,
        "primary":"workspace --all-features","supplemental":"--package zetesis-cli --package zetesis-solve --package zetesis-engine --package zetesis --no-default-features",
        "floor_profiles":["workspace","cli-cpu"],
        "default_filename_filters":format!("cargo-llvm-cov {version} src/report.rs::ignore_filename_regex"),
        "project_added_filename_filters":[request.filter],"profiles_merged":false,
        "profile_merge_scope":"profiles_merged describes floor profiles; raw execution profiles combine only within their own floor profile",
        "workspace_execution":api.map_or_else(|| "portable".to_owned(), |api| format!("portable+{}", api.label())),
        "workspace_stages":api.map_or_else(|| vec!["portable"], |api| vec!["portable", api.label()]),
        "physical_test_groups":groups,"physical_tests":tests,"expected_physical_tests":tests.len(),
        "physical_scope":api.map(physical_scope)
    }))
}
/// Read one executable identity with the maintenance file ceiling.
/// # Errors
/// Refuses unavailable, nonregular or oversized executable files.
pub fn executable_identity(path: &Path) -> Result<(std::path::PathBuf, String), Error> {
    let canonical = path
        .canonicalize()
        .map_err(|error| files::io(path, error))?;
    let parent = canonical
        .parent()
        .ok_or_else(|| Error::Invalid("executable has no parent".into()))?;
    let name = canonical
        .file_name()
        .and_then(|value| value.to_str())
        .ok_or_else(|| Error::Invalid("non-UTF-8 executable name".into()))?;
    let mut tree = files::Tree::new(
        parent,
        files::Limits {
            file_bytes: 268_435_456,
            ..files::Limits::default()
        },
    )?;
    let digest = files::digest(&tree.read(name)?);
    Ok((canonical, digest))
}

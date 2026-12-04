# 0011 GPU backends: one contract, native hosts, Metal first

**Status:** Confirmed with amendments. The owner confirmed the proposed architecture, the Metal-first order, the
local gates, and the deferral of CUDA and the Neural Engine. He amended the unsafe-code rule: unsafe FFI is
accepted, and its blast radius must be minimized (Ruling 12). He also confirmed that the conformance suite uses
the zetesis corpus, which is not shared with linden and is not limited to the kr-domains-derived subset.

**Date:** 2026-12-04

## Decision

Card: none (typed)
Asked: none (typed)
Picked, 10:52 AM America/Chicago: "one note when it comes to designing the GPU backend - I only realistically have access to this macos machine and I have a linux machine which does support vulkan. I would like to eventually have an NVIDIA CUDA backend as well since there's been expressed interest in using zetesis on a DGX"
Picked, 10:53 AM America/Chicago: "When it comes to pushing on wgpl - there seem to be limits on what we can cleanly "squeeze out of available hardware" due to it being a "one size fits all" approach"
Picked, 10:53 AM America/Chicago: "so I was under the imrpession that it leaves a lot on the table and makes bespoke shaders difficult to really do and is a limiting factor but I could be wrong"
Picked, 10:54 AM America/Chicago: "my linux machine has an AMD - it's a framework laptop with an AMD GPU and CPU"
Picked, 10:54 AM America/Chicago: "it also has 96GB of RAM I believe"
Meaning: operationalization by Zetesis Architect: wgpu's portability layer caps what zetesis can get from each
GPU, so zetesis moves to native host layers. Two machines gate GPU work locally: the owner's Mac gates Metal and
his Framework laptop gates Vulkan. CUDA is wanted eventually, for DGX users, but nothing the owner has can run it.

Card: "Where should the CUDA backend get qualified?", 2026-12-04 10:55 AM America/Chicago
Asked: Where should the CUDA backend get qualified? Options: "Rent NVIDIA cloud time when it's ready" / "Wait for
DGX access" / "Defer CUDA entirely for now"
Picked: "Defer CUDA entirely for now"
Meaning: operationalization by Zetesis Architect: no CUDA host is built or qualified now. Only Metal and Vulkan are
in scope. The contract must still admit a CUDA host later without a contract change.

Card: none (typed)
Asked: none (typed)
Picked, 10:55 AM America/Chicago: "my hope is that if we define the backend API knowing we have to be able to host vulkan and metal (or apple's neural/AI hardware) then we have a clean way to add a third backend"
Picked, 10:56 AM America/Chicago: "we can defer use of the neural engine and focus on Metal"
Meaning: operationalization by Zetesis Architect: the backend contract is designed against two dissimilar hosts,
Metal with unified memory and Vulkan with explicit memory. A third backend is then a new host that passes a
shared conformance suite, with no contract change. The Apple Neural Engine is deferred, like CUDA, and the
contract must not rule it out. Metal is the first and primary focus.

Card: "Confirm ruling 0011?", 2026-12-04 11:03 AM America/Chicago
Asked: Confirm ruling 0011? Options: "Confirm, unsafe FFI in host crates OK" / "Confirm, but no unsafe yet" / "Needs
changes"
Picked, typed (no option chosen): "I accept that we will have some unsafe code given that we will be writing bespoke shaders etc. But we should minimize the blast radius if that makes sense"
Meaning: operationalization by Zetesis Architect: the proposed ruling is confirmed, with one amendment to
Ruling 12. Unsafe code in host crates is accepted, because the hosts call Metal and Vulkan and compile
bespoke shaders. Its blast radius is minimized as Ruling 12 now states: one FFI module per host crate, a
safe API only, audit entries, sanitizers on Linux, and a reported unsafe count.

Card: none (typed)
Asked: none (typed)
Picked, 11:05 AM America/Chicago: "Zetesis has it's own corpus - eventually once linden's is pushed to the remote you'll be able to access it, but for now we will stick to the zetesis corpus and it won't be shared"
Meaning: operationalization by Zetesis Architect: the conformance suite runs the zetesis corpus. It is not
shared with linden ([0002](0002-corpus-consolidation.md) Ruling 3). linden's corpus may become reachable once
it is on its remote, and until then work sticks to zetesis's.

Card: none (typed)
Asked: none (typed)
Picked, 11:05 AM America/Chicago: "note that the zetesis corpus has 400+ items and is not limited to the original 90 or so that are/were in kr-domains"
Meaning: operationalization by Zetesis Architect: the conformance suite runs the whole zetesis corpus. In the
0.9.0 record that is 416 identities: 414 scheduled, plus 2 unscheduled Guerin programs
(`docs/book/reference/observations/cpu-0.9.0-release-cases.json`, fields
`population.identities_per_worker` and `unscheduled`; also `docs/book/reference/cpu-0.9.0-release.md:6`).
It is not limited to the 94 kr-domains-derived runnable cases in `validation/corpus/manifest.json`
(`counts.runnable_cases`).

## Context

**The direction this session follows.** At 10:45 AM the owner said zetesis should focus on CPU work and may have
to revisit wgpu for bespoke backends ([0007](0007-macos-coverage.md), Decision and Open items). At 10:47 AM he set
the order: CPU first, then GPU, with the GPU aimed at fully surpassing zetesis's own CPU performance, and so
clingo's ([0009](0009-performance-mandate.md), Ruling 4: measured per size class, whatever the backend). This
ruling answers 0007's open item. It does not change 0009's goal or order.

**What 0.9.0 ships.** Determined at `294938ca`:

- `zetesis-wgpu` is the one GPU crate. It depends on wgpu 30.0.1 (`Cargo.toml:70`), compiles Metal on Apple
  targets and Vulkan elsewhere (`crates/zetesis-wgpu/Cargo.toml:20–25`), and validates its shaders with naga
  `=30.0.1` with `wgsl-in` and `spv-out` (`crates/zetesis-wgpu/Cargo.toml:32`). It has 13 WGSL files
  (`find crates -name '*.wgsl' | wc -l`). It forbids unsafe code (`crates/zetesis-wgpu/src/lib.rs:23`).
- `GpuFormulaOracle` (`crates/zetesis-wgpu/src/formula/device.rs:26`) propagates a theory's truth over a
  candidate batch (`propagate_batch`, `device.rs:372`) and leaves undecided candidates to exact CPU residual
  completion (`crates/zetesis-wgpu/src/lib.rs:3–4`). `GpuTightOracle`
  (`crates/zetesis-wgpu/src/tight/device.rs:59`) checks complete tight support (`check_batch`, `device.rs:460`).
- `Backend::Gpu(Option<GpuApi>)` (`crates/zetesis-backend/src/lib.rs:85`) selects the GPU. `GpuApi` has two
  variants, `Metal` and `Vulkan` (`lib.rs:90–95`). `Backend::ALL` is a `[Self; 4]` array (`lib.rs:130–135`).
- Metal is physically qualified: 59 tests in 11 groups on an Apple M4 Pro. Linux and Vulkan qualification is
  deferred (`docs/book/reference/cpu-0.9.0-release.md:305–314`).
- The Lean specification models the shaders' schedules. The Rust-to-WGSL packing and the device code are tested
  refinements, not verified implementations (`crates/zetesis-wgpu/src/lib.rs:20–22`, `AGENTS.md:86–87`).

**Whether new host variants are additive in 0.9.x.** Neither `Backend` nor `GpuApi` is `#[non_exhaustive]`.
Both carry only `#[derive(...)]` (`crates/zetesis-backend/src/lib.rs:78` and `89`). Both are public API under
[0008](0008-preserve-0.9.0.md): `zetesis-solve` re-exports both (`crates/zetesis-solve/src/lib.rs:148`), and
`zetesis-cli` re-exports `Backend` (`crates/zetesis-cli/src/lib.rs:73–74`). In cargo-semver-checks terms:

- Adding a variant to either enum is a major change (lint `enum_variant_added`). A downstream exhaustive
  `match` stops compiling.
- Adding `#[non_exhaustive]` to either enum is also a major change (lint `enum_marked_non_exhaustive`). A
  downstream exhaustive `match` then needs a wildcard arm.
- Growing `Backend::ALL` from `[Self; 4]` changes a public constant's type. That is breaking under 0008 Ruling 3,
  "a field's type or a public item's type identity", whether or not a lint reports it.

So a new host cannot be a new `GpuApi` or `Backend` variant in 0.9.x. It does not need to be one. `GpuApi`
names a graphics API, and a native Metal host and wgpu's Metal path both use Metal. Which implementation serves
a request is a separate fact, and it can live in a new crate.

**Why wgpu caps what zetesis gets.** wgpu runs one shading language, WGSL, on every platform. Checked against the
wgpu-types 30.0.1 and wgpu 30.0.1 sources:

- The features zetesis wants are optional, and their support differs by platform. `SUBGROUP` and `SHADER_INT64`
  are optional features (`wgpu-types src/features.rs:1125`, `1142`), so zetesis keeps two kernel variants and
  picks one at runtime (`crates/zetesis-wgpu/src/kernel.rs:303–330`). `SHADER_INT64_ATOMIC_ALL_OPS` lists Vulkan
  and DX12 and not Metal (`features.rs:1183–1191`). Push constants are the optional `IMMEDIATES` feature
  (`features.rs:1812`).
- Matrix hardware is reachable only in part. `EXPERIMENTAL_COOPERATIVE_MATRIX` reaches Metal's simdgroup matrix
  operations, but only for 8×8 `f32` tiles (`features.rs:1400–1425`). Vendor warp primitives outside WGSL's
  subgroup set have no WGSL spelling.
- Safety checks cost time and cannot be removed safely. By default wgpu adds bounds checks where the platform
  does not provide them (`wgpu-types src/shader.rs:7–24`). Turning them off, or passing native MSL or SPIR-V
  through, needs `unsafe` calls (`wgpu src/api/device.rs:181`, `197`) and gives up the portability that is
  wgpu's reason to exist. `zetesis-wgpu` forbids unsafe code, so neither path is open to it today.
- wgpu decides residency, synchronization and submission. zetesis cannot use Apple's unified memory directly,
  and every dispatch passes wgpu's validation. The size of that cost on zetesis's batches is not yet measured.
- wgpu has no CUDA target.

The size of the gap is a hypothesis until the spike in Ruling 5 measures it.

**The owner's machines.** The Mac is the Apple M4 Pro recorded for the 0.9.0 Metal qualification. The Linux
machine is a Framework laptop with an AMD CPU and an AMD GPU and, by the owner's estimate, 96 GB of RAM (his words
are in the 10:54 AM Picked line of the Decision).
The GPU model is not yet recorded. If it is an integrated Radeon, it shares system memory with the CPU, as Apple
Silicon does, so the unified-memory path is exercised on both platforms. How much of that RAM the driver lets the
GPU address is to be measured, not assumed.

## Ruling

1. **Scope.** This ruling governs how zetesis runs its GPU operations. 0009's goal and order stand: CPU work comes
   first, and GPU work aims to surpass zetesis on CPU, per size class.
2. **One backend-neutral GPU contract.** A new crate, `zetesis-gpu-contract` (name to be fixed by Forge), defines
   the contract in terms of the problem's objects, not a graphics API ([0010](0010-standing-bar.md), Ruling 3).
   The objects are a device, a theory made resident on it, a resident candidate batch, the two operations
   (formula propagation and the tight-support check) and their verdicts. The questions the contract answers are:
   what does propagation decide for this batch, which candidates stay undecided and go to exact CPU residual
   completion, and what did the dispatch cost. Hosts own memory, dispatch and synchronization. They add no
   semantics: a host that returns a verdict the CPU would not is a defect. Kernels are internal to a host and
   do not appear in the contract.
3. **Designed against two dissimilar hosts.** The contract is written so that both Metal (unified memory) and
   Vulkan (explicit memory) implement it without special cases. A third backend is a new host crate that passes
   the shared conformance suite (Ruling 8) with no change to the contract. The contract's own enums are
   `#[non_exhaustive]` from their first release.
4. **Contract sketch.** Forge may change names and signatures. The rules above may not change.

	```rust
	/// A GPU host. Owns memory, dispatch and synchronization; adds no semantics.
	pub trait Host {
		type Device: Device;
		fn identity(&self) -> HostIdentity;
		fn open(&self, request: &DeviceRequest) -> Result<Self::Device, HostFault>;
	}

	/// Which implementation serves a request. `GpuApi` still names the API.
	#[non_exhaustive]
	pub enum HostIdentity {
		Wgpu(GpuApi),
		Metal,
		Vulkan,
	}

	/// How the device reaches candidate memory. Both answers are first-class.
	#[non_exhaustive]
	pub enum MemoryModel {
		Unified,
		Explicit,
	}

	pub trait Device {
		fn memory_model(&self) -> MemoryModel;
		fn prepare(&mut self, theory: &Theory) -> Result<ResidentTheory, HostFault>;
		fn stage(
			&mut self,
			theory: &ResidentTheory,
			candidates: &[Interpretation],
		) -> Result<ResidentBatch, HostFault>;
		/// Which candidates propagation decides, and which stay undecided.
		fn propagate(
			&mut self,
			batch: &ResidentBatch,
			limits: PropagationLimits,
			cancellation: &Cancellation,
		) -> Result<Dispatch<PropagationVerdict>, HostFault>;
		/// Whether each candidate has complete tight support.
		fn check_tight_support(
			&mut self,
			batch: &ResidentBatch,
			plan: &TightPlan,
			limits: TightLimits,
			cancellation: &Cancellation,
		) -> Result<Dispatch<TightVerdict>, HostFault>;
	}

	/// One verdict per staged candidate, in order, and what the dispatch cost.
	pub struct Dispatch<V> {
		verdicts: Vec<V>,
		cost: DispatchCost,
	}

	pub struct DispatchCost {
		work: u64,
		bytes_to_device: u64,
		bytes_from_device: u64,
		device_time: Option<Duration>,
	}
	```

	`HostFault` keeps every failure kind `GpuErrorKind` defines today (`crates/zetesis-wgpu/src/lib.rs`). This
	ruling does not restate that list; the enum is its single source. Every kind is a failure, never a verdict.
	`Interrupted` in particular means no complete batch was returned.
5. **Kernels have one source, chosen by a spike.** The candidates are Slang and CubeCL. The spike runs one real
   zetesis kernel, formula propagation through `GpuFormulaOracle::propagate_batch`, on the owner's Mac in three
   forms: the current wgpu kernel, a hand-written native Metal kernel, and each candidate's kernel on Metal. Each
   candidate must also emit Vulkan SPIR-V. The workloads are Family Crossing
   (`examples/family-crossing/integrated.lp`), already used for kernel timing at `CONTRIBUTING.md:159–161`, and
   one size class L case from 0009. Each run records kernel time from timestamp queries, end-to-end batch time,
   work receipts and verdicts, as the median of three runs, with source, executable, toolchain and host
   identities. Verdicts and receipts must match the CPU and each other. The record explains the gap between wgpu
   and native Metal: bounds checks, dispatch overhead, copies, or the kernel itself. A candidate is chosen when it
   is within a stated margin of native Metal and emits valid SPIR-V. The margin and the result go in a design
   note, and the choice is a later ruling. A per-kernel bespoke version outside the single source is allowed only
   with a measurement recorded in a ruling.
6. **Metal first, then Vulkan.** Metal is the first and primary host. The Vulkan host follows once the Metal host
   passes the conformance suite. No other host is built under this ruling.
7. **wgpu stays until a native host beats it.** The `zetesis-wgpu` path remains the portable reference and the
   default. A native host becomes the default on its platform when it passes the conformance suite and is at
   least as fast as both wgpu and zetesis's CPU path on every size class of the 0009 panels on that platform.
   wgpu's path on that platform is then retired. Until then the two GPU paths are a duplicate mechanism, and this
   ruling is the explicit ruling [0010](0010-standing-bar.md) Ruling 4 requires for it.
8. **Correctness stays on the CPU.** The CPU reduct check remains the membership certificate. Every host passes one
   conformance suite: the contract's own tests, and the whole zetesis corpus, answer sets equal to the CPU's at
   one and many workers, with the explicit failure boundaries `scripts/check.sh hardware` already checks
   (`CONTRIBUTING.md:353–358`). That corpus is 416 identities in the 0.9.0 record: 414 scheduled
   (`docs/book/reference/observations/cpu-0.9.0-release-cases.json`, field
   `population.identities_per_worker`; also `docs/book/reference/cpu-0.9.0-release.md:6`) plus the 2 unscheduled
   Guerin programs listed under `unscheduled` in the same JSON. It is not limited to the 94 kr-domains-derived
   runnable cases in `validation/corpus/manifest.json` (`counts.runnable_cases`). The Lean proofs do not cover
   GPU kernels or hosts. That is a known gap, and this ruling does not close it.
9. **Local gates, per [0000](0000-standing-rulings.md#the-local-floor).** The owner's Mac gates the Metal host. The
   owner's Framework laptop gates the Vulkan host through Mesa's open-source AMD driver. Each host is qualified by
   `scripts/check.sh hardware` on its machine, and the record names the adapter. A host with no gating machine is
   not built.
10. **CUDA is deferred.** No CUDA host is built or qualified. The contract must not rule one out: nothing in it may
    assume unified memory, Apple hardware or a particular shading language. ROCm is not planned. As far as the
    drafter could find, AMD does not officially support ROCm on consumer laptop GPUs. Recheck that before any
    future use.
11. **The Apple Neural Engine is deferred.** No ANE host is built now, and the contract must not rule one out.
    Kernels are internal to a host (Ruling 2), so a host that lowers the two operations to another execution model
    fits the contract. Recorded fit concern, not a ruling against it: as far as the drafter knows, the Neural
    Engine is reachable only through Core ML, runs fixed, low-precision neural-network layers, and takes no
    arbitrary kernels. Zetesis's propagation is Boolean and branch-heavy, so a future ANE host must first show a
    measured fit.
12. **Unsafe code has a minimal blast radius.** A native host may contain unsafe code, because it calls Metal or
    Vulkan through foreign functions. That code is confined to one small FFI module per host crate. Metal and
    Vulkan have no shared C API, so a separate `-sys` crate would have a single consumer. A module still puts
    every unsafe block in one file, and a later split into a `-sys` crate stays additive if a second consumer
    appears. Only a safe API is exported from that module. No unsafe appears in kernel-selection, scheduling or
    dispatch logic. The contract crate forbids unsafe code. Every unsafe block has a `SAFETY` argument and an
    entry in the audit's exception list, on CONTRIBUTING's existing terms (`CONTRIBUTING.md:298–304`). Prefer
    maintained safe bindings where they exist. `objc2-metal` and `ash` are candidates; Forge argues the choice,
    and this ruling does not decide it. On Linux, the FFI module is exercised under AddressSanitizer and
    UndefinedBehaviorSanitizer where the toolchain supports them, and under Valgrind Memcheck in investigation
    runs. Miri covers the pure-Rust wrapper logic that can be tested without a device. Each host's pull request
    reports its unsafe-block count. Growth of that count needs a justification in the same pull request.

## Consequences

- The kernel language is chosen from measurements. The spike decides between Slang and CubeCL. If neither
  comes close to native Metal, the result goes back to the owner.
- Each host adds a crate, dependencies to argue, and a confined FFI module whose unsafe blocks are registered.
  The Metal host and the Vulkan host each need their own physical qualification.
- Until a native host wins, zetesis carries two GPU paths per platform. The default does not change until the
  numbers in Ruling 7 exist.
- A size class where no GPU host can beat the CPU path is brought back to the owner, as 0009 requires. Small
  cases are dominated by fixed costs (0000, O3), so class S is the likely place for such a finding.
- The contract is the stable API any later handoff relies on, including the linden handoff. The conformance
  suite runs the whole zetesis corpus of 416 identities, not only the 94 kr-domains-derived cases. That
  corpus stays zetesis's ([0002](0002-corpus-consolidation.md), Ruling 3: no shared corpus with linden).
- CUDA and the Neural Engine stay open. Adding either later is a host crate and a conformance run, plus a gating
  machine for CUDA.

## Open items

- The Framework laptop's GPU model and the share of RAM its driver lets the GPU address.

## 0.9.0 compatibility

Stage A is not breaking. The contract crate, the host crates and the conformance suite are new crates. A native
host is chosen through additive API: a new builder method, flag or configuration value, never a new field in a
public struct literal or a new `Backend` or `GpuApi` variant. A native host becomes a default in 0.9.x only if
answers and receipts stay byte-identical and no documented output changes ([0008](0008-preserve-0.9.0.md),
Ruling 6). Otherwise that switch waits for 0.10.0.

Stage B, in 0.10.0, is breaking:

- Mark `Backend` and `GpuApi` `#[non_exhaustive]`, and replace `Backend::ALL: [Self; 4]` with a slice, so that a
  later API is an additive change. There is no compiler deprecation for this. The 0.9.x changelog announces it.
- Remove `zetesis-wgpu`, or its public items, on a platform where wgpu is retired (Ruling 7).

The `v0.9.0` tag, its release and its artifacts are untouched. `release/0.9` is the hotfix line while Stage B is
in flight.

## Implementation notes

Remaining implementation work (for Forge), in order, each a scoped pull request. GPU work follows the CPU
milestones in 0009.

1. **Spike (Ruling 5).** Build the three forms of the formula propagation kernel and measure them on the owner's
   Mac. Accept: a design note under `docs/design/` with the table, the identities and the explanation of the gap.
   The spike code stays out of `main`.
2. **Contract crate (Rulings 2–4).** Add the contract crate with its enums `#[non_exhaustive]`,
   `forbid(unsafe_code)` and no dependency on any graphics API. Implement it for `zetesis-wgpu` as an adapter,
   without moving or renaming any existing public item. Accept: `scripts/check.sh full` green on macOS and Linux;
   the 0008 API diff lists additions only; the CPU corpus `--all` output byte-identical.
3. **Conformance suite (Ruling 8).** Contract tests plus the whole zetesis corpus (416 identities, not only the
   94 kr-domains-derived cases), runnable against any host. Accept: the wgpu adapter passes it on the Mac and
   on the Framework laptop; a planted wrong verdict fails it.
4. **Metal host (Rulings 6, 9 and 12).** A native Metal host crate in the chosen kernel source, selected by
   additive API, with unsafe code confined to one FFI module that exports only a safe API. Accept: the
   conformance suite and `scripts/check.sh hardware --metal` pass on the owner's Mac; each unsafe block has a
   `SAFETY` argument and an exception-list entry; the pull request reports the unsafe-block count; the 0009
   panels are recorded against wgpu and CPU per size class.
5. **Vulkan host (Rulings 6, 9 and 12).** The same for Vulkan. Accept: the conformance suite and
   `scripts/check.sh hardware --vulkan` pass on the Framework laptop, with the adapter and driver recorded;
   the FFI module is exercised under AddressSanitizer and UndefinedBehaviorSanitizer where the toolchain
   supports them; the pull request reports the unsafe-block count.
6. **wgpu retirement (Ruling 7).** For each platform, once its host meets Ruling 7 on the recorded panels, make it
   the default in 0.9.x only under the byte-identical rule. Remove the wgpu path on that platform in 0.10.0, with
   the Stage B enum changes. Accept: the per-class table in the release record and the 0008 API diff listing
   exactly the breaks the changelog names.

use super::super::profile::check_limits;
use super::*;
use zetesis_backend::GpuApi;
#[test]
fn formula_profile_checks_every_advertised_compute_requirement() {
    let good = wgpu::Limits {
        max_compute_workgroup_storage_size: 24,
        ..wgpu::Limits::default()
    };
    check_limits(&good).unwrap();
    for field in 0..6 {
        let mut limits = good.clone();
        match field {
            0 => limits.max_compute_invocations_per_workgroup = 63,
            1 => limits.max_compute_workgroup_size_x = 63,
            2 => limits.max_compute_workgroup_storage_size = 23,
            3 => limits.max_storage_buffers_per_shader_stage = 5,
            4 => limits.max_uniform_buffers_per_shader_stage = 0,
            _ => limits.max_bindings_per_bind_group = 6,
        }
        assert_eq!(
            check_limits(&limits).unwrap_err().kind(),
            GpuErrorKind::Capacity
        );
    }
}

fn busy_preserves_state(backend: GpuApi) {
    use zetesis_ferraris::{AdmissionLimits, Node};
    let mut oracle =
        GpuFormulaOracle::new_selected(GpuOptions::default(), GpuSelection { api: backend })
            .unwrap();
    assert!(oracle.info().is_hardware_gpu());
    assert_eq!(oracle.info().backend(), backend.name());
    let context = oracle.context().clone();
    let theory = Theory::new(
        1,
        zetesis_ferraris::FormulaParts::new(vec![Node::atom(0)], Vec::new()).unwrap(),
        vec![0],
        AdmissionLimits::default(),
    )
    .unwrap();
    let candidates = [Interpretation::new(&theory, [0]).unwrap()];
    oracle
        .propagate_batch(&theory, &candidates, super::super::FormulaLimits::default())
        .unwrap();
    let epoch = oracle.epoch;
    {
        let _lease = context.lease().unwrap();
        let failure = oracle
            .propagate_batch(&theory, &candidates, super::super::FormulaLimits::default())
            .unwrap_err();
        assert_eq!(failure.kind(), GpuErrorKind::Busy);
        assert_eq!(oracle.epoch, epoch);
        assert!(oracle.last_batch_stats().is_none());
        assert!(oracle.resident.is_some());
        assert!(context.check_health().is_ok());
        let created = GpuFormulaOracle::from_context(&context);
        assert!(matches!(created, Err(error) if error.kind() == GpuErrorKind::Busy));
    }
    let checks = oracle
        .propagate_batch(&theory, &candidates, super::super::FormulaLimits::default())
        .unwrap();
    assert_eq!(
        checks[0].verdict(),
        &super::super::FormulaVerdict::NoProperSubset
    );
    assert_eq!(oracle.epoch, epoch + 1);
    let stats = oracle.last_batch_stats().unwrap();
    assert!(!stats.theory_uploaded);
    assert!(!stats.transport_allocated);
    staging_reuse(&mut oracle, &theory, &candidates);
    cold_preparation_refusals(&mut oracle, &theory, &candidates);
}

fn staging_reuse(oracle: &mut GpuFormulaOracle, theory: &Theory, original: &[Interpretation]) {
    let empty = Interpretation::new(theory, []).unwrap();
    for candidates in [
        [original[0].clone(), empty.clone(), original[0].clone()],
        [empty.clone(), original[0].clone(), empty],
    ] {
        let checks = oracle
            .propagate_batch(theory, &candidates, FormulaLimits::default())
            .unwrap();
        let expected: Vec<_> = candidates
            .iter()
            .map(|candidate| {
                if candidate.words32().next() == Some(1) {
                    super::super::FormulaVerdict::NoProperSubset
                } else {
                    super::super::FormulaVerdict::NotModel
                }
            })
            .collect();
        assert_eq!(
            checks
                .into_iter()
                .map(super::super::FormulaCheck::into_verdict)
                .collect::<Vec<_>>(),
            expected
        );
        let resident = oracle.resident.as_ref().unwrap();
        let plan = Plan::new(
            &resident.graph,
            3,
            FormulaLimits::default(),
            oracle.context().limits(),
            false,
            1,
        )
        .unwrap();
        assert_eq!(
            oracle.last_batch_stats().unwrap().accounted_bytes,
            plan.accounted - plan.seeds + u64::try_from(oracle.candidates.capacity()).unwrap() * 4,
        );
        assert_eq!(oracle.candidates.words().len(), 3);
    }
    assert!(!oracle.last_batch_stats().unwrap().transport_allocated);
    oracle
        .propagate_batch(theory, original, FormulaLimits::default())
        .unwrap();
    assert!(oracle.last_batch_stats().unwrap().transport_allocated);
    assert_eq!(oracle.candidates.words(), [1]);
}

fn cold_preparation_refusals(
    oracle: &mut GpuFormulaOracle,
    old: &Theory,
    candidates: &[Interpretation],
) {
    use zetesis_ferraris::{AdmissionLimits, Node};
    let next = Theory::new(
        1,
        zetesis_ferraris::FormulaParts::new(
            vec![Node::atom(0), Node::atom(0), Node::and_pair([0, 1])],
            Vec::new(),
        )
        .unwrap(),
        vec![2],
        AdmissionLimits::default(),
    )
    .unwrap();
    let inputs = [Interpretation::new(&next, [0]).unwrap()];
    let epoch = oracle.epoch;
    // Ten setup units plus the residual projection for one atom and two mask
    // words precede eviction. Cold packing then discovers two dependency levels.
    let minimum_work = 10 + 1 + 2;
    let scheduled_work = minimum_work + 2;
    for limits in [
        FormulaLimits {
            max_batch_bytes: 0,
            ..Default::default()
        },
        FormulaLimits {
            max_work_per_candidate: minimum_work - 1,
            ..Default::default()
        },
    ] {
        let error = oracle.propagate_batch(&next, &inputs, limits).unwrap_err();
        assert_eq!(error.kind(), GpuErrorKind::Capacity);
        assert_eq!(oracle.candidates.capacity(), 0);
        assert!(
            oracle
                .resident
                .as_ref()
                .unwrap()
                .graph
                .shape
                .theory
                .same_instance(old)
        );
    }
    assert_eq!(
        oracle
            .propagate_batch(&next, candidates, FormulaLimits::default())
            .unwrap_err()
            .kind(),
        GpuErrorKind::Seed
    );
    assert!(
        oracle
            .resident
            .as_ref()
            .unwrap()
            .graph
            .shape
            .theory
            .same_instance(old)
    );
    // The minimum fits, then the exact level schedule refuses after eviction.
    let error = oracle
        .propagate_batch(
            &next,
            &inputs,
            FormulaLimits {
                max_work_per_candidate: scheduled_work - 1,
                ..Default::default()
            },
        )
        .unwrap_err();
    assert_eq!(error.kind(), GpuErrorKind::Capacity);
    assert!(oracle.resident.is_none());
    assert_eq!(oracle.epoch, epoch);
    assert!(oracle.last_batch_stats().is_none());
    assert_eq!(oracle.last_submission_candidates(), None);
    oracle.context().check_health().unwrap();
    oracle
        .propagate_batch(old, candidates, FormulaLimits::default())
        .unwrap();
    assert!(oracle.last_batch_stats().unwrap().theory_uploaded);
    cancelled_shape_preserves_residency(oracle, old, &next, candidates, &inputs);
}

fn cancelled_shape_preserves_residency(
    oracle: &mut GpuFormulaOracle,
    old: &Theory,
    next: &Theory,
    candidates: &[Interpretation],
    inputs: &[Interpretation],
) {
    let cancelled = Cancellation::default();
    cancelled.cancel();
    let epoch = oracle.epoch;
    // Shape admission observes cancellation before releasing the old residency.
    // Enter preparation directly to bypass the public pre-poll.
    let error = oracle
        .prepare_call(
            next,
            inputs,
            FormulaLimits::default(),
            &cancelled,
            epoch + 1,
            crate::candidates::BatchSize::Exact(inputs.len()),
        )
        .err()
        .unwrap();
    assert_eq!(error.interruption(), Some(zetesis_algebra::Stop::Cancelled));
    assert!(
        oracle
            .resident
            .as_ref()
            .unwrap()
            .graph
            .shape
            .theory
            .same_instance(old)
    );
    assert_eq!(oracle.epoch, epoch);
    oracle.context().check_health().unwrap();
    let checks = oracle
        .propagate_batch(old, candidates, FormulaLimits::default())
        .unwrap();
    assert_eq!(
        checks[0].verdict(),
        &super::super::FormulaVerdict::NoProperSubset
    );
    assert_eq!(oracle.epoch, epoch + 1);
    let stats = oracle.last_batch_stats().unwrap();
    assert!(!stats.theory_uploaded);
    assert!(!stats.transport_allocated);
    println!(
        "formula minimum/identity/early cancellation preserve residency; late preparation leaves healthy-cold"
    );
}

#[test]
#[ignore = "requires Metal: busy refusal preserves formula state"]
fn metal_busy_refusal_preserves_formula_state() {
    busy_preserves_state(GpuApi::Metal);
}

#[test]
#[ignore = "requires Vulkan: busy refusal preserves formula state"]
fn vulkan_busy_refusal_preserves_formula_state() {
    busy_preserves_state(GpuApi::Vulkan);
}

fn require_profile_device(profile: &GpuFormulaProfile, backend: GpuApi) {
    assert!(profile.info().is_hardware_gpu());
    assert_eq!(profile.info().backend(), backend.name());
    println!(
        "profile adapter={:?} projection={}",
        profile.info().metadata(),
        profile.node_kernel().label()
    );
}

fn reused_profile(backend: GpuApi) {
    use zetesis_ferraris::{AdmissionLimits, Node};
    for node_kernel in BinaryNodeKernel::ALL {
        let profile = GpuFormulaProfile::new_selected_with_node_kernel(
            GpuOptions::default(),
            GpuSelection { api: backend },
            node_kernel,
        )
        .unwrap();
        require_profile_device(&profile, backend);
        let theory = Theory::new(
            1,
            zetesis_ferraris::FormulaParts::new(vec![Node::atom(0)], Vec::new()).unwrap(),
            vec![0],
            AdmissionLimits::default(),
        )
        .unwrap();
        let candidates = [Interpretation::new(&theory, [0]).unwrap()];
        let mut previous = GpuFormulaOracle::from_profile(&profile).unwrap();
        let expected = previous
            .propagate_batch(&theory, &candidates, FormulaLimits::default())
            .unwrap();
        assert_eq!(previous.epoch, 1);
        assert!(previous.resident.is_some());
        // Three live consumers retain the exact compiled owner, while each first
        // dispatch uploads fresh subject and transport with an independent epoch.
        let mut consumers = Vec::new();
        for _ in 0..2 {
            let mut oracle = GpuFormulaOracle::from_profile(&profile.clone()).unwrap();
            assert!(
                oracle
                    .compiled_profile()
                    .same_instance(previous.compiled_profile())
            );
            assert!(oracle.context().same_instance(profile.context()));
            assert_eq!(oracle.node_kernel(), node_kernel);
            assert_eq!(oracle.epoch, 0);
            assert!(oracle.resident.is_none());
            assert!(oracle.last_batch_stats().is_none());
            assert_eq!(
                oracle
                    .propagate_batch(&theory, &candidates, FormulaLimits::default())
                    .unwrap(),
                expected
            );
            assert_eq!(oracle.epoch, 1);
            let stats = oracle.last_batch_stats().unwrap();
            assert!(stats.theory_uploaded);
            assert!(stats.transport_allocated);
            consumers.push(oracle);
        }
        consumers[0].clear_residency();
        assert_eq!(consumers[0].candidates.capacity(), 0);
        assert!(consumers[1].resident.is_some());
        assert_eq!(
            previous
                .propagate_batch(&theory, &candidates, FormulaLimits::default())
                .unwrap(),
            expected
        );
        assert_eq!(previous.epoch, 2);
        assert!(!previous.last_batch_stats().unwrap().theory_uploaded);
    }
}

#[test]
#[ignore = "requires Metal: profile starts fresh formula oracles"]
fn metal_profile_starts_fresh_formula_oracles() {
    reused_profile(GpuApi::Metal);
}

#[test]
#[ignore = "requires Vulkan: profile starts fresh formula oracles"]
fn vulkan_profile_starts_fresh_formula_oracles() {
    reused_profile(GpuApi::Vulkan);
}

fn compilation_identity(backend: GpuApi) {
    let profile =
        GpuFormulaProfile::new_selected(GpuOptions::default(), GpuSelection { api: backend })
            .unwrap();
    require_profile_device(&profile, backend);
    assert!(profile.same_instance(&profile.clone()));
    let independent = GpuFormulaProfile::from_context(profile.context()).unwrap();
    assert!(profile.context().same_instance(independent.context()));
    assert_eq!(profile.node_kernel(), independent.node_kernel());
    assert!(!profile.same_instance(&independent));
    let bitwise = GpuFormulaProfile::from_context_with_node_kernel(
        profile.context(),
        BinaryNodeKernel::Bitwise,
    )
    .unwrap();
    assert!(profile.context().same_instance(bitwise.context()));
    assert_eq!(bitwise.node_kernel(), BinaryNodeKernel::Bitwise);
    assert!(!profile.same_instance(&bitwise));
}

#[test]
#[ignore = "requires Metal: profiles identify exact compilations"]
fn metal_profiles_identify_exact_compilations() {
    compilation_identity(GpuApi::Metal);
}

#[test]
#[ignore = "requires Vulkan: profiles identify exact compilations"]
fn vulkan_profiles_identify_exact_compilations() {
    compilation_identity(GpuApi::Vulkan);
}

/// One atom, a serial schedule: it dispatches 64 invocations.
fn narrow_theory() -> Theory {
    Theory::new(
        1,
        zetesis_ferraris::FormulaParts::new(vec![zetesis_ferraris::Node::atom(0)], Vec::new())
            .unwrap(),
        vec![0],
        zetesis_ferraris::AdmissionLimits::default(),
    )
    .unwrap()
}

/// 130 separate rules `1 :- 0` on one level: it dispatches 256 invocations.
fn wide_theory() -> Theory {
    use zetesis_ferraris::Node;
    let mut nodes = vec![Node::atom(0), Node::atom(1)];
    nodes.extend(std::iter::repeat_n(Node::implies(0, 1), 130));
    Theory::new(
        2,
        zetesis_ferraris::FormulaParts::new(nodes, Vec::new()).unwrap(),
        (2..132).collect(),
        zetesis_ferraris::AdmissionLimits::default(),
    )
    .unwrap()
}

// A fitted profile compiles no pipeline when it is created. Each size is
// compiled once, by the first check that dispatches it: a later check, or an
// oracle sharing the profile, compiles nothing, and a theory fitting another
// size compiles that size beside the first.
fn fitted_compilation(backend: GpuApi) {
    use crate::GpuWorkgroupSize::{Threads64, Threads256};
    let profile =
        GpuFormulaProfile::new_selected(GpuOptions::default(), GpuSelection { api: backend })
            .unwrap();
    require_profile_device(&profile, backend);
    assert_eq!(
        profile.runtime.compiled_sizes(),
        [] as [crate::kernel::GpuWorkgroupSize; 0]
    );
    let narrow = narrow_theory();
    let candidates = [Interpretation::new(&narrow, [0]).unwrap()];
    let mut first = GpuFormulaOracle::from_profile(&profile).unwrap();
    for _ in 0..2 {
        first
            .propagate_batch(&narrow, &candidates, FormulaLimits::default())
            .unwrap();
        assert_eq!(profile.runtime.compiled_sizes(), [Threads64]);
    }
    let mut sibling = GpuFormulaOracle::from_profile(&profile).unwrap();
    sibling
        .propagate_batch(&narrow, &candidates, FormulaLimits::default())
        .unwrap();
    assert_eq!(profile.runtime.compiled_sizes(), [Threads64]);
    let wide = wide_theory();
    sibling
        .propagate_batch(
            &wide,
            &[Interpretation::new(&wide, []).unwrap()],
            FormulaLimits::default(),
        )
        .unwrap();
    assert_eq!(sibling.last_batch_stats().unwrap().workgroup_size, 256);
    assert_eq!(profile.runtime.compiled_sizes(), [Threads64, Threads256]);
}

#[test]
#[ignore = "requires Metal: fitted profiles compile each dispatched size once"]
fn metal_fitted_profiles_compile_each_dispatched_size_once() {
    fitted_compilation(GpuApi::Metal);
}

#[test]
#[ignore = "requires Vulkan: fitted profiles compile each dispatched size once"]
fn vulkan_fitted_profiles_compile_each_dispatched_size_once() {
    fitted_compilation(GpuApi::Vulkan);
}

// A fixed size is compiled when its kernel is created.
fn fixed_compilation(backend: GpuApi) {
    let context =
        crate::GpuContext::new_selected(GpuOptions::default(), GpuSelection { api: backend })
            .unwrap();
    let fixed = GpuFormulaProfile::from_context_with_kernel(
        &context,
        BinaryNodeKernel::default(),
        crate::GpuKernelOptions {
            workgroup_sizing: crate::GpuWorkgroupSizing::Fixed(crate::GpuWorkgroupSize::Threads128),
            ..crate::GpuKernelOptions::default()
        },
    )
    .unwrap();
    assert_eq!(
        fixed.runtime.compiled_sizes(),
        [crate::GpuWorkgroupSize::Threads128]
    );
}

#[test]
#[ignore = "requires Metal: fixed profiles compile their size with the kernel"]
fn metal_fixed_profiles_compile_their_size_with_the_kernel() {
    fixed_compilation(GpuApi::Metal);
}

#[test]
#[ignore = "requires Vulkan: fixed profiles compile their size with the kernel"]
fn vulkan_fixed_profiles_compile_their_size_with_the_kernel() {
    fixed_compilation(GpuApi::Vulkan);
}

// A tight oracle owns its runtime and compiles its fitted size at its first
// check, not when it is created.
fn tight_first_need(backend: GpuApi) {
    let narrow = narrow_theory();
    let plan = zetesis_ferraris::TightPlan::compile(
        &narrow,
        zetesis_ferraris::TightPlanLimits::default(),
        &Cancellation::default(),
    )
    .unwrap();
    let mut tight =
        crate::GpuTightOracle::new_selected(GpuOptions::default(), GpuSelection { api: backend })
            .unwrap();
    assert_eq!(
        tight.compiled_sizes(),
        [] as [crate::kernel::GpuWorkgroupSize; 0]
    );
    tight
        .check_batch(
            &plan,
            &[Interpretation::new(&narrow, [0]).unwrap()],
            crate::TightGpuLimits::default(),
            &Cancellation::default(),
        )
        .unwrap();
    assert_eq!(tight.compiled_sizes(), [crate::GpuWorkgroupSize::Threads64]);
    // The narrow schedule declines the update route for the theory's
    // residency, so its first need compiles the dense kernel alone.
    assert_eq!(
        tight.compiled_pipelines(),
        [(
            crate::GpuWorkgroupSize::Threads64,
            crate::runtime::Variant::Dense
        )]
    );
}

#[test]
#[ignore = "requires Metal: tight oracles compile their fitted size at first need"]
fn metal_tight_oracles_compile_their_fitted_size_at_first_need() {
    tight_first_need(GpuApi::Metal);
}

#[test]
#[ignore = "requires Vulkan: tight oracles compile their fitted size at first need"]
fn vulkan_tight_oracles_compile_their_fitted_size_at_first_need() {
    tight_first_need(GpuApi::Vulkan);
}

// A check whose freshly prepared graph needs a size the device refuses to
// compile fails as documented: with the compilation's error, before any
// dispatch, leaving no resident subject (cold preparation released the previous
// one, as before any cold-preparation failure), the size's slot unwritten and
// the context invalidated. The refusal is provoked through the test seam that
// compiles one invocation past the granted maximum in place of the next first
// need.
fn refused_first_need(backend: GpuApi) {
    let profile =
        GpuFormulaProfile::new_selected(GpuOptions::default(), GpuSelection { api: backend })
            .unwrap();
    let mut oracle = GpuFormulaOracle::from_profile(&profile).unwrap();
    let narrow = narrow_theory();
    oracle
        .propagate_batch(
            &narrow,
            &[Interpretation::new(&narrow, [0]).unwrap()],
            FormulaLimits::default(),
        )
        .unwrap();
    assert!(oracle.resident.is_some());
    profile.runtime.refuse_next_compilation(
        profile
            .context()
            .limits()
            .max_compute_invocations_per_workgroup
            + 1,
    );
    let wide = wide_theory();
    let refused = oracle
        .propagate_batch(
            &wide,
            &[Interpretation::new(&wide, []).unwrap()],
            FormulaLimits::default(),
        )
        .unwrap_err();
    // wgpu or the platform refuses it: the scope's validation or device kind.
    assert!(
        matches!(
            refused.kind(),
            GpuErrorKind::Validation | GpuErrorKind::Device
        ),
        "{refused}"
    );
    assert!(oracle.resident.is_none());
    assert!(oracle.last_batch_stats().is_none());
    assert_eq!(
        profile.runtime.compiled_sizes(),
        [crate::GpuWorkgroupSize::Threads64]
    );
    assert!(profile.context().check_health().is_err());
}

#[test]
#[ignore = "requires Metal: a refused first-need compilation fails its check"]
fn metal_a_refused_first_need_compilation_fails_its_check() {
    refused_first_need(GpuApi::Metal);
}

#[test]
#[ignore = "requires Vulkan: a refused first-need compilation fails its check"]
fn vulkan_a_refused_first_need_compilation_fails_its_check() {
    refused_first_need(GpuApi::Vulkan);
}

fn profile_lifecycle(backend: GpuApi) {
    let profile =
        GpuFormulaProfile::new_selected(GpuOptions::default(), GpuSelection { api: backend })
            .unwrap();
    require_profile_device(&profile, backend);
    let context = profile.context();
    {
        let _lease = context.lease().unwrap();
        assert!(matches!(GpuFormulaOracle::from_profile(&profile),
            Err(error) if error.kind() == GpuErrorKind::Busy));
        assert!(context.check_health().is_ok());
        source_kernel_refuses(context, GpuErrorKind::Busy);
    }
    let mut oracle = GpuFormulaOracle::from_profile(&profile).unwrap();
    {
        let _lease = context.lease().unwrap();
        context.invalidate();
        assert!(matches!(GpuFormulaOracle::from_profile(&profile),
            Err(error) if error.kind() == GpuErrorKind::Busy));
        source_kernel_refuses(context, GpuErrorKind::Busy);
    }
    assert!(matches!(GpuFormulaOracle::from_profile(&profile),
        Err(error) if error.kind() == GpuErrorKind::Device));
    source_kernel_refuses(context, GpuErrorKind::Device);
    let empty = Theory::new(
        0,
        zetesis_ferraris::FormulaParts::new(vec![], Vec::new()).unwrap(),
        vec![],
        zetesis_ferraris::AdmissionLimits::default(),
    )
    .unwrap();
    assert_eq!(
        oracle
            .propagate_batch(&empty, &[], FormulaLimits::default())
            .unwrap_err()
            .kind(),
        GpuErrorKind::Device
    );
    assert_eq!(oracle.epoch, 0);
    assert!(oracle.resident.is_none());
}

fn source_kernel_refuses(context: &crate::GpuContext, expected: GpuErrorKind) {
    for propagation in [
        crate::GpuPropagation::Dense,
        crate::GpuPropagation::ChangedDependencies,
    ] {
        let result = GpuFormulaOracle::from_source_with_kernel(
            crate::GpuDeviceSource::Context(context),
            crate::GpuKernelOptions {
                propagation,
                ..crate::GpuKernelOptions::default()
            },
        );
        assert_eq!(result.err().map(|error| error.kind()), Some(expected));
    }
}

#[test]
#[ignore = "requires Metal: profile reuse retains shared failure precedence"]
fn metal_profile_reuse_checks_context_lifecycle() {
    profile_lifecycle(GpuApi::Metal);
}

#[test]
#[ignore = "requires Vulkan: profile reuse retains shared failure precedence"]
fn vulkan_profile_reuse_checks_context_lifecycle() {
    profile_lifecycle(GpuApi::Vulkan);
}

fn submission_receipt(backend: GpuApi) {
    let mut oracle =
        GpuFormulaOracle::new_selected(GpuOptions::default(), GpuSelection { api: backend })
            .unwrap();
    require_profile_device(oracle.compiled_profile(), backend);
    let theory = Theory::new(
        1,
        zetesis_ferraris::FormulaParts::new(vec![zetesis_ferraris::Node::atom(0)], Vec::new())
            .unwrap(),
        vec![0],
        zetesis_ferraris::AdmissionLimits::default(),
    )
    .unwrap();
    let candidates = [
        Interpretation::new(&theory, []).unwrap(),
        Interpretation::new(&theory, [0]).unwrap(),
    ];
    let limits = FormulaLimits {
        max_rounds: 0,
        // Four original setup units, one semantic atom, two mask words.
        max_work_per_candidate: 7,
        ..Default::default()
    };
    let checks = oracle
        .propagate_batch(&theory, &candidates, limits)
        .unwrap();
    assert_eq!(oracle.last_submission_candidates(), Some(2));
    assert_eq!(checks[0].verdict(), &super::super::FormulaVerdict::NotModel);
    let super::super::FormulaVerdict::Residual(super::super::ResidualReason::RoundLimit, root) =
        checks[1].verdict()
    else {
        panic!("the original model must reach the zero-round boundary");
    };
    // Setup already asserts the sole semantic atom used as the original root.
    assert_eq!(root.len(), 1);
    assert!(root.is_true(0));
    let performed: Vec<_> = checks
        .iter()
        .map(super::super::FormulaCheck::statistics)
        .collect();
    // Both rows write the two masks. Only the unresolved row scans the atom.
    assert_eq!(
        performed,
        [
            super::super::FormulaStatistics { work: 6, rounds: 0 },
            super::super::FormulaStatistics { work: 7, rounds: 0 },
        ]
    );
    oracle.propagate_batch(&theory, &[], limits).unwrap();
    assert_eq!(oracle.last_submission_candidates(), None);
    let cancelled = Cancellation::default();
    cancelled.cancel();
    let failure = oracle
        .propagate_batch_with_cancellation(&theory, &candidates, limits, &cancelled)
        .unwrap_err();
    assert_eq!(
        failure.interruption(),
        Some(zetesis_algebra::Stop::Cancelled)
    );
    assert_eq!(oracle.last_submission_candidates(), None);
    for work in [0, 3] {
        let failure = oracle
            .propagate_batch(
                &theory,
                &candidates,
                FormulaLimits {
                    max_work_per_candidate: work,
                    ..limits
                },
            )
            .unwrap_err();
        assert_eq!(failure.kind(), GpuErrorKind::Capacity);
        assert_eq!(oracle.last_submission_candidates(), None);
        oracle.context().check_health().unwrap();
    }
    submitted_interruption(&mut oracle, &candidates, limits, &cancelled);
}

fn submitted_interruption(
    oracle: &mut GpuFormulaOracle,
    candidates: &[Interpretation],
    limits: FormulaLimits,
    cancelled: &Cancellation,
) {
    // Invoke the same transport after host admission with already-stopped control.
    // A dispatch returns its receipt only after queue.submit; readback then
    // observes Stop. This controls the phase exactly, without a race against
    // shader duration.
    let runtime = &oracle.profile.runtime;
    let _lease = runtime.context.lease().unwrap();
    let resident = oracle.resident.as_mut().unwrap();
    let plan = Plan::new(
        &resident.graph,
        candidates.len(),
        limits,
        runtime.limits(),
        false,
        2,
    )
    .unwrap();
    plan.pack(
        &resident.graph,
        candidates,
        &mut oracle.candidates,
        limits.max_batch_bytes,
        &Cancellation::default(),
    )
    .unwrap();
    let scopes = ErrorScopes::new(runtime.device());
    let submitted = resident
        .submit(runtime, oracle.candidates.words(), &plan, None)
        .unwrap();
    assert_eq!(submitted.candidates, 2);
    let dispatched = resident
        .finish(
            runtime,
            submitted,
            packing::Readback {
                plan: &plan,
                seeds: oracle.candidates.words(),
                output: packing::Output::reserve(&plan).unwrap(),
            },
            crate::runtime::Observation::Polled,
            limits.timeout,
            cancelled,
        )
        .unwrap();
    let failure = runtime
        .complete(scopes, Ok(dispatched.completion))
        .unwrap_err();
    assert_eq!(failure.kind(), GpuErrorKind::Interrupted);
    assert_eq!(
        failure.interruption(),
        Some(zetesis_algebra::Stop::Cancelled)
    );
    assert!(oracle.last.is_none());
    assert_eq!(
        runtime.check_health().unwrap_err().kind(),
        GpuErrorKind::Device
    );
    println!("formula submitted=2 decoded=0 stop=Cancelled phase=after-queue-submit");
}

#[test]
#[ignore = "requires Metal: checks submission phase and device limits"]
fn metal_formula_submission_receipt_survives_interruption() {
    submission_receipt(GpuApi::Metal);
}

#[test]
#[ignore = "requires Vulkan: checks submission phase and device limits"]
fn vulkan_formula_submission_receipt_survives_interruption() {
    submission_receipt(GpuApi::Vulkan);
}

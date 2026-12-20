use super::*;
use zetesis_ferraris::{AdmissionLimits, Node, TightPlanLimits};

fn atomic(device: &wgpu::Limits) -> Packing<'_> {
    Packing {
        device,
        support: TightSupport::Atomic,
        workgroup_sizing: crate::GpuWorkgroupSizing::Fixed(crate::GpuWorkgroupSize::Threads64),
    }
}

fn certificate() -> TightPlan {
    let theory = Theory::new(
        3,
        zetesis_ferraris::FormulaParts::new(
            vec![
                Node::falsum(),
                Node::atom(0),
                Node::atom(1),
                Node::atom(2),
                Node::implies(1, 0),
                Node::or_pair([1, 4]),
                Node::and_pair([1, 2]),
                Node::implies(6, 0),
                Node::implies(4, 2),
            ],
            Vec::new(),
        )
        .unwrap(),
        vec![8, 5, 7, 1],
        AdmissionLimits::default(),
    )
    .unwrap();
    TightPlan::compile(
        &theory,
        TightPlanLimits::default(),
        &Cancellation::default(),
    )
    .unwrap()
}
fn graph() -> Graph {
    Graph::new(&certificate(), atomic(&wgpu::Limits::default())).unwrap()
}
fn plan(graph: &Graph, count: usize, fresh: bool) -> Plan {
    Plan::new(
        graph,
        count,
        TightGpuLimits::default(),
        &wgpu::Limits::default(),
        fresh,
        7,
    )
    .unwrap()
}

fn candidate_words(
    plan: &Plan,
    graph: &Graph,
    candidates: &[Interpretation],
    cancellation: &Cancellation,
) -> Result<Vec<u32>, GpuError> {
    let mut staging = crate::candidates::Staging::default();
    plan.pack(graph, candidates, &mut staging, u64::MAX, cancellation)?;
    Ok(staging.words().to_vec())
}

#[test]
fn tight_dispatch_requires_a_positive_wait() {
    let graph = graph();
    for fresh in [false, true] {
        for (timeout, admitted) in [
            (std::time::Duration::ZERO, false),
            (std::time::Duration::from_nanos(1), true),
        ] {
            let result = Plan::new(
                &graph,
                2,
                TightGpuLimits {
                    timeout,
                    ..TightGpuLimits::default()
                },
                &wgpu::Limits::default(),
                fresh,
                1,
            );
            assert_eq!(result.is_ok(), admitted);
            if let Err(error) = result {
                assert_eq!(error.kind(), GpuErrorKind::Capacity);
            }
        }
    }
}

// The wire-decoder tests below use candidates containing this fixture's entire
// carrier; dedicated controls supply absent bits and malformed seed shapes.
fn decode_present(
    records: &[u32],
    graph: &Graph,
    plan: &Plan,
    cancellation: &Cancellation,
) -> Result<Vec<TightGpuCheck>, GpuError> {
    let seeds = vec![7; usize::try_from(plan.seeds / 4).unwrap()];
    super::decode(records, graph, plan, &seeds, cancellation).map(|decoded| decoded.checks)
}

#[test]
fn certificate_packing_retains_original_formula_structure() {
    let certificate = certificate();
    let graph = Graph::new(&certificate, atomic(&wgpu::Limits::default())).unwrap();
    let packed = graph.pack(&certificate, &Cancellation::default()).unwrap();
    assert_eq!(
        packed.nodes,
        vec![
            0, 0, 0, 0, 1, 0, 0, 0, 1, 1, 0, 0, 1, 2, 0, 0, 4, 1, 0, 0, 3, 1, 4, 0, 2, 1, 2, 0, 4,
            6, 0, 0, 4, 4, 2, 0
        ]
    );
    assert_eq!(packed.roots, [8, 5, 7, 1]);
    assert_eq!(packed.producers, [1, 4, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    assert_eq!(graph.work, 28);
    assert_eq!(
        plan(&graph, 2, true).params(&graph),
        [3, 9, 4, 3, 1, 0, 28, 7, 0, 0, 0, 0, 0, 0, 0, 0]
    );
}

#[test]
fn valid_rank_choices_do_not_change_cached_producers() {
    let original = certificate();
    let alternate = TightPlan::certify(
        original.theory(),
        &[2, 1, 0],
        TightPlanLimits::default(),
        &Cancellation::default(),
    )
    .unwrap();
    assert_ne!(original.ranks(), alternate.ranks());
    for support in [TightSupport::Atomic, TightSupport::Grouped] {
        let graph = Graph::new(
            &original,
            Packing {
                device: &wgpu::Limits::default(),
                support,
                workgroup_sizing: crate::GpuWorkgroupSizing::Fixed(
                    crate::GpuWorkgroupSize::Threads64,
                ),
            },
        )
        .unwrap();
        let first = graph.pack(&original, &Cancellation::default()).unwrap();
        let second = graph.pack(&alternate, &Cancellation::default()).unwrap();
        assert_eq!(first.producers, second.producers);
        assert_eq!(first.nodes, second.nodes);
        assert_eq!(first.roots, second.roots);
    }
}

#[test]
fn packing_refuses_an_independent_equal_certificate() {
    assert_eq!(
        graph()
            .pack(&certificate(), &Cancellation::default())
            .err()
            .unwrap()
            .kind(),
        GpuErrorKind::Seed
    );
}

#[test]
fn candidate_packing_preserves_repeated_occurrences() {
    let graph = graph();
    let input = [
        Interpretation::new(&graph.theory, [2, 0]).unwrap(),
        Interpretation::new(&graph.theory, [1]).unwrap(),
    ];
    let packed = candidate_words(
        &plan(&graph, 3, true),
        &graph,
        &[input[0].clone(), input[1].clone(), input[0].clone()],
        &Cancellation::default(),
    )
    .unwrap();
    assert_eq!(packed, [5, 2, 5]);
}

#[test]
fn candidate_identity_is_checked_before_encoding() {
    let graph = graph();
    let foreign = Interpretation::new(certificate().theory(), []).unwrap();
    assert_eq!(
        candidate_words(
            &plan(&graph, 1, true),
            &graph,
            &[foreign],
            &Cancellation::default()
        )
        .unwrap_err()
        .kind(),
        GpuErrorKind::Seed
    );
}

#[test]
fn candidate_count_must_match_the_admitted_transport() {
    let graph = graph();
    assert_eq!(
        candidate_words(
            &plan(&graph, 1, true),
            &graph,
            &[],
            &Cancellation::default()
        )
        .unwrap_err()
        .kind(),
        GpuErrorKind::Capacity
    );
}

#[test]
fn empty_carriers_keep_only_required_buffer_padding() {
    let theory = Theory::new(
        0,
        zetesis_ferraris::FormulaParts::new(vec![], Vec::new()).unwrap(),
        vec![],
        AdmissionLimits::default(),
    )
    .unwrap();
    let certificate = TightPlan::compile(
        &theory,
        TightPlanLimits::default(),
        &Cancellation::default(),
    )
    .unwrap();
    let graph = Graph::new(&certificate, atomic(&wgpu::Limits::default())).unwrap();
    let packed = graph.pack(&certificate, &Cancellation::default()).unwrap();
    assert_eq!(packed.nodes, [0; 4]);
    assert_eq!(packed.roots, [0]);
    assert_eq!(packed.producers, [0; 4]);
    assert_eq!(graph.bytes, 36);
    assert_eq!(graph.work, 0);
    assert_eq!(
        candidate_words(
            &plan(&graph, 1, true),
            &graph,
            &[Interpretation::new(&theory, []).unwrap()],
            &Cancellation::default()
        )
        .unwrap(),
        [0]
    );
}

#[test]
fn candidate_word_tails_never_introduce_atoms() {
    for count in [1, 31, 32, 33, 63, 64, 65] {
        let theory = Theory::new(
            count,
            zetesis_ferraris::FormulaParts::new(vec![], Vec::new()).unwrap(),
            vec![],
            AdmissionLimits::default(),
        )
        .unwrap();
        let certificate = TightPlan::compile(
            &theory,
            TightPlanLimits::default(),
            &Cancellation::default(),
        )
        .unwrap();
        let graph = Graph::new(&certificate, atomic(&wgpu::Limits::default())).unwrap();
        let input = [
            Interpretation::new(&theory, 0..count).unwrap(),
            Interpretation::new(&theory, [count - 1]).unwrap(),
        ];
        let packed = candidate_words(
            &plan(&graph, 2, true),
            &graph,
            &input,
            &Cancellation::default(),
        )
        .unwrap();
        let width = count.div_ceil(32);
        assert_eq!(packed.len(), 2 * width);
        assert_eq!(packed[width - 1], u32::MAX >> (31 - (count - 1) % 32));
        assert_eq!(packed[2 * width - 1], 1 << ((count - 1) % 32));
        assert!(packed[width..2 * width - 1].iter().all(|word| *word == 0));
    }
}

#[test]
fn support_storage_uses_packed_world_rows() {
    for (atoms, width) in [
        (0, 0),
        (1, 1),
        (31, 1),
        (32, 1),
        (33, 2),
        (63, 2),
        (64, 2),
        (65, 3),
    ] {
        let theory = Theory::new(
            atoms,
            zetesis_ferraris::FormulaParts::new(vec![], Vec::new()).unwrap(),
            vec![],
            AdmissionLimits::default(),
        )
        .unwrap();
        let certificate = TightPlan::compile(
            &theory,
            TightPlanLimits::default(),
            &Cancellation::default(),
        )
        .unwrap();
        let graph = Graph::new(&certificate, atomic(&wgpu::Limits::default())).unwrap();
        for worlds in [1, 3, 65] {
            let expected = u64::try_from((width * worlds).max(1)).unwrap() * 4;
            assert_eq!(plan(&graph, worlds, false).support, expected);
        }
    }
}

#[test]
fn support_work_charges_both_word_scans() {
    for (atoms, expected) in [
        (0, 0),
        (1, 2),
        (31, 2),
        (32, 2),
        (33, 4),
        (63, 4),
        (64, 4),
        (65, 6),
    ] {
        let theory = Theory::new(
            atoms,
            zetesis_ferraris::FormulaParts::new(vec![], Vec::new()).unwrap(),
            vec![],
            AdmissionLimits::default(),
        )
        .unwrap();
        let certificate = TightPlan::compile(
            &theory,
            TightPlanLimits::default(),
            &Cancellation::default(),
        )
        .unwrap();
        let graph = Graph::new(&certificate, atomic(&wgpu::Limits::default())).unwrap();
        assert_eq!(graph.work, expected);
    }
}

#[test]
fn cold_bytes_include_simultaneous_host_graph_packing() {
    let graph = graph();
    let cold = plan(&graph, 2, true);
    let hot = plan(&graph, 2, false);
    assert_eq!(graph.bytes, 9 * 16 + 4 * 4 + 3 * 16);
    // Parameters, candidates, truth, support, and results and their readback;
    // a plan without update state binds nothing in its place.
    assert_eq!(hot.transport, 64 + 8 + 72 + 8 + 72 + 72);
    assert_eq!(cold.accounted - hot.accounted, graph.bytes);
    assert_eq!(
        hot.accounted,
        graph.bytes + hot.transport + 64 + 8 + 2 * std::mem::size_of::<TightGpuCheck>() as u64
    );
}

#[test]
fn byte_ceiling_includes_its_exact_boundary() {
    let graph = graph();
    for fresh in [false, true] {
        let bytes = plan(&graph, 2, fresh).accounted;
        for (max_batch_bytes, success) in [(bytes, true), (bytes - 1, false)] {
            let result = Plan::new(
                &graph,
                2,
                TightGpuLimits {
                    max_batch_bytes,
                    ..Default::default()
                },
                &wgpu::Limits::default(),
                fresh,
                1,
            );
            assert_eq!(result.is_ok(), success);
        }
    }
}

#[test]
fn full_scan_work_is_required_before_dispatch() {
    let graph = graph();
    for (max_work_per_candidate, success) in [(28, true), (27, false)] {
        assert_eq!(
            Plan::new(
                &graph,
                1,
                TightGpuLimits {
                    max_work_per_candidate,
                    ..Default::default()
                },
                &wgpu::Limits::default(),
                false,
                1
            )
            .is_ok(),
            success
        );
    }
}

#[test]
fn candidate_ceiling_includes_repeated_occurrences() {
    let graph = graph();
    assert!(
        Plan::new(
            &graph,
            2,
            TightGpuLimits {
                max_candidates: 2,
                ..Default::default()
            },
            &wgpu::Limits::default(),
            false,
            1
        )
        .is_ok()
    );
    assert!(
        Plan::new(
            &graph,
            3,
            TightGpuLimits {
                max_candidates: 2,
                ..Default::default()
            },
            &wgpu::Limits::default(),
            false,
            1
        )
        .is_err()
    );
}

#[test]
fn device_storage_limits_apply_before_host_packing() {
    let certificate = certificate();
    let tiny = wgpu::Limits {
        max_storage_buffer_binding_size: 143,
        ..Default::default()
    };
    assert_eq!(
        Graph::new(&certificate, atomic(&tiny))
            .err()
            .unwrap()
            .kind(),
        GpuErrorKind::Capacity
    );
}

#[test]
fn transport_refuses_each_inadequate_device_limit() {
    let graph = graph();
    for field in 0..4 {
        let mut device = wgpu::Limits::default();
        match field {
            0 => device.max_compute_workgroups_per_dimension = 1,
            1 => device.max_storage_buffer_binding_size = 71,
            2 => device.max_uniform_buffer_binding_size = 31,
            _ => device.max_buffer_size = 71,
        }
        assert_eq!(
            Plan::new(&graph, 2, TightGpuLimits::default(), &device, false, 1)
                .err()
                .unwrap()
                .kind(),
            GpuErrorKind::Capacity
        );
    }
}

#[test]
fn integer_overflow_is_a_capacity_refusal() {
    if usize::BITS > 32 {
        assert!(address(usize::MAX).is_err());
    }
    assert!(sum(&[u64::MAX, 1]).is_err());
    let mut graph = graph();
    graph.nodes = u32::MAX;
    assert!(
        Plan::new(
            &graph,
            2,
            TightGpuLimits::default(),
            &wgpu::Limits::default(),
            false,
            1
        )
        .is_err()
    );
}

#[test]
fn zero_epoch_cannot_alias_cleared_result_storage() {
    assert!(
        Plan::new(
            &graph(),
            1,
            TightGpuLimits::default(),
            &wgpu::Limits::default(),
            false,
            0
        )
        .is_err()
    );
}

#[test]
fn false_root_witnesses_use_assertion_order() {
    let graph = graph();
    let plan = plan(&graph, 2, false);
    let records = [
        7,
        0,
        1,
        0,
        28,
        RESULT_MAGIC,
        0,
        0,
        0,
        7,
        1,
        1,
        3,
        28,
        RESULT_MAGIC,
        0,
        0,
        0,
    ];
    let result = decode_present(&records, &graph, &plan, &Cancellation::default()).unwrap();
    assert_eq!(result[0].verdict(), TightVerdict::NotModel { root: 8 });
    assert_eq!(result[1].verdict(), TightVerdict::NotModel { root: 1 });
    assert_eq!(result[0].work(), 28);
}

#[test]
fn all_verdict_kinds_decode_without_losing_witnesses() {
    let graph = graph();
    let plan = plan(&graph, 3, false);
    let records = [
        7,
        0,
        0,
        0,
        28,
        RESULT_MAGIC,
        0,
        0,
        0,
        7,
        1,
        2,
        2,
        28,
        RESULT_MAGIC,
        0,
        0,
        0,
        7,
        2,
        1,
        1,
        28,
        RESULT_MAGIC,
        0,
        0,
        0,
    ];
    let result = decode_present(&records, &graph, &plan, &Cancellation::default()).unwrap();
    assert_eq!(
        result
            .iter()
            .map(TightGpuCheck::verdict)
            .collect::<Vec<_>>(),
        [
            TightVerdict::Stable,
            TightVerdict::Residual {
                unsupported_atom: 2
            },
            TightVerdict::NotModel { root: 5 }
        ]
    );
}

#[test]
fn corrupt_records_never_produce_a_partial_batch() {
    let graph = graph();
    let plan = plan(&graph, 2, false);
    let valid = [
        7,
        0,
        0,
        0,
        28,
        RESULT_MAGIC,
        0,
        0,
        0,
        7,
        1,
        2,
        2,
        28,
        RESULT_MAGIC,
        0,
        0,
        0,
    ];
    // The second record's epoch, slot, status, witness, work and marker, a
    // route other than complete without reuse, an evaluation receipt, and a
    // seeded record without the update route allowed.
    for (index, value) in [
        (9, 0),
        (10, 0),
        (11, 3),
        (12, 3),
        (13, 29),
        (14, 0),
        (11, 0),
        (15, ROUTE_DENSE),
        (15, ROUTE_UPDATE),
        (15, ROUTE_BEYOND_THRESHOLD),
        (15, 4),
        (16, 1),
        (17, 1),
    ] {
        let mut corrupt = valid;
        corrupt[index] = value;
        assert_eq!(
            decode_present(&corrupt, &graph, &plan, &Cancellation::default())
                .unwrap_err()
                .kind(),
            GpuErrorKind::Readback
        );
    }
    assert_eq!(
        decode_present(&valid[..17], &graph, &plan, &Cancellation::default())
            .unwrap_err()
            .kind(),
        GpuErrorKind::Readback
    );
}

#[test]
fn out_of_range_root_ordinals_are_readback_failures() {
    let graph = graph();
    let plan = plan(&graph, 1, false);
    assert_eq!(
        decode_present(
            &[7, 0, 1, 4, 28, RESULT_MAGIC, 0, 0, 0],
            &graph,
            &plan,
            &Cancellation::default()
        )
        .unwrap_err()
        .kind(),
        GpuErrorKind::Readback
    );
}

#[test]
fn cancellation_prevents_completed_results() {
    let certificate = certificate();
    let graph = Graph::new(&certificate, atomic(&wgpu::Limits::default())).unwrap();
    let plan = plan(&graph, 1, true);
    let cancellation = Cancellation::default();
    cancellation.cancel();
    let input = [Interpretation::new(&graph.theory, []).unwrap()];
    for error in [
        graph.pack(&certificate, &cancellation).err().unwrap(),
        candidate_words(&plan, &graph, &input, &cancellation).unwrap_err(),
        decode_present(
            &[7, 0, 0, 0, 28, RESULT_MAGIC, 0, 0, 0],
            &graph,
            &plan,
            &cancellation,
        )
        .unwrap_err(),
    ] {
        assert_eq!(error.interruption, Some(zetesis_algebra::Stop::Cancelled));
    }
}

#[test]
fn absent_residual_witnesses_are_readback_failures() {
    let graph = graph();
    let plan = plan(&graph, 2, false);
    let records = [
        7,
        0,
        2,
        2,
        28,
        RESULT_MAGIC,
        0,
        0,
        0,
        7,
        1,
        2,
        2,
        28,
        RESULT_MAGIC,
        0,
        0,
        0,
    ];
    let present = Interpretation::new(&graph.theory, [0, 1, 2]).unwrap();
    let absent = Interpretation::new(&graph.theory, [0, 1]).unwrap();
    let mut staging = crate::candidates::Staging::default();
    plan.pack(
        &graph,
        &[present.clone(), absent],
        &mut staging,
        u64::MAX,
        &Cancellation::default(),
    )
    .unwrap();
    let error = super::decode(
        &records,
        &graph,
        &plan,
        staging.words(),
        &Cancellation::default(),
    )
    .unwrap_err();
    assert_eq!(error.kind(), GpuErrorKind::Readback);
    let capacity = staging.capacity();
    let next = Interpretation::new(&graph.theory, [2]).unwrap();
    plan.pack(
        &graph,
        &[present, next],
        &mut staging,
        u64::MAX,
        &Cancellation::default(),
    )
    .unwrap();
    assert_eq!(staging.capacity(), capacity);
    assert_eq!(staging.words(), [7, 4]);
    assert!(
        super::decode(
            &records,
            &graph,
            &plan,
            staging.words(),
            &Cancellation::default()
        )
        .is_ok()
    );
}

#[test]
fn malformed_candidate_storage_cannot_validate_receipts() {
    let graph = graph();
    let plan = plan(&graph, 1, false);
    assert_eq!(
        super::decode(
            &[7, 0, 0, 0, 28, RESULT_MAGIC, 0, 0, 0],
            &graph,
            &plan,
            &[],
            &Cancellation::default()
        )
        .unwrap_err()
        .kind(),
        GpuErrorKind::Readback
    );
}

fn empty_graph() -> Graph {
    let theory = Theory::new(
        0,
        zetesis_ferraris::FormulaParts::new(vec![], Vec::new()).unwrap(),
        vec![],
        AdmissionLimits::default(),
    )
    .unwrap();
    let certificate = TightPlan::compile(
        &theory,
        TightPlanLimits::default(),
        &Cancellation::default(),
    )
    .unwrap();
    Graph::new(&certificate, atomic(&wgpu::Limits::default())).unwrap()
}

#[test]
fn empty_storage_padding_never_becomes_a_witness() {
    let graph = empty_graph();
    let empty = plan(&graph, 1, false);
    let cancellation = Cancellation::default();
    let stable = super::decode(
        &[7, 0, STATUS_STABLE, 0, 0, RESULT_MAGIC, 0, 0, 0],
        &graph,
        &empty,
        &[0],
        &cancellation,
    )
    .unwrap()
    .checks;
    assert_eq!(stable[0].verdict(), TightVerdict::Stable);
    assert_eq!(stable[0].work(), 0);
    for status in [STATUS_NOT_MODEL, STATUS_RESIDUAL] {
        let error = super::decode(
            &[7, 0, status, 0, 0, RESULT_MAGIC, 0, 0, 0],
            &graph,
            &empty,
            &[0],
            &cancellation,
        )
        .unwrap_err();
        assert_eq!(error.kind(), GpuErrorKind::Readback);
    }

    // Zero is a valid ordinal when an actual asserted root occupies it.
    let theory = Theory::new(
        0,
        zetesis_ferraris::FormulaParts::new(vec![Node::falsum()], Vec::new()).unwrap(),
        vec![0],
        AdmissionLimits::default(),
    )
    .unwrap();
    let certificate =
        TightPlan::compile(&theory, TightPlanLimits::default(), &cancellation).unwrap();
    let graph = Graph::new(&certificate, atomic(&wgpu::Limits::default())).unwrap();
    let asserted = plan(&graph, 1, false);
    let result = super::decode(
        &[7, 0, STATUS_NOT_MODEL, 0, 2, RESULT_MAGIC, 0, 0, 0],
        &graph,
        &asserted,
        &[0],
        &cancellation,
    )
    .unwrap()
    .checks;
    assert_eq!(result[0].verdict(), TightVerdict::NotModel { root: 0 });
}

#[test]
fn uniform_storage_requires_its_full_size() {
    let graph = empty_graph();
    for (max_buffer_size, admitted) in [(64, true), (63, false)] {
        let device = wgpu::Limits {
            max_buffer_size,
            ..Default::default()
        };
        let result = Plan::new(&graph, 1, TightGpuLimits::default(), &device, false, 1);
        assert_eq!(result.is_ok(), admitted);
        match result {
            Ok(plan) => {
                // Every storage buffer fits even the smaller limit. Only the
                // uniform's independent 64-byte requirement separates the cases.
                assert_eq!(
                    (plan.seeds, plan.truth, plan.support, plan.results),
                    (4, 4, 4, 36)
                );
            }
            Err(error) => {
                assert_eq!(error.kind(), GpuErrorKind::Capacity);
                assert_eq!(
                    error.detail(),
                    "tight uniform buffer exceeds granted device limits"
                );
            }
        }
    }
}

#[test]
fn result_addressing_has_an_independent_ceiling() {
    let graph = empty_graph();
    let device = wgpu::Limits {
        max_compute_workgroups_per_dimension: u32::MAX,
        max_buffer_size: u64::MAX,
        max_storage_buffer_binding_size: u64::MAX,
        ..Default::default()
    };
    let limits = TightGpuLimits {
        max_candidates: usize::MAX,
        max_batch_bytes: u64::MAX,
        ..Default::default()
    };
    // Only arithmetic plans are created. No candidate or result buffer is
    // allocated for these deliberately hypothetical device dimensions.
    let largest = usize::try_from(u32::MAX).unwrap() / RESULT_WORDS;
    let boundary = Plan::new(&graph, largest, limits, &device, false, 1).unwrap();
    assert_eq!(boundary.results, u64::try_from(largest).unwrap() * 9 * 4);
    assert_eq!(
        (boundary.seeds, boundary.truth, boundary.support),
        (4, 4, 4)
    );
    let error = Plan::new(&graph, largest + 1, limits, &device, false, 1)
        .err()
        .unwrap();
    assert_eq!(error.kind(), GpuErrorKind::Capacity);
    assert_eq!(error.detail(), "tight world offset exceeds u32");
}

mod grouping_tests;

#[test]
fn native_tight_rows_retain_tail_and_complete_scan_allowance() {
    use zetesis_ferraris::{FormulaParts, OperandSpan};
    let theory = Theory::new(
        3,
        FormulaParts::new(
            vec![
                Node::atom(0),
                Node::atom(1),
                Node::atom(2),
                Node::and_span(OperandSpan {
                    start: 0,
                    length: 65,
                }),
                Node::implies(3, 2),
            ],
            (0..65).map(|i| i % 2).collect(),
        )
        .unwrap(),
        vec![0, 1, 4],
        AdmissionLimits::default(),
    )
    .unwrap();
    let certificate = TightPlan::compile(
        &theory,
        TightPlanLimits::default(),
        &Cancellation::default(),
    )
    .unwrap();
    for support in [TightSupport::Atomic, TightSupport::Grouped] {
        let device = wgpu::Limits::default();
        let graph = Graph::new(
            &certificate,
            Packing {
                device: &device,
                support,
                workgroup_sizing: crate::GpuWorkgroupSizing::Fixed(
                    crate::GpuWorkgroupSize::Threads64,
                ),
            },
        )
        .unwrap();
        let packed = graph.pack(&certificate, &Cancellation::default()).unwrap();
        assert_eq!(graph.nodes, 5);
        assert_eq!(graph.node_bytes, 4 * (20 + 65));
        assert_eq!(&packed.nodes[12..16], &[5, 0, 65, 0]);
        assert_eq!(
            &packed.nodes[20..],
            &(0..65).map(|i| i % 2).collect::<Vec<_>>()
        );
        assert_eq!(graph.edges, 67);
        assert_eq!(graph.work, 5 + 67 + 3 + graph.producers + 2);
        let required = Plan::new(&graph, 1, TightGpuLimits::default(), &device, true, 1)
            .unwrap()
            .accounted;
        for (limit, accepted) in [(required - 1, false), (required, true)] {
            assert_eq!(
                Plan::new(
                    &graph,
                    1,
                    TightGpuLimits {
                        max_batch_bytes: limit,
                        ..TightGpuLimits::default()
                    },
                    &device,
                    true,
                    1
                )
                .is_ok(),
                accepted
            );
        }
        for (limit, accepted) in [
            (u64::from(graph.work) - 1, false),
            (u64::from(graph.work), true),
        ] {
            assert_eq!(
                Plan::new(
                    &graph,
                    1,
                    TightGpuLimits {
                        max_work_per_candidate: limit,
                        ..TightGpuLimits::default()
                    },
                    &device,
                    true,
                    1
                )
                .is_ok(),
                accepted
            );
        }
    }
}

#[test]
fn threshold_producer_bodies_use_physical_result_addresses() {
    use zetesis_ferraris::{FormulaNodes, FormulaParts, NodeView, Threshold};
    let mut nodes = FormulaNodes::new(
        FormulaParts::new(vec![Node::atom(0), Node::atom(1), Node::atom(2)], vec![]).unwrap(),
    );
    let mut transaction = nodes.transaction();
    let mut roots = vec![0];
    for atom in 0..2 {
        let body = transaction
            .push(
                NodeView::Threshold(Threshold {
                    conditions: &[atom, atom],
                    weights: &[1, 2],
                    bound: 2,
                }),
                usize::MAX,
                usize::MAX,
            )
            .unwrap();
        roots.push(
            transaction
                .push(NodeView::Implies(body, atom + 1), usize::MAX, usize::MAX)
                .unwrap(),
        );
    }
    transaction.commit();
    let theory = Theory::new(3, nodes.into_parts(), roots, AdmissionLimits::default()).unwrap();
    let certificate = TightPlan::compile(
        &theory,
        TightPlanLimits::default(),
        &Cancellation::default(),
    )
    .unwrap();
    for support in [TightSupport::Atomic, TightSupport::Grouped] {
        let graph = Graph::new(
            &certificate,
            Packing {
                device: &wgpu::Limits::default(),
                support,
                workgroup_sizing: crate::GpuWorkgroupSizing::Fixed(
                    crate::GpuWorkgroupSize::Threads64,
                ),
            },
        )
        .unwrap();
        let packed = graph.pack(&certificate, &Cancellation::default()).unwrap();
        assert_eq!(graph.nodes as usize, theory.nodes().len());
        for record in packed
            .producers
            .as_chunks::<4>()
            .0
            .iter()
            .take(graph.producers as usize)
        {
            if record[2] != 0 {
                let physical = record[1] as usize;
                assert_eq!(packed.nodes[physical * 4], 7);
                let root = packed.roots[record[0] as usize];
                assert_eq!(packed.nodes[root as usize * 4 + 1], record[1]);
            }
        }
    }
}

#[test]
fn ordinal_producer_bodies_use_physical_result_addresses() {
    use zetesis_ferraris::{ExtremumCutRule, ExtremumRow, FormulaNodes, FormulaParts, NodeView};
    let mut nodes = FormulaNodes::new(
        FormulaParts::new(vec![Node::atom(0), Node::atom(1), Node::atom(2)], vec![]).unwrap(),
    );
    let mut transaction = nodes.transaction();
    let mut roots = vec![0];
    for atom in 0..2 {
        let body = transaction
            .push_extremum_cut_family_range(
                ExtremumRow {
                    conditions: &[atom, atom],
                    ranks: &[1, 3],
                    rank_count: 4,
                },
                &[ExtremumCutRule::Prefix(2)],
                usize::MAX,
                usize::MAX,
            )
            .unwrap()
            .start;
        roots.push(
            transaction
                .push(NodeView::Implies(body, atom + 1), usize::MAX, usize::MAX)
                .unwrap(),
        );
    }
    transaction.commit();
    let theory = Theory::new(3, nodes.into_parts(), roots, AdmissionLimits::default()).unwrap();
    let certificate = TightPlan::compile(
        &theory,
        TightPlanLimits::default(),
        &Cancellation::default(),
    )
    .unwrap();
    for support in [TightSupport::Atomic, TightSupport::Grouped] {
        let graph = Graph::new(
            &certificate,
            Packing {
                device: &wgpu::Limits::default(),
                support,
                workgroup_sizing: crate::GpuWorkgroupSizing::Fixed(
                    crate::GpuWorkgroupSize::Threads64,
                ),
            },
        )
        .unwrap();
        let packed = graph.pack(&certificate, &Cancellation::default()).unwrap();
        assert_eq!(graph.nodes as usize, theory.nodes().len());
        for record in packed
            .producers
            .as_chunks::<4>()
            .0
            .iter()
            .take(graph.producers as usize)
        {
            if record[2] != 0 {
                let physical = record[1] as usize;
                assert_eq!(packed.nodes[physical * 4], 8);
                let root = packed.roots[record[0] as usize];
                assert_eq!(packed.nodes[root as usize * 4 + 1], record[1]);
            }
        }
    }
}

#[test]
fn dependency_schedule_preserves_ids_and_charges_cold_storage() {
    let certificate = certificate();
    let device = wgpu::Limits::default();
    let mut graph = Graph::new(&certificate, atomic(&device)).unwrap();
    let mut selected = plan(&graph, 2, true);
    let serial_bytes = selected.accounted;
    let packed = graph
        .prepare(
            &certificate,
            TightGpuLimits::default(),
            &device,
            &mut selected,
            &Cancellation::default(),
        )
        .unwrap();
    assert_eq!(graph.levels, 3);
    assert_eq!(selected.levels, 3);
    assert_eq!(selected.work, 31);
    // The scheduled roots twice, resident and packing. The schedule is too
    // narrow for the update route, so the per-head producer counter its
    // admission reserved is released.
    assert_eq!(selected.accounted, serial_bytes + 104);
    assert_eq!(
        packed.roots,
        [8, 5, 7, 1, 0, 4, 6, 9, 0, 1, 2, 3, 4, 6, 5, 7, 8]
    );
    // Header word 3 holds each node's position in the level order.
    let order = &packed.roots[4 + 3 + 1..];
    for (position, &node) in order.iter().enumerate() {
        assert_eq!(packed.nodes[node as usize * 4 + 3] as usize, position);
    }
    assert_eq!(selected.params(&graph)[5], 3);
}

#[test]
fn cold_schedule_falls_back_at_serial_byte_and_work_boundaries() {
    let certificate = certificate();
    let device = wgpu::Limits::default();
    let graph = Graph::new(&certificate, atomic(&device)).unwrap();
    let serial = plan(&graph, 2, true);
    for limits in [
        TightGpuLimits {
            max_batch_bytes: serial.accounted,
            ..TightGpuLimits::default()
        },
        TightGpuLimits {
            max_work_per_candidate: u64::from(graph.work),
            ..TightGpuLimits::default()
        },
    ] {
        let mut graph = Graph::new(&certificate, atomic(&device)).unwrap();
        let mut selected = Plan::new(&graph, 2, limits, &device, true, 7).unwrap();
        let packed = graph
            .prepare(
                &certificate,
                limits,
                &device,
                &mut selected,
                &Cancellation::default(),
            )
            .unwrap();
        assert_eq!(graph.levels, 0);
        assert_eq!(selected.levels, 0);
        assert_eq!(selected.work, 28);
        assert_eq!(selected.accounted, serial.accounted);
        assert_eq!(packed.roots, [8, 5, 7, 1]);
    }
}

#[test]
fn resident_schedule_can_use_serial_work_but_retains_its_real_bytes() {
    let certificate = certificate();
    let device = wgpu::Limits::default();
    let mut graph = Graph::new(&certificate, atomic(&device)).unwrap();
    let serial_hot = plan(&graph, 2, false).accounted;
    let mut cold = plan(&graph, 2, true);
    graph
        .prepare(
            &certificate,
            TightGpuLimits::default(),
            &device,
            &mut cold,
            &Cancellation::default(),
        )
        .unwrap();
    let limits = TightGpuLimits {
        max_work_per_candidate: u64::from(graph.work),
        ..TightGpuLimits::default()
    };
    let selected = Plan::new(&graph, 2, limits, &device, false, 8).unwrap();
    assert_eq!(selected.levels, 0);
    assert_eq!(selected.work, 28);
    assert_eq!(graph.levels, 3);
    assert_eq!(selected.accounted, serial_hot + 52);
    let limits = TightGpuLimits {
        max_batch_bytes: serial_hot,
        ..limits
    };
    assert_eq!(
        Plan::new(&graph, 2, limits, &device, false, 8)
            .err()
            .unwrap()
            .kind(),
        GpuErrorKind::Capacity
    );
}

#[test]
fn optional_schedule_work_uses_authored_and_wire_ceilings() {
    let mut graph = graph();
    let device = wgpu::Limits::default();
    // Synthetic work dimensions exercise the host gate without constructing
    // huge source graphs or changing any transport dimension.
    for (work, levels, ceiling, expected_levels, expected_work) in [
        (0, 0, 0, 0, 0),
        (0, 1, 0, 0, 0),
        (7, 0, 7, 0, 7),
        (7, 2, 9, 2, 9),
        (7, 2, 8, 0, 7),
        (u32::MAX - 1, 1, u64::from(u32::MAX), 1, u32::MAX),
        (u32::MAX, 1, u64::MAX, 0, u32::MAX),
    ] {
        graph.work = work;
        graph.levels = levels;
        let selected = Plan::new(
            &graph,
            1,
            TightGpuLimits {
                max_work_per_candidate: ceiling,
                ..TightGpuLimits::default()
            },
            &device,
            false,
            1,
        )
        .unwrap();
        assert_eq!(selected.levels, expected_levels);
        assert_eq!(selected.work, expected_work);
        assert_eq!(selected.allowance, expected_work);
        assert_eq!(selected.params(&graph)[6], expected_work);
        assert_eq!(graph.levels, levels);
    }
}

#[test]
fn pure_chain_needs_no_level_storage() {
    let mut nodes = vec![Node::atom(0)];
    for index in 1..128 {
        nodes.push(Node::and_pair([index - 1, index - 1]));
    }
    let theory = Theory::new(
        1,
        zetesis_ferraris::FormulaParts::new(nodes, vec![]).unwrap(),
        vec![],
        AdmissionLimits::default(),
    )
    .unwrap();
    let certificate = TightPlan::compile(
        &theory,
        TightPlanLimits::default(),
        &Cancellation::default(),
    )
    .unwrap();
    let device = wgpu::Limits::default();
    let mut graph = Graph::new(&certificate, atomic(&device)).unwrap();
    let mut selected = plan(&graph, 1, true);
    let bytes = selected.accounted;
    let packed = graph
        .prepare(
            &certificate,
            TightGpuLimits::default(),
            &device,
            &mut selected,
            &Cancellation::default(),
        )
        .unwrap();
    assert_eq!(graph.levels, 0);
    assert_eq!(selected.accounted, bytes);
    assert_eq!(packed.roots, [0]);
}

#[test]
fn interrupted_schedule_preparation_retains_no_publishable_buffers() {
    let certificate = certificate();
    let device = wgpu::Limits::default();
    let mut graph = Graph::new(&certificate, atomic(&device)).unwrap();
    let mut selected = plan(&graph, 1, true);
    let cancellation = Cancellation::default();
    cancellation.cancel();
    assert_eq!(
        graph
            .prepare(
                &certificate,
                TightGpuLimits::default(),
                &device,
                &mut selected,
                &cancellation
            )
            .err()
            .unwrap()
            .interruption,
        Some(zetesis_algebra::Stop::Cancelled)
    );
    assert_eq!(graph.levels, 0);
}

#[test]
fn prefix_admission_respects_independent_layout_ceilings() {
    let graph = graph();
    for fresh in [false, true] {
        let bytes = plan(&graph, 3, fresh).accounted;
        let limits = TightGpuLimits {
            max_batch_bytes: bytes,
            ..Default::default()
        };
        for (candidate_limit, device_limit, expected) in [(8, 8, 3), (2, 8, 2), (8, 1, 1)] {
            let device = wgpu::Limits {
                max_compute_workgroups_per_dimension: device_limit,
                ..Default::default()
            };
            let limits = TightGpuLimits {
                max_candidates: candidate_limit,
                ..limits
            };
            let selected = crate::candidates::BatchSize::Prefix(8)
                .select(limits.max_candidates, &Cancellation::default(), |count| {
                    Plan::new(&graph, count, limits, &device, fresh, 1)
                })
                .unwrap();
            assert_eq!(selected.worlds, expected);
        }
        let limits = TightGpuLimits {
            max_work_per_candidate: u64::from(graph.work) - 1,
            ..limits
        };
        assert!(
            crate::candidates::BatchSize::Prefix(8)
                .select(limits.max_candidates, &Cancellation::default(), |count| {
                    Plan::new(&graph, count, limits, &wgpu::Limits::default(), fresh, 1)
                })
                .is_err()
        );
    }
}

#[test]
fn retained_truth_work_falls_back_without_new_storage() {
    let graph = graph();
    let original = plan(&graph, 2, false);
    let full_work = original.work;
    assert_eq!(full_work, 28);
    let extra = 32;
    for (ceiling, reuse) in [
        (u64::from(full_work), false),
        (u64::from(full_work + extra), true),
    ] {
        let mut selected = plan(&graph, 2, false);
        selected.reuse_original_truth(&graph, ceiling);
        assert_eq!(selected.original_truth_reused, reuse);
        assert_eq!(selected.work, full_work + if reuse { extra } else { 0 });
        assert_eq!(selected.accounted, original.accounted);
        assert_eq!(selected.transport, original.transport);
        assert_eq!(selected.params(&graph)[6], selected.work);
    }
}

#[test]
fn retained_truth_work_overflow_keeps_complete_scan() {
    let graph = graph();
    let mut selected = plan(&graph, 2, false);
    selected.work = u32::MAX;
    selected.reuse_original_truth(&graph, u64::MAX);
    assert!(!selected.original_truth_reused);
    assert_eq!(selected.work, u32::MAX);
}

#[test]
fn retained_truth_refusal_preserves_an_existing_reuse_plan() {
    let graph = graph();
    let mut selected = plan(&graph, 2, false);
    selected.reuse_original_truth(&graph, u64::MAX);
    assert!(selected.original_truth_reused);
    let before = (
        selected.work,
        selected.allowance,
        selected.accounted,
        selected.transport,
        selected.params(&graph),
    );
    selected.reuse_original_truth(&graph, 0);
    assert!(selected.original_truth_reused);
    assert_eq!(
        (
            selected.work,
            selected.allowance,
            selected.accounted,
            selected.transport,
            selected.params(&graph),
        ),
        before
    );
}

#[test]
fn retained_truth_work_accepts_the_wire_ceiling() {
    let graph = graph();
    // This fixture's retained-truth increment is 32, independently recorded in
    // retained_truth_work_falls_back_without_new_storage above.
    for (initial, ceiling, accepted) in [
        (u32::MAX - 32, u64::from(u32::MAX), true),
        (u32::MAX - 32, u64::from(u32::MAX) - 1, false),
        (u32::MAX - 31, u64::MAX, false),
    ] {
        let mut selected = plan(&graph, 2, false);
        let allowance = selected.allowance;
        selected.work = initial;
        selected.reuse_original_truth(&graph, ceiling);
        assert_eq!(selected.original_truth_reused, accepted);
        assert_eq!(selected.work, if accepted { u32::MAX } else { initial });
        assert_eq!(
            selected.allowance,
            if accepted { u32::MAX } else { allowance }
        );
        assert_eq!(selected.params(&graph)[6], selected.work);
    }
}

#[test]
fn dispatch_call_keeps_its_original_borrowed_layout() {
    use super::super::transport::Call;
    use std::mem::{align_of, offset_of, size_of};
    use zetesis_algebra::words::Words;

    struct Original<'a> {
        seeds: &'a [u32],
        plan: &'a Plan,
    }
    assert_eq!(size_of::<Call<'_>>(), size_of::<Original<'_>>());
    assert_eq!(align_of::<Call<'_>>(), align_of::<Original<'_>>());
    assert_eq!(offset_of!(Call<'_>, seeds), offset_of!(Original<'_>, seeds));
    assert_eq!(offset_of!(Call<'_>, plan), offset_of!(Original<'_>, plan));
    let graph = graph();
    let plan = plan(&graph, 2, true);
    let candidates = [
        Interpretation::new(&graph.theory, [0]).unwrap(),
        Interpretation::new(&graph.theory, [1, 2]).unwrap(),
    ];
    let mut staging = crate::candidates::Staging::default();
    plan.pack(
        &graph,
        &candidates,
        &mut staging,
        u64::MAX,
        &Cancellation::default(),
    )
    .unwrap();
    let call = Call {
        seeds: Words::new(staging.words()),
        plan: &plan,
    };
    assert_eq!(
        (call.seeds.as_ptr(), call.seeds.len()),
        (staging.words().as_ptr(), staging.words().len())
    );
    assert!(std::ptr::eq(call.plan, &raw const plan));
    assert_eq!(&*call.seeds, &[1, 6]);
}

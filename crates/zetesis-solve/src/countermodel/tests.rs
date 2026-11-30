use super::*;

mod batch_orchestration_tests;
mod certificate_limits_tests;
mod certificate_order_tests;
mod partial_batch_tests;
mod test_harness;

#[test]
fn search_limits_follow_their_named_owner_allowances() {
    let limits = search_limits(&SolveConfig {
        max_candidate_bytes: 1024,
        max_reduct_bytes: 2048,
        ..SolveConfig::default()
    });
    assert_eq!(limits.max_native_narrowing_bytes, 1024);
    assert_eq!(limits.max_reduct_bytes, 2048);
}

#[test]
fn learned_tiers_grow_with_the_candidate_allowance() {
    let limits = |bytes| {
        search_limits(&SolveConfig {
            max_candidate_bytes: bytes,
            ..SolveConfig::default()
        })
        .learning
    };
    assert_eq!(limits(1024), zetesis_ferraris::LearningLimits::DEFAULT);
    assert_eq!(limits(512 << 20).tier_rows, 512);
}

#[test]
fn used_core_allowance_reaches_the_existing_ledger() {
    for conflict_event_bytes in [0, 65_536] {
        let limits = search_limits(&SolveConfig {
            conflict_core: zetesis_ferraris::ConflictCore::Used,
            conflict_event_bytes,
            ..SolveConfig::default()
        });
        assert_eq!(
            limits.learning.conflict_core,
            zetesis_ferraris::ConflictCore::Used
        );
        assert_eq!(limits.learning.conflict_event_bytes, conflict_event_bytes);
    }
}

#[test]
fn disabled_learning_does_not_enable_a_used_event() {
    let limits = search_limits(&SolveConfig {
        learning: false,
        conflict_core: zetesis_ferraris::ConflictCore::Used,
        conflict_event_bytes: 65_536,
        ..SolveConfig::default()
    });
    assert_eq!(
        limits.learning,
        zetesis_ferraris::LearningLimits::disabled()
    );
}

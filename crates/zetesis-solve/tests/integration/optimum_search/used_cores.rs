//! Conflict-source policy preserves complete full-model families and optimal
//! ties. Actual Used certification is asserted in Ferraris's closure tests;
//! these session tests do not infer route coverage from equal output alone.

use super::*;
use zetesis_ferraris::ConflictCore;

const POLICIES: [(ConflictCore, u64); 5] = [
    (ConflictCore::Off, 0),
    (ConflictCore::Full, 0),
    (ConflictCore::Minimized, 0),
    (ConflictCore::Used, 0),
    (ConflictCore::Used, 1 << 20),
];

#[test]
fn conflict_policies_keep_complete_hidden_atom_families() {
    for (source, expected_count) in [
        ("{a;b}. :- a,b. #show.", 3),
        ("a :- b. b :- a. #show.", 1),
        ("a. :- a. #show.", 0),
    ] {
        let program = Program::new(source);
        for (input, config) in program.routes() {
            let (baseline, expected, _) = run(input, config, OptimumSearch::Inclusive, 0);
            let full: Family = baseline.iter().cloned().collect();
            assert_eq!(baseline.len(), expected_count);
            assert_eq!(full.len(), expected_count);
            assert_eq!(expected.completion(), Some(Completion::Exhausted));
            assert_eq!(
                expected.complete_answer_count(),
                Some(u64::try_from(expected_count).unwrap())
            );
            for (conflict_core, conflict_event_bytes) in POLICIES {
                let config = SolveConfig {
                    conflict_core,
                    conflict_event_bytes,
                    ..config
                };
                let (answers, outcome, _) = run(input, config, OptimumSearch::Inclusive, 0);
                assert_eq!(answers.len(), expected_count, "{source} {config:?}");
                assert_eq!(
                    answers.into_iter().collect::<Family>(),
                    full,
                    "full hidden atoms: {source} {config:?}"
                );
                assert_eq!(outcome.completion(), Some(Completion::Exhausted));
                assert_eq!(
                    outcome.complete_answer_count(),
                    expected.complete_answer_count()
                );
                assert_eq!(outcome.retained_models(), expected.retained_models());
            }
        }
    }
}

#[test]
fn conflict_policies_keep_complete_optimal_ties_in_every_schedule() {
    for (source, expected_ties) in [(PAIRS, 3), (PRIORITIES, 2), (SINGLE, 1)] {
        let program = Program::new(source);
        for (input, config) in program.routes() {
            let (answers, baseline, _) = run(input, config, OptimumSearch::Inclusive, 0);
            let expected: Family = answers.iter().cloned().collect();
            assert_eq!(answers.len(), expected_ties);
            assert_eq!(expected.len(), expected_ties);
            assert_eq!(baseline.completion(), Some(Completion::Exhausted));
            assert!(baseline.optimum_proved());
            for (conflict_core, conflict_event_bytes) in POLICIES {
                let config = SolveConfig {
                    conflict_core,
                    conflict_event_bytes,
                    ..config
                };
                for schedule in SCHEDULES {
                    let (answers, outcome, _) = run(input, config, schedule, 0);
                    assert_eq!(
                        answers.len(),
                        expected_ties,
                        "{source} {config:?} {schedule:?}"
                    );
                    assert_eq!(
                        answers.into_iter().collect::<Family>(),
                        expected,
                        "{source} {config:?} {schedule:?}"
                    );
                    assert_eq!(outcome.completion(), Some(Completion::Exhausted));
                    assert!(outcome.optimum_proved());
                    assert_eq!(costs(&outcome), costs(&baseline));
                    assert_eq!(
                        outcome.incumbent().unwrap().tied_models,
                        u64::try_from(expected_ties).unwrap()
                    );
                    assert!(!outcome.incumbent().unwrap().ties_pruned);
                    assert_eq!(
                        outcome.complete_answer_count(),
                        baseline.complete_answer_count()
                    );
                }
            }
        }
    }
}

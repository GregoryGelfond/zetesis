//! An expired search deadline still yields an incumbent the search already verified.

use std::num::NonZeroUsize;
use std::time::{Duration, Instant};

use zetesis_algebra::Cancellation;
use zetesis_reference_support::formula;
use zetesis_solve::{Backend, Completion, Interruption, PreparedInput, Session, SolveConfig};
use zetesis_stable::Incomplete;

const KNAPSACK: &str = include_str!("../fixtures/interrupted-knapsack.lp");

/// One second is the shortest whole-second process limit. On one CPU thread,
/// release search of this knapsack was still unproved after 45 seconds.
/// An incumbent was already retained within 50 milliseconds in release and
/// within 100 milliseconds in debug.
const SEARCH_LIMIT: Duration = Duration::from_secs(1);

#[test]
fn expired_deadline_yields_verified_incumbent() {
    let admitted = formula(KNAPSACK);
    let cancellation = Cancellation::with_deadline(Instant::now() + SEARCH_LIMIT).unwrap();
    let mut session = Session::new(
        PreparedInput::formula(&admitted),
        SolveConfig {
            backend: Backend::Cpu,
            workers: NonZeroUsize::new(1).unwrap(),
            models: 1,
            ..SolveConfig::default()
        },
        cancellation,
    )
    .unwrap();
    let answer = session
        .next()
        .expect("a verified incumbent")
        .expect("yielding the incumbent");
    assert!(session.next().is_none());
    let outcome = session.outcome().unwrap();
    assert_eq!(outcome.completion(), Some(Completion::Interrupted));
    assert!(matches!(
        outcome.interruption(),
        Some(Interruption::Countermodel(Incomplete::Deadline))
    ));
    assert!(!outcome.optimum_proved());
    assert!(outcome.retained_models() >= 1);
    let score = answer.score().expect("the incumbent is scored");
    assert_eq!(
        outcome.incumbent().expect("retained score").score.costs(),
        score.costs()
    );
    let predicates: Vec<_> = answer
        .interpretation()
        .atoms()
        .iter()
        .map(|atom| atom.predicate().name().to_owned())
        .collect();
    assert!(
        predicates
            .iter()
            .any(|name| name == "item" || name == "pack"),
        "the yielded incumbent is a model of the knapsack: {predicates:?}"
    );
}

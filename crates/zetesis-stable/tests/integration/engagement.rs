//! A parallel region walk engages its workers at the first boundary at which
//! the coordinator's charged search work reaches the walk's threshold: between
//! two of its steps, or before a narrowing of a leaf's proper-subset query,
//! whose pending regions the workers then serve. Only the coordinator's own
//! work counts, so where a walk engages is a function of the program, the
//! worker count and the threshold: the same on every run, host and load.

use zetesis_ferraris::Theory;
use zetesis_reference_support::formula;
use zetesis_stable::{
    Cancellation, Engagement, Limits, QueryDivision, RegionWalkEngagement, StableModels,
};
use zetesis_test_support::counts::nonzero as workers;

use crate::support::choice_theories::choices;

const PARITY: &str = include_str!("../../../../corpus/standalone/two-qbf/variant-02.lp");

/// Two region workers over `theory`, started as `engagement` says.
fn walk(theory: &Theory, engagement: Engagement) -> StableModels {
    StableModels::with_region_workers_engaging(
        theory,
        workers(2),
        engagement,
        Limits::default(),
        Cancellation::default(),
    )
    .unwrap()
}

fn record(search: &StableModels) -> RegionWalkEngagement {
    search
        .statistics()
        .regions
        .unwrap()
        .workers
        .unwrap()
        .engagement
}

/// The record of a walk over `theory` under `engagement`, dividing its
/// queries as `division`, pulled until it engages or ends.
fn pulled_until_engaged(
    theory: &Theory,
    engagement: Engagement,
    division: QueryDivision,
) -> RegionWalkEngagement {
    let mut search = walk(theory, engagement);
    search.set_query_division(division);
    while search.next().transpose().unwrap().is_some()
        && !matches!(record(&search), RegionWalkEngagement::Engaged { .. })
    {}
    record(&search)
}

/// The coordinator's charged work over the whole walk of `theory`.
fn whole_walk(theory: &Theory) -> u64 {
    match pulled_until_engaged(theory, Engagement::Never, QueryDivision::default()) {
        RegionWalkEngagement::Unengaged { work, .. } => work,
        other => panic!("a walk that never engages ran as {other:?}"),
    }
}

/// The coordinator's charged work when the walk of `theory` engaged under
/// `threshold`, dividing its queries as `division`.
fn engaged_dividing(theory: &Theory, threshold: u64, division: QueryDivision) -> u64 {
    match pulled_until_engaged(theory, Engagement::AfterWork(threshold), division) {
        RegionWalkEngagement::Engaged { work, .. } => work,
        other => panic!("the walk under {threshold} ran as {other:?}"),
    }
}

/// [`engaged_dividing`] under the default division.
fn engaged_at(theory: &Theory, threshold: u64) -> u64 {
    engaged_dividing(theory, threshold, QueryDivision::default())
}

/// [`engaged_at`] on a thread named `name`.
fn engaged_on_thread(name: &str, theory: Theory, threshold: u64) -> u64 {
    std::thread::Builder::new()
        .name(name.to_owned())
        .spawn(move || engaged_at(&theory, threshold))
        .unwrap()
        .join()
        .unwrap()
}

#[test]
fn an_immediate_walk_engages_before_its_coordinator_charges_work() {
    let engaged =
        pulled_until_engaged(&choices(8), Engagement::Immediate, QueryDivision::default());
    assert!(
        matches!(engaged, RegionWalkEngagement::Engaged { work: 0, .. }),
        "{engaged:?}"
    );
}

#[test]
fn a_threshold_of_one_work_engages_after_the_coordinator_charges() {
    // Only a zero threshold starts the workers before the coordinator steps.
    assert!(engaged_at(&choices(8), 1) >= 1);
}

#[test]
fn the_work_at_engagement_does_not_depend_on_the_threads_name() {
    // A walker that no walk designates runs the size-specialized learned
    // search only on a thread named `main`; a root of 300 open atoms is one
    // that search reads.
    let theory = choices(300);
    assert_eq!(
        engaged_on_thread("main", theory.clone(), 1),
        engaged_on_thread("pull", theory, 1)
    );
}

#[test]
fn an_engagement_records_work_at_or_past_its_threshold() {
    let theory = choices(8);
    let threshold = whole_walk(&theory) / 2;
    assert!(engaged_at(&theory, threshold) >= threshold);
}

#[test]
fn a_threshold_at_a_recorded_engagement_engages_there() {
    let theory = choices(8);
    let engaged = engaged_at(&theory, whole_walk(&theory) / 2);
    assert_eq!(engaged_at(&theory, engaged), engaged);
}

#[test]
fn a_threshold_past_a_recorded_engagement_engages_later() {
    let theory = choices(8);
    let engaged = engaged_at(&theory, whole_walk(&theory) / 2);
    assert!(engaged_at(&theory, engaged + 1) > engaged);
}

#[test]
fn a_walk_that_ends_below_its_threshold_never_engages() {
    let theory = choices(8);
    let whole = whole_walk(&theory);
    assert!(matches!(
        pulled_until_engaged(
            &theory,
            Engagement::AfterWork(whole + 1),
            QueryDivision::default()
        ),
        RegionWalkEngagement::Unengaged { .. }
    ));
}

#[test]
fn a_query_that_reaches_the_threshold_engages_before_its_step_ends() {
    // The 2QBF parity workload's subset queries are most of its walk, so half
    // of the walk falls inside one. Without division the coordinator asks only
    // between its steps, which charge the same work under either division.
    let theory = formula(PARITY).theory().clone();
    let threshold = whole_walk(&theory) / 2;
    let between_steps = engaged_dividing(&theory, threshold, QueryDivision::Never);
    let within_query = engaged_dividing(&theory, threshold, QueryDivision::WhenIdle);
    assert!(
        (threshold..between_steps).contains(&within_query),
        "{threshold} <= {within_query} < {between_steps}"
    );
}

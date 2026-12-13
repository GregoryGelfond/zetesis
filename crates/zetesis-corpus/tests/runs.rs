//! The runner's library run, `zetesis_corpus::test::run`.

mod common;

use std::num::NonZeroUsize;

use zetesis_algebra::Cancellation;
use zetesis_corpus::test::{Outcome, Request, Runner, run};

#[test]
fn a_run_cancelled_before_it_starts_starts_no_case() {
    let directory = common::repository_of(&[("a", "% @expect sat\np.\n")]);
    let request = Request {
        root: directory.path().to_owned(),
        batch: "b".into(),
        threads: NonZeroUsize::MIN,
        runner: Runner {
            version: "test".into(),
            executable_sha256: None,
        },
    };
    let cancellation = Cancellation::default();
    cancellation.cancel();
    let mut announced = 0;
    let report = run(&request, &cancellation, |_| announced += 1).unwrap();
    assert_eq!(announced, 0);
    assert_eq!(report.cases[0].outcome, Outcome::NotStarted);
}

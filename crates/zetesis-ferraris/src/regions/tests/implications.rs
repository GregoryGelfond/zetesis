//! Implication dispatch preserves ordered consequences and charged visits.

use crate::test_support::SinglePermits;
use zetesis_algebra::Stop;

use crate::{AdmissionLimits, FormulaParts, Knowledge, Narrower, Node, Theory};

use super::super::{Context, Meter, NarrowingScratch, NarrowingState, Step};
use super::{compact_mut, counters::same_knowledge};

fn implication(consequent: usize) -> Theory {
    Theory::new(
        2,
        FormulaParts::new(
            vec![Node::atom(0), Node::atom(1), Node::implies(0, consequent)],
            vec![],
        )
        .unwrap(),
        vec![],
        AdmissionLimits::default(),
    )
    .unwrap()
}

fn knowledge<C: zetesis_algebra::Class>(
    index: &Narrower,
    values: [Option<bool>; 3],
) -> Knowledge<C> {
    let mut knowledge = index.class_knowledge::<C>();
    let mut known = compact_mut(&mut knowledge);
    for (node, value) in values.into_iter().enumerate() {
        match value {
            Some(true) => known.sure[0] |= 1 << node,
            Some(false) => known.never[0] |= 1 << node,
            None => {}
        }
    }
    knowledge
}

/// A three-valued reference, independent of packed bits and Step joining.
/// Conflicting conclusions keep the earlier truth and end the event.
struct Consequences {
    values: [Option<bool>; 3],
    events: Vec<(usize, bool)>,
    contradiction: bool,
}

impl Consequences {
    fn learn(&mut self, node: usize, value: bool) {
        match self.values[node] {
            None => {
                self.values[node] = Some(value);
                self.events.push((node, value));
            }
            Some(old) => self.contradiction |= old != value,
        }
    }

    fn implication(&mut self, consequent: usize, upward: bool) {
        if upward {
            let truth = match (self.values[0], self.values[consequent]) {
                (Some(false), _) | (_, Some(true)) => Some(true),
                (Some(true), Some(false)) => Some(false),
                _ => None,
            };
            if let Some(value) = truth {
                self.learn(2, value);
                if self.contradiction {
                    return;
                }
            }
        }
        match self.values[2] {
            Some(true) => match (self.values[0], self.values[consequent]) {
                (Some(true), _) => self.learn(consequent, true),
                (_, Some(false)) => self.learn(0, false),
                _ => {}
            },
            Some(false) => {
                self.learn(0, true);
                if !self.contradiction {
                    self.learn(consequent, false);
                }
            }
            None => {}
        }
    }

    fn step(&self) -> Step {
        if self.contradiction {
            Step::Contradiction
        } else if self.events.is_empty() {
            Step::Unchanged
        } else {
            Step::Changed
        }
    }
}

fn compare_transition(
    theory: &Theory,
    index: &Narrower,
    consequent: usize,
    values: [Option<bool>; 3],
    event: Option<(usize, bool)>,
) {
    let mut expected = Consequences {
        values,
        events: vec![],
        contradiction: false,
    };
    expected.implication(consequent, event.is_some());
    let mut actual = knowledge::<zetesis_algebra::AnswerSetsSought>(index, values);
    let mut lists = NarrowingScratch::default();
    lists.common.prepare(2);
    let mut closure = NarrowingState::<_, zetesis_algebra::AnswerSetsSought> {
        hooks: crate::regions::reason_hooks::NoLog,
        known: compact_mut(&mut actual),
        lists: &mut lists.common,
        learning: &mut lists.learning,
    };
    let result = if let Some((changed, value)) = event {
        closure
            .revisit_implication(theory.view(), 2, changed, value, &mut Meter::local(0))
            .unwrap()
    } else {
        let subject = Context::from(crate::OriginalSubject::new(theory, None));
        // Teaching an implication introduces no extra charged visit, even
        // when it learns an operand or refutes.
        let mut work = Meter::local(0);
        let result = closure
            .teach_operands(subject, index, 2, &mut work)
            .map_err(zetesis_algebra::Failure::into_stop)
            .unwrap();
        assert_eq!(work.charged(), 0);
        result
    };
    assert!(
        result == expected.step(),
        "{values:?}, b={consequent}, event={event:?}"
    );
    same_knowledge(&actual, &knowledge(index, expected.values));
    assert_eq!(lists.common.nodes, expected.events);
    assert!(lists.common.learned.is_empty() && lists.common.heads.is_empty());
    assert!(lists.common.pending.iter().all(|word| *word == 0));
}

fn compare_transitions(upward: bool) {
    // A repeated operand is one parent incidence. The unused second atom's
    // state must remain untouched when the consequent is also node zero.
    for consequent in [0, 1] {
        let theory = implication(consequent);
        let index = Narrower::new(&theory);
        for first in [None, Some(false), Some(true)] {
            for second in [None, Some(false), Some(true)] {
                for parent in [None, Some(false), Some(true)] {
                    let values = [first, second, parent];
                    if upward {
                        // Each event has an established bit. Test either
                        // operand's event when both are already known, since
                        // their queue order need not match their learning order.
                        for changed in 0..=consequent {
                            if let Some(value) = values[changed] {
                                compare_transition(
                                    &theory,
                                    &index,
                                    consequent,
                                    values,
                                    Some((changed, value)),
                                );
                            }
                        }
                    } else {
                        compare_transition(&theory, &index, consequent, values, None);
                    }
                }
            }
        }
    }
}

#[test]
fn implication_events_follow_the_three_valued_rules() {
    compare_transitions(false);
}

#[test]
fn implication_parents_learn_before_teaching() {
    compare_transitions(true);
}
#[test]
fn implication_parent_keeps_two_charged_visits() {
    let theory = implication(1);
    let index = Narrower::new(&theory);
    let subject = Context::from(crate::OriginalSubject::new(&theory, None));
    // Node 0 has learned to hold while its implication parent already holds.
    // The event first tells atom 0, then its charged parent visit forces node 1.
    // The parent's own event remains pending throughout either step.
    for failure in [Stop::WorkLimit, Stop::Cancelled, Stop::Deadline] {
        for limit in 0..=2 {
            let mut actual = knowledge::<zetesis_algebra::AnswerSetsSought>(
                &index,
                [Some(true), None, Some(true)],
            );
            let mut expected = actual.clone();
            let mut lists = NarrowingScratch::default();
            lists.common.prepare(2);
            lists.common.nodes.push((2, true));
            let mut quota = SinglePermits::new(limit, failure);
            let mut work = Meter::reserved(&mut quota);
            let result = NarrowingState::<_, zetesis_algebra::AnswerSetsSought> {
                hooks: crate::regions::reason_hooks::NoLog,
                known: compact_mut(&mut actual),
                lists: &mut lists.common,
                learning: &mut lists.learning,
            }
            .revisit(subject, &index, 0, true, &mut work)
            .map_err(zetesis_algebra::Failure::into_stop);
            assert_eq!(work.charged(), limit);
            work.refund();
            if limit < 2 {
                assert!(result == Err(failure));
            } else {
                assert!(matches!(result, Ok(Step::Changed)));
                compact_mut(&mut expected).sure[0] |= 1 << 1;
            }
            if limit > 0 {
                compact_mut(&mut expected).atom_sure[0] |= 1;
            }
            same_knowledge(&actual, &expected);
            assert_eq!(
                lists.common.learned,
                if limit == 0 { vec![] } else { vec![0] }
            );
            let mut events = vec![(2, true)];
            if limit == 2 {
                events.push((1, true));
            }
            assert_eq!(lists.common.nodes, events);
            assert_eq!(lists.common.heads, [] as [usize; 0]);
            assert!(lists.common.pending.iter().all(|word| *word == 0));
            assert_eq!(quota.calls, (limit + 1).min(2));
        }
    }
}

#[test]
fn implication_events_preserve_frozen_boundaries() {
    let theory = implication(1);
    let index = Narrower::new(&theory);
    for masked_child in [false, true] {
        for masked_parent in [false, true] {
            let truth = [!masked_child, true, !masked_parent];
            let subject = Context::from(crate::FrozenSubject::new(&theory, &truth));
            let values = [Some(false), None, masked_parent.then_some(false)];
            let mut actual = knowledge::<zetesis_algebra::Countermodels>(&index, values);
            let mut expected = actual.clone();
            let mut lists = NarrowingScratch::default();
            lists.common.prepare(2);
            let mut work = Meter::local(2);
            let result = NarrowingState::<_, zetesis_algebra::Countermodels> {
                hooks: crate::regions::reason_hooks::NoLog,
                known: compact_mut(&mut actual),
                lists: &mut lists.common,
                learning: (),
            }
            .revisit(subject, &index, 0, false, &mut work)
            .map_err(zetesis_algebra::Failure::into_stop)
            .unwrap();
            assert_eq!(work.charged(), 2);
            if !masked_child {
                compact_mut(&mut expected).atom_never[0] |= 1;
            }
            if !masked_parent {
                compact_mut(&mut expected).sure[0] |= 1 << 2;
            }
            same_knowledge(&actual, &expected);
            assert!(
                result
                    == if masked_child && masked_parent {
                        Step::Unchanged
                    } else {
                        Step::Changed
                    }
            );
            assert_eq!(
                lists.common.learned,
                if masked_child { vec![] } else { vec![0] }
            );
            assert_eq!(
                lists.common.nodes,
                if masked_parent {
                    vec![]
                } else {
                    vec![(2, true)]
                }
            );
            assert_eq!(lists.common.heads, [] as [usize; 0]);
            assert!(lists.common.pending.iter().all(|word| *word == 0));
        }
    }
}

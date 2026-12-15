//! The learned search against exhaustive enumeration on small random
//! clause-and-threshold problems, under each refinement of the search.

use zetesis_algebra::{Cancellation, Meter};

use super::{Arena, NO_FAMILY, Outcome, Pb, Refinements, SmallPolicy, Solver, TRUE, idx, lit, var};

/// A deterministic generator (xorshift).
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, n: usize) -> usize {
        usize::try_from(self.next() % n as u64).unwrap_or(0)
    }
}

/// Clauses over `vars` variables, and thresholds `out <-> sum >= bound`
/// sharing their weighted conditions in families.
struct Problem {
    vars: usize,
    clauses: Vec<Vec<u32>>,
    thresholds: Vec<(u32, Vec<u32>, Vec<u64>, i128)>,
}

fn problem(rng: &mut Rng) -> Problem {
    let base = 9 + rng.below(3);
    let mut thresholds = Vec::new();
    let mut vars = base;
    for _ in 0..1 {
        let conditions: Vec<u32> = (0..3 + rng.below(3))
            .map(|_| idx(rng.below(base)))
            .collect();
        let weights: Vec<u64> = conditions.iter().map(|_| 1 + rng.next() % 3).collect();
        let total: u64 = weights.iter().sum();
        for _ in 0..4 + rng.below(2) {
            let bound = i128::from(rng.next() % (total + 2));
            thresholds.push((idx(vars), conditions.clone(), weights.clone(), bound));
            vars += 1;
        }
    }
    // Near the satisfiability threshold of three-literal clauses, so that
    // searches under assumptions conflict deep below them.
    let clauses = (0..base * 3 + rng.below(base))
        .map(|_| {
            (0..3)
                .map(|_| lit(idx(rng.below(vars)), rng.next() & 1 == 1))
                .collect()
        })
        .collect();
    Problem {
        vars,
        clauses,
        thresholds,
    }
}

fn holds(assignment: u64, l: u32) -> bool {
    (assignment >> var(l) & 1 == 1) != (l & 1 == 1)
}

fn satisfies(problem: &Problem, assignment: u64, assumed: &[u32]) -> bool {
    assumed.iter().all(|&l| holds(assignment, l))
        && problem
            .clauses
            .iter()
            .all(|c| c.iter().any(|&l| holds(assignment, l)))
        && problem
            .thresholds
            .iter()
            .all(|(out, conditions, weights, bound)| {
                let sum: i128 = conditions
                    .iter()
                    .zip(weights)
                    .filter(|&(&c, _)| assignment >> c & 1 == 1)
                    .map(|(_, &w)| i128::from(w))
                    .sum();
                (assignment >> out & 1 == 1) == (sum >= *bound)
            })
}

fn satisfiable(problem: &Problem, assumed: &[u32]) -> bool {
    (0..1_u64 << problem.vars).any(|a| satisfies(problem, a, assumed))
}

fn solver(problem: &Problem, refinements: Refinements, local_keep: usize) -> Solver {
    let policy = SmallPolicy {
        refinements,
        local_keep,
        ..SmallPolicy::default()
    };
    let mut work = Meter::local(u64::MAX);
    let mut solver = Solver::new(problem.vars, policy, &mut work).unwrap();
    let mut clauses = Arena::default();
    for clause in &problem.clauses {
        clauses.push(clause, &mut work).unwrap();
    }
    let pbs = problem
        .thresholds
        .iter()
        .map(|(out, conditions, weights, bound)| Pb {
            out: *out,
            conditions: conditions.clone(),
            weights: weights.clone(),
            bound: *bound,
            sure: 0,
            open: 0,
            heaviest: 0,
            family: NO_FAMILY,
        })
        .collect();
    solver.install(&clauses, pbs, &mut work).unwrap();
    solver
}

fn check(refinements: Refinements, local_keep: usize) {
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    let cancellation = Cancellation::default();
    for _ in 0..120 {
        let problem = problem(&mut rng);
        let mut solver = solver(&problem, refinements, local_keep);
        // Several searches on one solver: what one leaves behind must not
        // change the next one's verdict.
        for round in 0..6 {
            let assumed: Vec<u32> = (0..=rng.below(4))
                .map(|_| lit(idx(rng.below(problem.vars)), rng.next() & 1 == 1))
                .collect();
            let expected = satisfiable(&problem, &assumed);
            let outcome = solver
                .solve(
                    &assumed,
                    u64::MAX,
                    &cancellation,
                    &mut Meter::local(u64::MAX),
                    None,
                )
                .expect("not cancelled");
            match outcome {
                Outcome::Satisfiable => {
                    assert!(expected, "a completion of an unsatisfiable problem");
                    let model = (0..problem.vars)
                        .filter(|&v| solver.value(idx(v)) == TRUE)
                        .fold(0_u64, |a, v| a | 1 << v);
                    assert!(satisfies(&problem, model, &assumed), "not a completion");
                }
                Outcome::Unsatisfiable(_) => {
                    assert!(!expected, "a refutation of a satisfiable problem");
                    let core = solver.core.clone();
                    assert!(
                        core.iter()
                            .all(|l| assumed.contains(l) || solver.inconsistent),
                        "a core reaching past the assumptions"
                    );
                    assert!(
                        solver.inconsistent || !satisfiable(&problem, &core),
                        "a core that refutes nothing: round {round}, assumed {assumed:?}, core {core:?}"
                    );
                }
                Outcome::Unknown => panic!("an unbounded search gave up"),
            }
        }
    }
}

#[test]
fn the_measured_search_agrees_with_enumeration() {
    check(Refinements::MEASURED, usize::MAX);
}

#[test]
fn restriction_local_learning_agrees_with_enumeration() {
    let local = Refinements::MEASURED.with(Refinements::LOCAL, true);
    check(local, usize::MAX);
    check(local, 0);
    check(local, 2);
}

#[test]
fn threshold_families_agree_with_enumeration() {
    check(
        Refinements::MEASURED.with(Refinements::FAMILY, true),
        usize::MAX,
    );
}

#[test]
fn every_refinement_together_agrees_with_enumeration() {
    check(Refinements::ALL, 0);
    check(Refinements::ALL, usize::MAX);
}

#[test]
fn steering_leaves_an_optimizing_walk_alone_unless_asked() {
    let steered = SmallPolicy {
        refinements: Refinements::MEASURED,
        ..SmallPolicy::measured()
    };
    let mut scratch = super::SmallScratch::default();
    scratch.set_policy(steered);
    assert!(scratch.steering(), "the default, no objective: steering on");
    scratch.note_objective(true);
    assert!(!scratch.steering(), "an objective: steering off");
    scratch.set_policy(SmallPolicy {
        refinements: steered.refinements.with(Refinements::STEER_OBJECTIVE, true),
        ..steered
    });
    assert!(scratch.steering(), "steer_objective=1: steering on");
}

/// Pigeonhole: `holes + 1` pigeons each in one of `holes` holes, no two in
/// one hole. Unsatisfiable, and no short search refutes it.
fn pigeonhole(holes: usize) -> crate::Theory {
    let pigeons = holes + 1;
    let atom = |pigeon: usize, hole: usize| pigeon * holes + hole;
    let mut nodes: Vec<crate::Node> = (0..pigeons * holes).map(crate::Node::atom).collect();
    let falsum = nodes.len();
    nodes.push(crate::Node::falsum());
    // A node's index is its position, so nodes are pushed in order.
    let mut roots = Vec::new();
    for pigeon in 0..pigeons {
        let placed = (1..holes).fold(atom(pigeon, 0), |left, hole| {
            nodes.push(crate::Node::or_pair([left, atom(pigeon, hole)]));
            nodes.len() - 1
        });
        roots.push(placed);
    }
    for hole in 0..holes {
        for first in 0..pigeons {
            for second in first + 1..pigeons {
                nodes.push(crate::Node::and_pair([
                    atom(first, hole),
                    atom(second, hole),
                ]));
                nodes.push(crate::Node::implies(nodes.len() - 1, falsum));
                roots.push(nodes.len() - 1);
            }
        }
    }
    crate::test_support::theory(pigeons * holes, nodes, roots)
}

#[test]
fn a_spent_learned_search_is_followed_by_a_root_probe() {
    let mut scratch = super::SmallScratch::default();
    scratch.set_policy(steered(1));
    // Probe time is a statistic, not an input: any amount admits a probe.
    scratch.statistics.root_nanos = u64::MAX / 2;
    narrow_with(&mut scratch, &pigeonhole(4));
    assert_eq!(scratch.statistics.learned_exhausted, 1);
    assert_eq!(scratch.statistics.root_probes, 1);
}

/// One narrowing of the all-open region of `theory` under `policy`.
fn narrow_once(theory: &crate::Theory, policy: &str) -> super::SmallScratch {
    let mut scratch = super::SmallScratch::default();
    scratch.set_policy(SmallPolicy::parse(policy));
    narrow_with(&mut scratch, theory);
    scratch
}

#[test]
fn an_eager_policy_probes_the_root_before_any_search() {
    let scratch = narrow_once(&pigeonhole(4), "learn=inf,from=1000,steer=1,eager=1");
    assert_eq!(scratch.statistics.learned, 0);
    assert_eq!(scratch.statistics.root_probes, 1);
}

#[test]
fn an_eager_policy_does_not_probe_a_dense_theory() {
    // Pigeonhole has more formula nodes than atoms.
    let scratch = narrow_once(
        &pigeonhole(4),
        "learn=inf,from=1000,steer=1,eager=1,density=1",
    );
    assert_eq!(scratch.statistics.root_probes, 0);
}

/// The policy of a steered learned search allowed `conflicts` conflicts.
fn steered(conflicts: u64) -> SmallPolicy {
    SmallPolicy::parse(&format!("learn=inf,conflicts={conflicts},steer=1"))
}

/// One narrowing of the all-open region of `theory` by `scratch`.
fn narrow_with(scratch: &mut super::SmallScratch, theory: &crate::Theory) {
    let attempt = scratch.narrow(
        theory,
        None,
        &[],
        &crate::Region::all_open(theory.atom_count()),
        &Cancellation::default(),
        &mut Meter::local(u64::MAX),
    );
    assert!(attempt.result.is_ok());
}

#[test]
fn a_refuting_learned_search_is_not_followed_by_a_root_probe() {
    let mut scratch = super::SmallScratch::default();
    scratch.set_policy(steered(1000));
    narrow_with(&mut scratch, &pigeonhole(2));
    assert_eq!(scratch.statistics.learned_refuted, 1);
    assert_eq!(scratch.statistics.root_probes, 0);
}

#[test]
fn a_spent_search_is_not_probed_while_a_jump_is_on() {
    let mut scratch = super::SmallScratch::default();
    scratch.set_policy(steered(1));
    scratch.jump = true;
    narrow_with(&mut scratch, &pigeonhole(4));
    assert_eq!(scratch.statistics.learned_exhausted, 1);
    assert_eq!(scratch.statistics.root_probes, 0);
}

#[test]
fn a_spent_search_is_not_probed_at_a_steering_yield_of_zero() {
    let mut scratch = super::SmallScratch::default();
    scratch.set_policy(SmallPolicy {
        steer_yield: 0,
        ..steered(1)
    });
    narrow_with(&mut scratch, &pigeonhole(4));
    assert_eq!(scratch.statistics.learned_exhausted, 1);
    assert_eq!(scratch.statistics.root_probes, 0);
}

#[test]
fn an_undesignated_walker_off_the_main_thread_does_not_learn() {
    let mut scratch = super::SmallScratch::default();
    scratch.set_policy(SmallPolicy {
        main_only: true,
        ..steered(1000)
    });
    narrow_with(&mut scratch, &pigeonhole(2));
    assert_eq!(scratch.statistics.learned, 0);
}

#[test]
fn a_refutation_raises_the_adapted_size_to_half_again_the_region() {
    let mut scratch = super::SmallScratch::default();
    scratch.cutoff = 10;
    scratch.adapt_cutoff(super::SmallNarrowing::Refuted(super::Variant::Learned), 20);
    assert_eq!(scratch.cutoff, 30);
}

#[test]
fn a_region_left_open_lowers_the_adapted_size_to_seven_tenths() {
    let mut scratch = super::SmallScratch::default();
    scratch.cutoff = 25;
    scratch.adapt_cutoff(super::SmallNarrowing::Open(super::Variant::Learned), 20);
    // 25 * 7 / 10, computed without overflow as 2 * 7 + 5 * 7 / 10.
    assert_eq!(scratch.cutoff, 17);
    scratch.cutoff = 1;
    scratch.adapt_cutoff(super::SmallNarrowing::Open(super::Variant::Learned), 20);
    assert_eq!(scratch.cutoff, 1);
}

#[test]
fn a_theory_at_the_density_bound_is_not_too_dense() {
    // Pigeonhole(2) has 6 atoms.
    let theory = pigeonhole(2);
    let nodes = theory.view().len();
    let at = |density| SmallPolicy {
        density,
        ..SmallPolicy::default()
    };
    assert!(!at(nodes.div_ceil(6)).too_dense(&theory));
    assert!(at(nodes / 6).too_dense(&theory));
}

#[test]
fn at_most_one_atoms_at_the_matching_share_are_matching_shaped() {
    let at = |matching| SmallPolicy {
        matching,
        ..SmallPolicy::default()
    };
    assert!(at(50).matching_shaped(10, 5));
    assert!(!at(50).matching_shaped(10, 4));
    assert!(at(1).matching_shaped(100, 1));
    assert!(!at(0).matching_shaped(10, 10));
}

#[test]
fn a_spent_search_is_not_probed_while_the_yield_is_full() {
    let mut scratch = super::SmallScratch::default();
    scratch.set_policy(steered(1));
    scratch.yield_score = super::YIELD_ONE;
    narrow_with(&mut scratch, &pigeonhole(4));
    assert_eq!(scratch.statistics.learned_exhausted, 1);
    assert_eq!(scratch.statistics.root_probes, 0);
}

#[test]
fn every_second_root_probe_doubles_its_conflict_allowance() {
    let conflicts_after = |earlier_probes| {
        let mut scratch = super::SmallScratch::default();
        scratch.set_policy(steered(1));
        scratch.statistics.root_probes = earlier_probes;
        narrow_with(&mut scratch, &pigeonhole(4));
        assert_eq!(scratch.statistics.root_probes, earlier_probes + 1);
        scratch.statistics.conflicts
    };
    // One conflict spends the search's allowance; the probe spends its own.
    assert_eq!(conflicts_after(1), 1 + 1);
    assert_eq!(conflicts_after(2), 1 + 2);
    assert_eq!(conflicts_after(4), 1 + 4);
}

#[test]
fn a_theory_with_as_many_nodes_as_atoms_is_not_too_dense_at_one() {
    let policy = SmallPolicy {
        density: 1,
        ..SmallPolicy::default()
    };
    let atoms = 4;
    let theory =
        crate::test_support::theory(atoms, (0..atoms).map(crate::Node::atom).collect(), vec![]);
    assert!(!policy.too_dense(&theory));
    // With no atoms, the bound is read as if there were one.
    let empty = crate::test_support::theory(0, vec![crate::Node::falsum()], vec![]);
    assert!(!policy.too_dense(&empty));
}

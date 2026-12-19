//! Domain enumeration for Bind, with filter-only and generating schedules.
//!
//! The rows of a template are the assignments that give each slot a value of
//! every domain declared for it and pass every test. Before any value is seen,
//! [`Plan::new`] chooses one generator for each slot: one of its domains or,
//! under the generating schedule, an arithmetic test that produces the slot
//! from slots bound before it, exactly the values that the test accepts as a
//! Filter. Every domain and test that generates nothing is checked on each
//! complete row. So where the domains bind every slot, each through a range,
//! a fact column or a dependent range bounded by a slot so bound, the
//! schedule decides how many candidates are visited and never which rows are
//! retained. A slot the domains do not bind can be bound only by a test,
//! which the generating schedule alone uses.

use std::collections::HashMap;

use super::arithmetic::{
    EnumerationStats, dividends_for_quotient, divisors_in_range, evaluate_arithmetic,
    evaluate_comparison, is_multiple_in_range, multiples_count, multiples_in_range, remainder,
};
use super::relation::Bindings;
use super::template::{Arithmetic, Comparison, DependentRange, Schedule, Template};

pub(super) fn rows<E>(
    template: &Template,
    account: &mut impl FnMut(u64) -> Result<(), E>,
    stats: &mut EnumerationStats,
) -> Result<Bindings, E> {
    let width = template.width();
    let mut bindings = Bindings::empty(width);
    if width == 0 {
        account(1)?;
        bindings.push_empty();
        stats.candidates = 1;
        stats.retained = 1;
        return Ok(bindings);
    }
    if declares_an_empty_domain(template) {
        return Ok(bindings);
    }
    let plan = Plan::new(template);
    if !plan.complete {
        return Ok(bindings);
    }
    let mut row = vec![0i32; width];
    Engine {
        plan: &plan,
        row: &mut row,
        bindings: &mut bindings,
        account,
        stats,
    }
    .walk(0)?;
    Ok(bindings)
}

/// Whether a range or a fact column of `template` holds no value. No row can
/// then give its slot one, so the template has no row, which is known before
/// a binding order is chosen or a candidate visited.
fn declares_an_empty_domain(template: &Template) -> bool {
    template.ranges().iter().any(|range| range.lo > range.hi)
        || template.facts().iter().any(|fact| fact.values.is_empty())
}

struct Engine<'a, E, A>
where
    A: FnMut(u64) -> Result<(), E>,
{
    plan: &'a Plan<'a>,
    row: &'a mut [i32],
    bindings: &'a mut Bindings,
    account: &'a mut A,
    stats: &'a mut EnumerationStats,
}

/// A domain declared for one slot.
#[derive(Clone, Copy)]
enum Domain {
    /// The values `lo..=hi`.
    Range { slot: usize, lo: i32, hi: i32 },
    /// The values `lo..=row[hi_slot] + hi_delta`.
    Dependent(DependentRange),
    /// The values of the fact column at `column` of [`Plan::facts`].
    Facts { slot: usize, column: usize },
}

/// How the walk gives one slot its values.
#[derive(Clone, Copy)]
enum Step {
    /// Every value of one of the slot's domains.
    Enumerate(Domain),
    /// The values an arithmetic test produces from slots bound earlier, kept
    /// to those of the fact column at `facts` when the slot has one, each
    /// once for each occurrence there.
    Generate {
        step: Generated,
        facts: Option<usize>,
    },
}

struct Plan<'a> {
    /// The values of each fact column, in declaration order.
    facts: Vec<&'a [i32]>,
    /// How often each value occurs in each column, so a value can be tested
    /// for membership without treating a column's hull as a dense range, and
    /// a row retained once for each occurrence.
    fact_counts: Vec<HashMap<i32, usize>>,
    /// One step for each slot the order binds, in binding order: every slot
    /// of a complete plan, and none when the template declares no range and
    /// no fact column, as its one carrier row is all zeros.
    steps: Vec<Step>,
    /// Whether every slot has a step, or the template has the carrier row of
    /// zeros. A slot with neither takes no value, so the template has no row.
    complete: bool,
    residual_arithmetic: Vec<Arithmetic>,
    /// The domains that are no slot's generator, tested on each complete row.
    residual_domains: Vec<Domain>,
    /// The fact columns among them that repeat a value, as (slot, column).
    repeating_columns: Vec<(usize, usize)>,
    residual_comparisons: &'a [Comparison],
}

#[derive(Clone, Copy)]
enum Generated {
    Remainder {
        dest: usize,
        src: usize,
        lo: i32,
        hi: i32,
    },
    Divisors {
        dest: usize,
        src: usize,
        lo: i32,
        hi: i32,
    },
    Plus {
        dest: usize,
        left: usize,
        right: usize,
    },
    Times {
        dest: usize,
        left: usize,
        right: usize,
    },
    Abs {
        dest: usize,
        src: usize,
    },
    AbsInv {
        dest: usize,
        src: usize,
        lo: i32,
        hi: i32,
    },
    Quotient {
        dest: usize,
        dividend: usize,
        divisor: usize,
    },
    Dividend {
        dest: usize,
        quot: usize,
        divisor: usize,
        lo: i32,
        hi: i32,
    },
}

/// An arithmetic test that the generating schedule may use to produce a slot.
#[derive(Clone, Copy)]
struct Generator {
    /// The index of the test among the template's arithmetic tests.
    test: usize,
    step: Generated,
}

impl<'a> Plan<'a> {
    fn new(template: &'a Template) -> Self {
        let facts: Vec<(usize, &[i32])> = template
            .facts()
            .iter()
            .map(|fact| (fact.slot, fact.values.as_slice()))
            .collect();
        let mut ranges: Vec<(usize, i32, i32)> = template
            .ranges()
            .iter()
            .map(|range| (range.slot, range.lo, range.hi))
            .collect();
        let mut dependent = template.dependent().to_vec();
        let mut lifted = Vec::new();
        let mut generators = Vec::new();
        if template.schedule() == Schedule::Generating {
            lifted = normalize_dependent(template, &facts, &mut ranges, &mut dependent);
            generators = template
                .arithmetic()
                .iter()
                .enumerate()
                .filter_map(|(test, &op)| {
                    generate_step(op, &ranges, &facts).map(|step| Generator { test, step })
                })
                .collect();
        }
        let order = Order::choose(template.width(), &ranges, &dependent, &facts, &generators);
        let generating_tests: Vec<usize> = generators
            .iter()
            .zip(&order.generators)
            .filter_map(|(generator, &used)| used.then_some(generator.test))
            .collect();
        let residual_arithmetic = template
            .arithmetic()
            .iter()
            .enumerate()
            .filter(|(test, _)| !generating_tests.contains(test))
            .map(|(_, &op)| op)
            .collect();
        // The ranges lifted from dependent ranges follow the declared ones. A
        // lifted range holds its slot's value in every row that lies in the
        // declared domains and passes the tests, so where it binds no slot it
        // is not tested beside its dependent range, which stays a residual test.
        let declared_ranges = template.ranges().len();
        let residual_domains = unused(&order.ranges)
            .filter(|&index| index < declared_ranges)
            .map(|index| {
                let (slot, lo, hi) = ranges[index];
                Domain::Range { slot, lo, hi }
            })
            .chain(unused(&order.facts).map(|column| Domain::Facts {
                slot: facts[column].0,
                column,
            }))
            .chain(unused(&order.dependent).map(|index| Domain::Dependent(dependent[index])))
            .chain(lifted.into_iter().map(Domain::Dependent))
            .collect();
        let fact_counts: Vec<HashMap<i32, usize>> = facts
            .iter()
            .map(|&(_, values)| occurrences(values))
            .collect();
        let repeating_columns = unused(&order.facts)
            .filter(|&column| fact_counts[column].values().any(|&count| count > 1))
            .map(|column| (facts[column].0, column))
            .collect();
        let complete =
            order.bound.iter().all(|&bound| bound) || (ranges.is_empty() && facts.is_empty());
        Self {
            fact_counts,
            facts: facts.into_iter().map(|(_, values)| values).collect(),
            steps: order.steps,
            complete,
            residual_arithmetic,
            residual_domains,
            repeating_columns,
            residual_comparisons: template.comparisons(),
        }
    }

    /// Whether `row` gives the slot of `domain` one of its values. A
    /// dependent bound outside `i32` admits none, as it bounds no range.
    fn contains(&self, domain: Domain, row: &[i32]) -> bool {
        match domain {
            Domain::Range { slot, lo, hi } => (lo..=hi).contains(&row[slot]),
            Domain::Dependent(range) => row[range.hi_slot]
                .checked_add(range.hi_delta)
                .is_some_and(|hi| (range.lo..=hi).contains(&row[range.slot])),
            Domain::Facts { slot, column } => self.fact_counts[column].contains_key(&row[slot]),
        }
    }

    /// How many times a row that passes the residual tests is retained: once
    /// for each choice of one occurrence of its slot's value in every fact
    /// column that binds no slot. A column that binds its slot has given the
    /// row one of its occurrences already, and one that repeats no value
    /// holds the row's value once.
    fn residual_occurrences(&self, row: &[i32]) -> usize {
        self.repeating_columns
            .iter()
            .map(|&(slot, column)| self.fact_counts[column].get(&row[slot]).copied())
            .fold(1, |copies, occurrences| {
                copies.saturating_mul(occurrences.unwrap_or(0))
            })
    }
}

/// How often each value occurs in `values`.
fn occurrences(values: &[i32]) -> HashMap<i32, usize> {
    let mut counts = HashMap::new();
    for &value in values {
        *counts.entry(value).or_default() += 1;
    }
    counts
}

/// The indices whose flag is clear.
fn unused(used: &[bool]) -> impl Iterator<Item = usize> + '_ {
    used.iter()
        .enumerate()
        .filter_map(|(index, &used)| (!used).then_some(index))
}

/// The binding order, chosen before any value is seen: a step for each slot
/// that can be bound, and the declarations and generators the steps use.
///
/// At each point the first of these rules that applies binds one more slot:
///
/// 1. a generator whose inputs are bound and whose result is not;
/// 2. a dependent range whose bounding slot is bound and whose slot is not;
/// 3. the first range, else the first fact column, of an unbound slot that
///    no generator produces;
/// 4. the first range, else the first fact column, of any unbound slot.
///    Generators that each produce a slot another one reads would wait for
///    each other forever; this ends the wait, and a generator whose result
///    is bound by then is tested like any other arithmetic.
///
/// Each step binds a slot that was unbound, so the order takes at most one
/// pass, and makes at most one step, for each slot.
struct Order {
    steps: Vec<Step>,
    bound: Vec<bool>,
    /// Which ranges, dependent ranges, fact columns and generators the steps
    /// use, by index.
    ranges: Vec<bool>,
    dependent: Vec<bool>,
    facts: Vec<bool>,
    generators: Vec<bool>,
}

impl Order {
    fn choose(
        width: usize,
        ranges: &[(usize, i32, i32)],
        dependent: &[DependentRange],
        facts: &[(usize, &[i32])],
        generators: &[Generator],
    ) -> Self {
        let mut order = Self {
            steps: Vec::with_capacity(width),
            bound: vec![false; width],
            ranges: vec![false; ranges.len()],
            dependent: vec![false; dependent.len()],
            facts: vec![false; facts.len()],
            generators: vec![false; generators.len()],
        };
        let produced = |slot: usize| {
            generators
                .iter()
                .any(|generator| generated_dest(generator.step) == slot)
        };
        for _ in 0..width {
            if let Some(index) = generators
                .iter()
                .position(|generator| generated_ready(generator.step, &order.bound))
            {
                order.generate(index, generators[index].step, ranges, facts);
            } else if let Some(index) = dependent
                .iter()
                .position(|item| order.bound[item.hi_slot] && !order.bound[item.slot])
            {
                order.dependent[index] = true;
                let item = dependent[index];
                order.bind(item.slot, Step::Enumerate(Domain::Dependent(item)));
            } else if !order.enumerate_first(ranges, facts, |slot| !produced(slot))
                && !order.enumerate_first(ranges, facts, |_| true)
            {
                break;
            }
        }
        order
    }

    /// Binds the result of generator `index` to the values `step` produces.
    /// The result's first fact column keeps the produced values that are
    /// facts, and a bounded `step` produces values only within the result's
    /// first range, so both serve as generators with it.
    fn generate(
        &mut self,
        index: usize,
        step: Generated,
        ranges: &[(usize, i32, i32)],
        facts: &[(usize, &[i32])],
    ) {
        let dest = generated_dest(step);
        let column = facts.iter().position(|fact| fact.0 == dest);
        if let Some(column) = column {
            self.facts[column] = true;
        }
        if bounded(step)
            && let Some(range) = ranges.iter().position(|range| range.0 == dest)
        {
            self.ranges[range] = true;
        }
        self.generators[index] = true;
        self.bind(
            dest,
            Step::Generate {
                step,
                facts: column,
            },
        );
    }

    /// Binds the slot of the first range, else of the first fact column,
    /// whose slot is unbound and `eligible`; false when there is none.
    fn enumerate_first(
        &mut self,
        ranges: &[(usize, i32, i32)],
        facts: &[(usize, &[i32])],
        eligible: impl Fn(usize) -> bool,
    ) -> bool {
        let open = |slot: usize| !self.bound[slot] && eligible(slot);
        if let Some(index) = ranges.iter().position(|range| open(range.0)) {
            let (slot, lo, hi) = ranges[index];
            self.ranges[index] = true;
            self.bind(slot, Step::Enumerate(Domain::Range { slot, lo, hi }));
            return true;
        }
        if let Some(column) = facts.iter().position(|fact| open(fact.0)) {
            let slot = facts[column].0;
            self.facts[column] = true;
            self.bind(slot, Step::Enumerate(Domain::Facts { slot, column }));
            return true;
        }
        false
    }

    fn bind(&mut self, slot: usize, step: Step) {
        self.bound[slot] = true;
        self.steps.push(step);
    }
}

fn domain_bounds(
    ranges: &[(usize, i32, i32)],
    facts: &[(usize, &[i32])],
    slot: usize,
) -> Option<(i32, i32)> {
    if let Some(&(_, lo, hi)) = ranges.iter().find(|range| range.0 == slot) {
        return Some((lo, hi));
    }
    let values = facts.iter().find(|fact| fact.0 == slot)?.1;
    let lo = *values.iter().min()?;
    let hi = *values.iter().max()?;
    Some((lo, hi))
}

fn has_domain(ranges: &[(usize, i32, i32)], facts: &[(usize, &[i32])], slot: usize) -> bool {
    domain_bounds(ranges, facts, slot).is_some()
}

/// Lifts, under the generating schedule, each dependent range whose bounding
/// slot has a range or a fact column into a static range that holds every
/// value its slot takes in a row, so that the slot can be bound, or can bound
/// a generated test, before its bounding slot is. Returns the lifted
/// dependent ranges, which remain residual tests: a row's own upper bound is
/// narrower than the static range.
fn normalize_dependent(
    template: &Template,
    facts: &[(usize, &[i32])],
    ranges: &mut Vec<(usize, i32, i32)>,
    dependent: &mut Vec<DependentRange>,
) -> Vec<DependentRange> {
    let existing = ranges.clone();
    let mut lifted = Vec::new();
    dependent.retain(|item| {
        let Some((_, parent_hi)) = domain_bounds(&existing, facts, item.hi_slot) else {
            return true;
        };
        let Some(outer) = parent_hi.checked_add(item.hi_delta) else {
            return true;
        };
        let mut hi = outer;
        if should_tighten_half(template, item) && parent_hi > 0 {
            hi = hi.min(parent_hi / 2);
        }
        ranges.push((item.slot, item.lo, hi));
        lifted.push(*item);
        false
    });
    lifted
}

fn should_tighten_half(template: &Template, item: &DependentRange) -> bool {
    item.hi_delta < 0
        && template.arithmetic().iter().any(|op| {
            matches!(
                op,
                Arithmetic::RemainderZero { dividend, divisor }
                    if *dividend == item.hi_slot && *divisor == item.slot
            )
        })
}

fn generate_step(
    op: Arithmetic,
    ranges: &[(usize, i32, i32)],
    facts: &[(usize, &[i32])],
) -> Option<Generated> {
    match op {
        Arithmetic::RemainderZero { dividend, divisor } => {
            let dest_bounds = domain_bounds(ranges, facts, dividend);
            let src_bounds = domain_bounds(ranges, facts, divisor);
            if src_bounds.is_some() {
                let (lo, hi) = dest_bounds?;
                Some(Generated::Remainder {
                    dest: dividend,
                    src: divisor,
                    lo,
                    hi,
                })
            } else if dest_bounds.is_some() {
                let (lo, hi) = domain_bounds(ranges, facts, divisor)?;
                Some(Generated::Divisors {
                    dest: divisor,
                    src: dividend,
                    lo,
                    hi,
                })
            } else {
                None
            }
        }
        Arithmetic::Plus {
            left,
            right,
            result,
        } => generate_binary(left, right, result, ranges, facts, true),
        Arithmetic::Times {
            left,
            right,
            result,
        } => generate_binary(left, right, result, ranges, facts, false),
        Arithmetic::Abs { input, result } => {
            if has_domain(ranges, facts, input) && !has_domain(ranges, facts, result) {
                Some(Generated::Abs {
                    dest: result,
                    src: input,
                })
            } else if has_domain(ranges, facts, result) {
                let (lo, hi) = domain_bounds(ranges, facts, input)?;
                Some(Generated::AbsInv {
                    dest: input,
                    src: result,
                    lo,
                    hi,
                })
            } else if has_domain(ranges, facts, input) {
                let (lo, hi) = domain_bounds(ranges, facts, result)?;
                let _ = (lo, hi);
                Some(Generated::Abs {
                    dest: result,
                    src: input,
                })
            } else {
                None
            }
        }
        Arithmetic::Quotient {
            dividend,
            divisor,
            quot,
        } => {
            if has_domain(ranges, facts, dividend) && has_domain(ranges, facts, divisor) {
                Some(Generated::Quotient {
                    dest: quot,
                    dividend,
                    divisor,
                })
            } else if has_domain(ranges, facts, quot) && has_domain(ranges, facts, divisor) {
                let (lo, hi) = domain_bounds(ranges, facts, dividend)?;
                Some(Generated::Dividend {
                    dest: dividend,
                    quot,
                    divisor,
                    lo,
                    hi,
                })
            } else {
                None
            }
        }
    }
}

fn generate_binary(
    left: usize,
    right: usize,
    result: usize,
    ranges: &[(usize, i32, i32)],
    facts: &[(usize, &[i32])],
    plus: bool,
) -> Option<Generated> {
    let have_l = has_domain(ranges, facts, left);
    let have_r = has_domain(ranges, facts, right);
    let have_z = has_domain(ranges, facts, result);
    if have_l && have_r {
        return Some(if plus {
            Generated::Plus {
                dest: result,
                left,
                right,
            }
        } else {
            Generated::Times {
                dest: result,
                left,
                right,
            }
        });
    }
    let _ = have_z;
    None
}

impl<E, A> Engine<'_, E, A>
where
    A: FnMut(u64) -> Result<(), E>,
{
    /// Gives the slot of step `depth` each of its values in turn and walks
    /// the later steps under each; past the last step the row is complete.
    fn walk(&mut self, depth: usize) -> Result<(), E> {
        let plan = self.plan;
        let Some(&step) = plan.steps.get(depth) else {
            return self.finish_row();
        };
        match step {
            Step::Enumerate(Domain::Range { slot, lo, hi }) => self.fill_range(depth, slot, lo, hi),
            Step::Enumerate(Domain::Dependent(range)) => {
                let Some(hi) = self.row[range.hi_slot].checked_add(range.hi_delta) else {
                    return Ok(());
                };
                self.fill_range(depth, range.slot, range.lo, hi)
            }
            Step::Enumerate(Domain::Facts { slot, column }) => {
                for &value in plan.facts[column] {
                    self.descend(depth, slot, value)?;
                }
                Ok(())
            }
            Step::Generate { step, facts: None } => self.generate(depth, step),
            Step::Generate {
                step,
                facts: Some(column),
            } => self.generate_into_facts(depth, step, column),
        }
    }

    fn fill_range(&mut self, depth: usize, slot: usize, lo: i32, hi: i32) -> Result<(), E> {
        if lo > hi {
            return Ok(());
        }
        let mut value = lo;
        loop {
            self.descend(depth, slot, value)?;
            if value == hi {
                break;
            }
            match value.checked_add(1) {
                Some(next) => value = next,
                None => break,
            }
        }
        Ok(())
    }

    fn descend(&mut self, depth: usize, slot: usize, value: i32) -> Result<(), E> {
        self.row[slot] = value;
        self.walk(depth + 1)
    }

    fn generate(&mut self, depth: usize, step: Generated) -> Result<(), E> {
        let mut values = Vec::new();
        collect_generated(step, self.row, &mut values, self.stats);
        for value in values {
            self.descend(depth, generated_dest(step), value)?;
        }
        Ok(())
    }

    /// A fact column holds its values, not the interval between its least and
    /// greatest values. Generating multiples through that hull would visit
    /// (and could retain) integers the relation does not contain, so the
    /// cheaper of filtering the facts or membership-testing the generated span
    /// is used. Either keeps a value once for each occurrence in the column.
    fn generate_into_facts(
        &mut self,
        depth: usize,
        step: Generated,
        column: usize,
    ) -> Result<(), E> {
        let plan = self.plan;
        let dest = generated_dest(step);
        let facts = plan.facts[column];
        let estimate = generated_estimate(step, self.row);
        if (facts.len() as u64) <= estimate {
            for &value in facts {
                if fact_satisfies(step, self.row, value) {
                    self.descend(depth, dest, value)?;
                }
            }
            return Ok(());
        }
        let mut values = Vec::new();
        collect_generated(step, self.row, &mut values, self.stats);
        for value in values {
            let occurrences = plan.fact_counts[column].get(&value).copied();
            for _ in 0..occurrences.unwrap_or(0) {
                self.descend(depth, dest, value)?;
            }
        }
        Ok(())
    }

    fn finish_row(&mut self) -> Result<(), E> {
        self.stats.candidates = self.stats.candidates.saturating_add(1);
        (self.account)(1)?;
        if self.passes_residual_tests()? {
            for _ in 0..self.plan.residual_occurrences(self.row) {
                self.stats.retained = self.stats.retained.saturating_add(1);
                (self.account)(1)?;
                self.bindings.push_row(self.row);
            }
        }
        Ok(())
    }

    /// Whether the row passes the residual tests: the arithmetic, then the
    /// domains that bind no slot, then the comparisons.
    fn passes_residual_tests(&mut self) -> Result<bool, E> {
        let (plan, row) = (self.plan, &*self.row);
        let stats = &mut *self.stats;
        Ok(all_hold(
            &plan.residual_arithmetic,
            &mut stats.expression_evaluations,
            self.account,
            |op| evaluate_arithmetic(op, row) == Some(true),
        )? && all_hold(
            &plan.residual_domains,
            &mut stats.integer_comparisons,
            self.account,
            |domain| plan.contains(domain, row),
        )? && all_hold(
            plan.residual_comparisons,
            &mut stats.integer_comparisons,
            self.account,
            |comparison| evaluate_comparison(comparison, row),
        )?)
    }
}

/// Whether every one of `tests` holds, tried in order until one fails. Each
/// test tried is charged one unit of work and counted in `counter`.
fn all_hold<T: Copy, E>(
    tests: &[T],
    counter: &mut u64,
    account: &mut impl FnMut(u64) -> Result<(), E>,
    holds: impl Fn(T) -> bool,
) -> Result<bool, E> {
    for &test in tests {
        *counter = counter.saturating_add(1);
        account(1)?;
        if !holds(test) {
            return Ok(false);
        }
    }
    Ok(true)
}

fn generated_dest(step: Generated) -> usize {
    match step {
        Generated::Remainder { dest, .. }
        | Generated::Divisors { dest, .. }
        | Generated::Plus { dest, .. }
        | Generated::Times { dest, .. }
        | Generated::Abs { dest, .. }
        | Generated::AbsInv { dest, .. }
        | Generated::Quotient { dest, .. }
        | Generated::Dividend { dest, .. } => dest,
    }
}

fn generated_ready(step: Generated, bound: &[bool]) -> bool {
    if bound[generated_dest(step)] {
        return false;
    }
    match step {
        Generated::Remainder { src, .. }
        | Generated::Divisors { src, .. }
        | Generated::Abs { src, .. }
        | Generated::AbsInv { src, .. } => bound[src],
        Generated::Plus { left, right, .. }
        | Generated::Times { left, right, .. }
        | Generated::Quotient {
            dividend: left,
            divisor: right,
            ..
        }
        | Generated::Dividend {
            quot: left,
            divisor: right,
            ..
        } => bound[left] && bound[right],
    }
}

/// Whether `step` produces only values within the bounds it was given: those
/// of its result's first range, else of its result's first fact column.
fn bounded(step: Generated) -> bool {
    matches!(
        step,
        Generated::Remainder { .. }
            | Generated::Divisors { .. }
            | Generated::AbsInv { .. }
            | Generated::Dividend { .. }
    )
}

fn generated_estimate(step: Generated, row: &[i32]) -> u64 {
    match step {
        Generated::Remainder { src, lo, hi, .. } => multiples_count(row[src], lo, hi),
        Generated::Divisors { src, lo, hi, .. } => {
            if row[src] == 0 {
                range_len_excluding_zero(lo, hi)
            } else {
                divisor_estimate(row[src])
            }
        }
        Generated::Dividend {
            lo, hi, divisor, ..
        } => {
            // One dividend per multiple of the divisor in the span, at most.
            multiples_count(row[divisor], lo, hi)
        }
        Generated::AbsInv { .. } => 2,
        Generated::Plus { .. }
        | Generated::Times { .. }
        | Generated::Abs { .. }
        | Generated::Quotient { .. } => 1,
    }
}

fn range_len_excluding_zero(lo: i32, hi: i32) -> u64 {
    if lo > hi {
        return 0;
    }
    let mut count = (i64::from(hi) - i64::from(lo) + 1).cast_unsigned();
    if lo <= 0 && hi >= 0 {
        count = count.saturating_sub(1);
    }
    count
}

fn divisor_estimate(value: i32) -> u64 {
    let Some(abs) = value.checked_abs() else {
        return 4;
    };
    // At most four signed images of each factor up to sqrt(|value|).
    let root = u64::from(abs.cast_unsigned()).isqrt() + 1;
    root.saturating_mul(4)
}

fn fact_satisfies(step: Generated, row: &[i32], value: i32) -> bool {
    match step {
        Generated::Remainder { src, lo, hi, .. } => is_multiple_in_range(row[src], lo, hi, value),
        Generated::Divisors { src, lo, hi, .. } => {
            if value < lo || value > hi || value == 0 {
                return false;
            }
            if row[src] == 0 {
                return true;
            }
            remainder(row[src], value) == Some(0)
        }
        Generated::Plus { left, right, .. } => row[left].checked_add(row[right]) == Some(value),
        Generated::Times { left, right, .. } => row[left].checked_mul(row[right]) == Some(value),
        Generated::Abs { src, .. } => row[src].checked_abs() == Some(value),
        Generated::AbsInv { src, lo, hi, .. } => {
            let expected = row[src];
            if value < lo || value > hi || expected < 0 {
                return false;
            }
            value == expected || Some(value) == expected.checked_neg()
        }
        Generated::Quotient {
            dividend, divisor, ..
        } => super::arithmetic::quotient(row[dividend], row[divisor]) == Some(value),
        Generated::Dividend {
            quot,
            divisor,
            lo,
            hi,
            ..
        } => {
            if value < lo || value > hi {
                return false;
            }
            super::arithmetic::quotient(value, row[divisor]) == Some(row[quot])
        }
    }
}

fn collect_generated(
    step: Generated,
    row: &[i32],
    out: &mut Vec<i32>,
    stats: &mut EnumerationStats,
) {
    match step {
        Generated::Remainder { src, lo, hi, .. } => {
            stats.expression_evaluations = stats.expression_evaluations.saturating_add(1);
            multiples_in_range(row[src], lo, hi, out);
        }
        Generated::Divisors { src, lo, hi, .. } => {
            stats.expression_evaluations = stats.expression_evaluations.saturating_add(1);
            divisors_in_range(row[src], lo, hi, out);
        }
        Generated::Plus { left, right, .. } => {
            stats.expression_evaluations = stats.expression_evaluations.saturating_add(1);
            if let Some(value) = row[left].checked_add(row[right]) {
                out.push(value);
            }
        }
        Generated::Times { left, right, .. } => {
            stats.expression_evaluations = stats.expression_evaluations.saturating_add(1);
            if let Some(value) = row[left].checked_mul(row[right]) {
                out.push(value);
            }
        }
        Generated::Abs { src, .. } => {
            stats.expression_evaluations = stats.expression_evaluations.saturating_add(1);
            if let Some(value) = row[src].checked_abs() {
                out.push(value);
            }
        }
        Generated::AbsInv { src, lo, hi, .. } => {
            stats.expression_evaluations = stats.expression_evaluations.saturating_add(1);
            // `src` holds `|x|`. A negative image is unsatisfiable.
            let value = row[src];
            if value >= 0 && value >= lo && value <= hi {
                out.push(value);
            }
            if value >= 0
                && let Some(neg) = value.checked_neg()
                && neg >= lo
                && neg <= hi
                && neg != value
            {
                out.push(neg);
            }
        }
        Generated::Quotient {
            dividend, divisor, ..
        } => {
            stats.expression_evaluations = stats.expression_evaluations.saturating_add(1);
            if let Some(value) = super::arithmetic::quotient(row[dividend], row[divisor]) {
                out.push(value);
            }
        }
        Generated::Dividend {
            quot,
            divisor,
            lo,
            hi,
            ..
        } => {
            stats.expression_evaluations = stats.expression_evaluations.saturating_add(1);
            dividends_for_quotient(row[divisor], row[quot], lo, hi, out);
        }
    }
}

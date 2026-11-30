use std::convert::Infallible;

use super::*;
use crate::catalog::Limits;
use crate::{Sign, Value, ValueLimits, ValueNode};

fn values() -> Vec<Value> {
    let mut values = vec![
        Value::Symbol("b".into()),
        Value::Number(3),
        Value::String("a".into()),
        Value::Symbol("a".into()),
        Value::Number(-7),
        Value::Infimum,
        Value::Supremum,
        Value::String(String::new()),
        Value::Symbol("abcdefghx".into()),
        Value::Symbol("abcdefgha".into()),
        Value::Symbol("abcdefgh".into()),
        Value::String("a\0".into()),
        Value::String("a".into()),
        Value::Number(i32::MIN),
        Value::Number(i32::MAX),
    ];
    let nodes = |nodes: Vec<ValueNode>| {
        Value::from_nodes(
            nodes,
            ValueLimits {
                max_nodes: 64,
                max_depth: 64,
                max_bytes: 1 << 16,
            },
        )
        .unwrap()
    };
    let f = |name: &str, arity| ValueNode::Function {
        name: name.into(),
        sign: Sign::Positive,
        arity,
    };
    values.push(nodes(vec![
        f("f", 2),
        ValueNode::Number(2),
        ValueNode::Symbol("a".into()),
    ]));
    values.push(nodes(vec![f("f", 1), ValueNode::Number(1)]));
    values.push(nodes(vec![f("g", 1), f("f", 1), ValueNode::Number(1)]));
    values.push(nodes(vec![
        ValueNode::Tuple { arity: 2 },
        ValueNode::Number(1),
        ValueNode::Number(2),
    ]));
    let t = |arity| ValueNode::Tuple { arity };
    let n = ValueNode::Number;
    let y = |text: &str| ValueNode::Symbol(text.into());
    values.push(nodes(vec![f("abcdefgh", 1), n(1)]));
    values.push(nodes(vec![f("abcdefghi", 1), n(1)]));
    values.push(nodes(vec![f("abcdefghi", 1), n(0)]));
    values.push(nodes(vec![f("ab\0", 1), n(5)]));
    values.push(nodes(vec![f("ab", 1), n(9)]));
    values.push(nodes(vec![
        ValueNode::Function {
            name: "f".into(),
            sign: Sign::Negative,
            arity: 1,
        },
        n(1),
    ]));
    values.push(nodes(vec![t(3), n(1), y("abcdefghijk"), n(3)]));
    values.push(nodes(vec![t(3), n(1), y("abcdefghijk"), n(2)]));
    values.push(nodes(vec![t(3), n(1), y("abcdefghijj"), n(9)]));
    values.push(nodes(vec![t(1), t(1), t(1), t(1), t(1), t(1), t(1), n(2)]));
    values.push(nodes(vec![t(1), t(1), t(1), t(1), t(1), t(1), t(1), n(1)]));
    values.push(nodes(vec![t(2), t(2), n(1), n(2), n(3)]));
    values.push(nodes(vec![t(2), t(2), n(1), n(2), n(-3)]));
    values.push(nodes(vec![t(2), n(1), t(0)]));
    values.push(nodes(vec![t(2), n(1), ValueNode::Supremum]));
    values
}

fn ordered(values: &[Value]) -> (Store, Vec<TermId>) {
    ordered_within(values, Limits::default())
}

fn ordered_within(values: &[Value], limits: Limits) -> (Store, Vec<TermId>) {
    let mut store = Store::new(16_000_000);
    let ids = values
        .iter()
        .map(|value| store.import_value(value, limits).unwrap())
        .collect();
    store.order_terms(|| Ok::<_, Infallible>(())).unwrap();
    (store, ids)
}

#[test]
fn identities_follow_typed_content_order() {
    let (mut store, ids) = ordered(&values());
    let snapshot = store.snapshot(0).unwrap();
    let count = snapshot.data.vocabulary.counts.terms;
    assert!(count >= ids.len());
    for left in 0..count {
        for right in 0..count {
            let term = |position| TermRef::new(&snapshot, TermId::from_position(position)).unwrap();
            let (left, right) = (term(left), term(right));
            let by_identity = left.content_order(right).expect("one frozen generation");
            let by_content =
                super::super::super::compare::term_contents_with(left, right, &mut || {
                    Ok::<_, Infallible>(())
                })
                .unwrap();
            assert_eq!(by_identity, by_content);
        }
    }
}

#[test]
fn identities_do_not_depend_on_arrival_order() {
    // Pairwise identity order of the same values, read through each run's
    // own term identities in the forward value order.
    let pairwise = |values: &[Value], reversed: bool| {
        let (mut store, ids) = ordered(values);
        let snapshot = store.snapshot(0).unwrap();
        let n = ids.len();
        let id = |index: usize| {
            if reversed {
                ids[n - 1 - index]
            } else {
                ids[index]
            }
        };
        let mut orders = Vec::new();
        for left in 0..n {
            for right in 0..n {
                let term = |index| TermRef::new(&snapshot, id(index)).unwrap();
                orders.push(term(left).content_order(term(right)).unwrap());
            }
        }
        orders
    };
    let forward = values();
    let mut backward = forward.clone();
    backward.reverse();
    assert_eq!(pairwise(&forward, false), pairwise(&backward, true));
}

#[test]
fn an_unfrozen_tail_has_no_identity_order() {
    let mut store = Store::new(16_000_000);
    let a = store
        .import_value(&Value::Number(1), Limits::default())
        .unwrap();
    let b = store
        .import_value(&Value::Number(2), Limits::default())
        .unwrap();
    let snapshot = store.snapshot(0).unwrap();
    let (a, b) = (
        TermRef::new(&snapshot, a).unwrap(),
        TermRef::new(&snapshot, b).unwrap(),
    );
    assert_eq!(a.content_order(b), None);
    assert_eq!(a.cmp(&b), std::cmp::Ordering::Less);
}

#[test]
fn deep_terms_compare_by_content_without_identities() {
    let chain = |depth: usize, leaf: i32| {
        let mut nodes = vec![ValueNode::Tuple { arity: 1 }; depth];
        nodes.push(ValueNode::Number(leaf));
        Value::from_nodes(
            nodes,
            ValueLimits {
                max_nodes: usize::MAX,
                max_depth: usize::MAX,
                max_bytes: usize::MAX,
            },
        )
        .unwrap()
    };
    let unbounded = Limits {
        max_nodes: usize::MAX,
        max_depth: usize::MAX,
        max_bytes: usize::MAX,
    };
    let (mut store, ids) = ordered_within(
        &[chain(10_000, 2), chain(10_000, 1), chain(3, 1)],
        unbounded,
    );
    let snapshot = store.snapshot(0).unwrap();
    let term = |id| TermRef::new(&snapshot, id).unwrap();
    let (deep_two, deep_one, shallow) = (term(ids[0]), term(ids[1]), term(ids[2]));
    assert_eq!(deep_two.content_order(deep_one), None);
    assert_eq!(deep_one.content_order(shallow), None);
    assert_eq!(deep_one.cmp(&deep_two), Ordering::Less);
    assert_eq!(shallow.cmp(&deep_one), Ordering::Less);
    let inner = shallow.child(0).unwrap();
    assert!(shallow.content_order(inner).is_some());
}
fn scalar_tail_for_capacity_review() -> Store {
    let mut store = Store::new(usize::MAX);
    for value in 0..4096 {
        store
            .import_value(&Value::Number(value), Limits::default())
            .unwrap();
    }
    store.restart_peak();
    store
}

#[test]
fn freeze_refuses_an_allowance_below_its_live_named_capacity() {
    let mut store = scalar_tail_for_capacity_review();
    let n = 4096_u128;
    let admitted = store.current_bytes() + 53 * n;
    store.ceiling(usize::try_from(admitted).unwrap()).unwrap();
    // Current code checks exactly 53N, then adds only its retained 4N order.
    // But freeze must keep >=84N named capacities simultaneously:
    // open payload/starts/hashes 44N + frozen payload/starts 36N + remap 4N.
    // Handles, entries, hash tables, headers, and sort scratch are extra.
    assert!(matches!(
        store.order_terms(|| Ok::<_, Infallible>(())),
        Err(Failure::Storage(Fault::Storage { .. }))
    ));
}

#[test]
fn freeze_peak_includes_simultaneous_open_and_frozen_buffers() {
    let mut store = scalar_tail_for_capacity_review();
    let initial = store.current_bytes();
    store.order_terms(|| Ok::<_, Infallible>(())).unwrap();
    assert!(store.peak_bytes() >= initial + 84 * 4096);
}

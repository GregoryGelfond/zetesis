//! Symbol and integer equality chains are safe and derive the shared witness.
//!
//! ASP-Core-2 treats `X = Y` as a binder when one side is already safe. These
//! programs are that case over symbols, plus the integer-data form of the
//! reported chain. One fact of each relation cannot show that the equality
//! filtered anything, so each chain also has an unmatched witness.

use std::collections::BTreeSet;
use std::num::NonZeroUsize;

use zetesis_core::{Atom, Value};

use crate::formula_support::with_source_workers;
use crate::test_support::answer_sets;

const REPORTED: &str = "\
aw(w1,n1). rw(w1,r1).
p(N,R) :- aw(V1,N), rw(V2,R), V1 = W, V2 = W.";

const CHAIN: &str = "\
aw(w1,n1). aw(w2,n2). rw(w1,r1). rw(w3,r3).
p(N,R) :- aw(V1,N), rw(V2,R), V1 = W, V2 = W.";

const CHAIN_WITH_WITNESS: &str = "\
aw(w1,n1). aw(w2,n2). rw(w1,r1). rw(w3,r3).
p(N,R,W) :- aw(V1,N), rw(V2,R), V1 = W, V2 = W.";

const REPEATED: &str = "\
aw(w1,n1). aw(w2,n2). rw(w1,r1).
p(N) :- aw(V1,N), V1 = W, W = V1.";

const REPEATED_WITH_WITNESS: &str = "\
aw(w1,n1). aw(w2,n2). rw(w1,r1).
p(N,W) :- aw(V1,N), V1 = W, W = V1.";

const LATER_ATOM: &str = "\
aw(w1,n1). aw(w2,n2). rw(w1,r1).
p(N) :- aw(V1,N), V1 = W, rw(W,_).";

const LATER_ATOM_WITH_WITNESS: &str = "\
aw(w1,n1). aw(w2,n2). rw(w1,r1).
p(N,W) :- aw(V1,N), V1 = W, rw(W,_).";

const SHARED_JOIN: &str = "\
aw(w1,n1). rw(w1,r1).
p(N,R) :- aw(V1,N), rw(V1,R), W = V1.";

const SHARED_JOIN_FILTER: &str = "\
aw(w1,n1). aw(w2,n2). rw(w1,r1). rw(w3,r3).
p(N,R) :- aw(V1,N), rw(V1,R), W = V1.";

const SHARED_JOIN_WITH_WITNESS: &str = "\
aw(w1,n1). aw(w2,n2). rw(w1,r1). rw(w3,r3).
p(N,R,W) :- aw(V1,N), rw(V1,R), W = V1.";

const OPEN_JOIN: &str = "\
aw(w1,n1). aw(w2,n2). rw(w1,r1). rw(w3,r3).
p(N,R) :- aw(V1,N), rw(V2,R), W = V1.";

const OPEN_JOIN_WITH_WITNESS: &str = "\
aw(w1,n1). aw(w2,n2). rw(w1,r1). rw(w3,r3).
p(N,R,W) :- aw(V1,N), rw(V2,R), W = V1.";

const INTEGER_CHAIN: &str = "\
aw(1,10). rw(1,20).
p(N,R) :- aw(V1,N), rw(V2,R), V1 = W, V2 = W.";

const INTEGER_CHAIN_FILTER: &str = "\
aw(1,10). aw(2,20). rw(1,11). rw(3,30).
p(N,R) :- aw(V1,N), rw(V2,R), V1 = W, V2 = W.";

const INTEGER_CHAIN_WITH_WITNESS: &str = "\
aw(1,10). aw(2,20). rw(1,11). rw(3,30).
p(N,R,W) :- aw(V1,N), rw(V2,R), V1 = W, V2 = W.";

fn show_value(value: &Value) -> String {
    match value {
        Value::Number(number) => number.to_string(),
        Value::Symbol(name) => name.clone(),
        Value::String(text) => format!("\"{text}\""),
        other => format!("{other:?}"),
    }
}

fn show_atom(atom: &Atom) -> String {
    let name = atom.predicate().name();
    let arguments: Vec<_> = atom.values().iter().map(show_value).collect();
    if arguments.is_empty() {
        name.to_owned()
    } else {
        format!("{name}({})", arguments.join(","))
    }
}

fn family(source: &str, workers: Option<usize>) -> BTreeSet<BTreeSet<String>> {
    let run = || {
        crate::formula_ground::ground(crate::formula_support::testing::prepare(source), None, None)
    };
    let result = match workers {
        Some(count) => with_source_workers(NonZeroUsize::new(count).unwrap(), run).0,
        None => run(),
    };
    let compiled = result.unwrap_or_else(|error| panic!("{source} workers={workers:?}: {error}"));
    answer_sets(&compiled.theory, &compiled.atoms)
        .into_iter()
        .map(|answer| answer.iter().map(show_atom).collect())
        .collect()
}

fn agrees(source: &str, expected: &[&str]) {
    let expected: BTreeSet<BTreeSet<String>> =
        BTreeSet::from([expected.iter().map(|atom| (*atom).to_owned()).collect()]);
    for workers in [None, Some(1), Some(8)] {
        assert_eq!(
            family(source, workers),
            expected,
            "workers={workers:?}\n{source}"
        );
    }
}

#[test]
fn symbol_equality_chain_derives_the_shared_head() {
    agrees(REPORTED, &["aw(w1,n1)", "p(n1,r1)", "rw(w1,r1)"]);
    agrees(
        CHAIN,
        &[
            "aw(w1,n1)",
            "aw(w2,n2)",
            "p(n1,r1)",
            "rw(w1,r1)",
            "rw(w3,r3)",
        ],
    );
    agrees(
        CHAIN_WITH_WITNESS,
        &[
            "aw(w1,n1)",
            "aw(w2,n2)",
            "p(n1,r1,w1)",
            "rw(w1,r1)",
            "rw(w3,r3)",
        ],
    );
}

#[test]
fn repeated_symbol_equality_keeps_the_bound_value() {
    agrees(
        REPEATED,
        &["aw(w1,n1)", "aw(w2,n2)", "p(n1)", "p(n2)", "rw(w1,r1)"],
    );
    agrees(
        REPEATED_WITH_WITNESS,
        &[
            "aw(w1,n1)",
            "aw(w2,n2)",
            "p(n1,w1)",
            "p(n2,w2)",
            "rw(w1,r1)",
        ],
    );
}

#[test]
fn equality_bound_symbol_selects_the_later_atom() {
    agrees(
        LATER_ATOM,
        &["aw(w1,n1)", "aw(w2,n2)", "p(n1)", "rw(w1,r1)"],
    );
    agrees(
        LATER_ATOM_WITH_WITNESS,
        &["aw(w1,n1)", "aw(w2,n2)", "p(n1,w1)", "rw(w1,r1)"],
    );
}

#[test]
fn shared_symbol_join_then_equality_derives_the_head() {
    agrees(SHARED_JOIN, &["aw(w1,n1)", "p(n1,r1)", "rw(w1,r1)"]);
    agrees(
        SHARED_JOIN_FILTER,
        &[
            "aw(w1,n1)",
            "aw(w2,n2)",
            "p(n1,r1)",
            "rw(w1,r1)",
            "rw(w3,r3)",
        ],
    );
    agrees(
        SHARED_JOIN_WITH_WITNESS,
        &[
            "aw(w1,n1)",
            "aw(w2,n2)",
            "p(n1,r1,w1)",
            "rw(w1,r1)",
            "rw(w3,r3)",
        ],
    );
}

#[test]
fn equality_copied_from_one_atom_leaves_the_other_open() {
    agrees(
        OPEN_JOIN,
        &[
            "aw(w1,n1)",
            "aw(w2,n2)",
            "p(n1,r1)",
            "p(n1,r3)",
            "p(n2,r1)",
            "p(n2,r3)",
            "rw(w1,r1)",
            "rw(w3,r3)",
        ],
    );
    agrees(
        OPEN_JOIN_WITH_WITNESS,
        &[
            "aw(w1,n1)",
            "aw(w2,n2)",
            "p(n1,r1,w1)",
            "p(n1,r3,w1)",
            "p(n2,r1,w2)",
            "p(n2,r3,w2)",
            "rw(w1,r1)",
            "rw(w3,r3)",
        ],
    );
}

#[test]
fn integer_equality_chain_derives_the_shared_head() {
    agrees(INTEGER_CHAIN, &["aw(1,10)", "p(10,20)", "rw(1,20)"]);
    agrees(
        INTEGER_CHAIN_FILTER,
        &["aw(1,10)", "aw(2,20)", "p(10,11)", "rw(1,11)", "rw(3,30)"],
    );
    agrees(
        INTEGER_CHAIN_WITH_WITNESS,
        &["aw(1,10)", "aw(2,20)", "p(10,11,1)", "rw(1,11)", "rw(3,30)"],
    );
}

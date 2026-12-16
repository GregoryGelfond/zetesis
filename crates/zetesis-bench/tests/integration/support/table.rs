//! Tests whose proposition is that one mapping is as a table gives it.

use std::fmt::Debug;

/// Assert that each row's value is the one the table expects, naming every
/// row that is not: each row is its name, the value found and the value
/// expected.
pub(crate) fn assert_rows<Value: PartialEq + Debug>(
    rows: impl IntoIterator<Item = (&'static str, Value, Value)>,
) {
    let wrong: Vec<String> = rows
        .into_iter()
        .filter(|(_, found, expected)| found != expected)
        .map(|(row, found, expected)| format!("{row}: found {found:?}, expected {expected:?}"))
        .collect();
    assert!(
        wrong.is_empty(),
        "rows not as tabled:\n{}",
        wrong.join("\n")
    );
}

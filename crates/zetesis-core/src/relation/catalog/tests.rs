use crate::atom_registry::{AtomRegistry, Limits as AtomLimits};
use crate::catalog::{AtomRef, Atoms, PredicateRef, ReadError, TermRef};
use proptest::prelude::*;

use super::{Canonical, Catalog, CatalogFailure, Insertion, Lookup, Preparation, Runs};
use crate::relation::{Failure, Limits, Relation, Resource, Storage};
use crate::{Atom, Predicate, Sign, Value, ValueLimits, ValueNode};

mod dictionary;
mod interned;
mod rows;

fn atom(left: i32, right: i32) -> Atom {
    Atom::new(
        Predicate::new("pair", 2).unwrap(),
        vec![Value::Number(left), Value::Number(right)],
    )
    .unwrap()
}

// Owned descriptions enter only this fixture's shared authority. Every tested
// relation operation uses canonical references and reports metadata costs alone.
struct Fixture {
    authority: AtomRegistry,
    rows: Catalog,
}

fn atom_limits() -> AtomLimits {
    AtomLimits::for_atoms(65_536, 64 * 1024 * 1024)
}

impl Fixture {
    fn new(predicate: &Predicate, limits: Limits) -> Result<Self, CatalogFailure> {
        let mut authority = AtomRegistry::default();
        let declared = authority
            .declare_predicate_with(predicate, atom_limits(), || Ok::<_, ()>(()))
            .unwrap();
        let rows = Catalog::new(authority.read(), declared, limits)?;
        Ok(Self { authority, rows })
    }

    /// The same owner with the interner's term identities as equality IDs.
    fn interned(predicate: &Predicate, limits: Limits) -> Result<Self, CatalogFailure> {
        let mut authority = AtomRegistry::default();
        let declared = authority
            .declare_predicate_with(predicate, atom_limits(), || Ok::<_, ()>(()))
            .unwrap();
        let rows = Catalog::interned(authority.read(), declared, limits)?;
        Ok(Self { authority, rows })
    }

    fn insert(&mut self, atom: &Atom, limits: Limits) -> Result<Insertion, CatalogFailure> {
        let canonical = self
            .authority
            .entry_atom_with(atom, atom_limits(), || Ok::<_, ()>(()))
            .unwrap()
            .insert_ref_with(atom_limits(), || Ok::<_, ()>(()))
            .unwrap();
        self.rows.insert(canonical, limits)
    }

    fn atoms(&self) -> Vec<AtomRef<'_>> {
        self.source().iter().collect()
    }

    fn source(&self) -> Atoms<'_> {
        self.rows.atoms(self.authority.read()).unwrap()
    }

    fn predicate(&self) -> PredicateRef<'_> {
        self.rows.predicate(self.authority.read()).unwrap()
    }

    fn view(&self) -> Relation<'_> {
        self.rows.view(self.authority.read()).unwrap()
    }

    fn lookup<'a>(
        &self,
        atom: impl Into<AtomRef<'a>>,
        limits: Limits,
    ) -> Result<Lookup, CatalogFailure> {
        self.rows.lookup(self.authority.read(), atom.into(), limits)
    }

    fn canonical(&self, limits: Limits) -> Result<Canonical, CatalogFailure> {
        self.rows.canonical(self.authority.read(), limits)
    }

    fn prepare_ordered(&mut self, limits: Limits) -> Result<Preparation<'_>, CatalogFailure> {
        self.rows.prepare_ordered(self.authority.read(), limits)
    }

    fn ordered(&self) -> Option<Runs<'_>> {
        self.rows.ordered()
    }
    fn retained_bytes(&self) -> usize {
        self.rows.retained_bytes()
    }
    fn construction(&self) -> Storage {
        self.rows.construction()
    }
    fn clear(&mut self, limits: Limits) -> Result<Storage, CatalogFailure> {
        self.rows.clear(limits)
    }
}

fn owner() -> Fixture {
    Fixture::new(&Predicate::new("pair", 2).unwrap(), Limits::default()).unwrap()
}

/// Row IDs of a prepared catalog in canonical order, merged from its runs.
fn ids(catalog: &Fixture) -> Vec<usize> {
    catalog.canonical(Limits::default()).expect("prepared").ids
}

#[test]
fn insertion_preserves_existing_equality_ids() {
    let mut catalog = owner();
    catalog.insert(&atom(9, 3), Limits::default()).unwrap();
    let before: Vec<Vec<u32>> = catalog
        .view()
        .columns()
        .map(|column| column.iter().collect::<Vec<_>>())
        .collect();
    for tuple in [atom(1, 8), atom(8, 1), atom(3, 3), atom(0, 9)] {
        catalog.insert(&tuple, Limits::default()).unwrap();
    }
    let view = catalog.view();
    for (column, previous) in before.iter().enumerate() {
        assert_eq!(
            view.column(column)
                .unwrap()
                .iter()
                .take(previous.len())
                .collect::<Vec<_>>(),
            *previous
        );
    }
    for (row, original) in catalog.atoms().iter().enumerate() {
        for column in 0..2 {
            assert_eq!(
                view.row(row).unwrap().value(column).unwrap(),
                original.values().at(column).unwrap()
            );
        }
    }
}

#[test]
fn duplicate_insertion_reuses_the_original_row() {
    let mut catalog = owner();
    assert_eq!(
        catalog.insert(&atom(4, 7), Limits::default()).unwrap().row,
        0
    );
    let duplicate = catalog.insert(&atom(4, 7), Limits::default()).unwrap();
    assert!(!duplicate.inserted);
    assert_eq!(duplicate.row, 0);
    assert_eq!(catalog.atoms(), [atom(4, 7)]);
}

#[test]
fn failed_work_admission_preserves_all_rows() {
    let mut reference = owner();
    reference.insert(&atom(4, 7), Limits::default()).unwrap();
    let required = reference
        .insert(&atom(1, 9), Limits::default())
        .unwrap()
        .storage
        .construction_work;
    for limit in 0..required {
        let mut catalog = owner();
        catalog.insert(&atom(4, 7), Limits::default()).unwrap();
        assert!(matches!(
            catalog.insert(
                &atom(1, 9),
                Limits {
                    max_work: u64::try_from(limit).unwrap(),
                    ..Default::default()
                }
            ),
            Err(CatalogFailure {
                error: Failure::Limit {
                    resource: Resource::Work,
                    ..
                },
                ..
            })
        ));
        dictionary::assert_translation(&catalog);
        assert_eq!(catalog.atoms(), &[atom(4, 7)]);
        let view = catalog.view();
        assert_eq!(view.row_count(), 1);
        assert!(view.columns().all(|column| column.len() == 1));
        assert_eq!(
            view.row(0).unwrap().value(0),
            Some(TermRef::from(&Value::Number(4)))
        );
        assert!(
            catalog
                .insert(&atom(1, 9), Limits::default())
                .unwrap()
                .inserted
        );
    }
}

#[test]
fn failed_value_admission_publishes_no_dictionary_entries() {
    let mut catalog = owner();
    catalog.insert(&atom(4, 4), Limits::default()).unwrap();
    assert!(matches!(
        catalog.insert(
            &atom(1, 9),
            Limits {
                max_values: 2,
                ..Default::default()
            }
        ),
        Err(CatalogFailure {
            error: Failure::Limit {
                resource: Resource::Values,
                ..
            },
            ..
        })
    ));
    assert_eq!(catalog.atoms(), &[atom(4, 4)]);
    let result = catalog.insert(&atom(1, 9), Limits::default()).unwrap();
    assert_eq!(result.row, 1);
    assert!(result.inserted);
}

#[test]
fn views_do_not_rebuild_the_layout() {
    let mut catalog = owner();
    for value in 0..65 {
        catalog
            .insert(&atom(value, value + 1), Limits::default())
            .unwrap();
    }
    let first = catalog.view();
    let second = catalog.view();
    assert_eq!(first.storage().construction_work, 0);
    assert_eq!(second.storage().construction_work, 0);
    let (crate::relation::Column::U8(first_cells), crate::relation::Column::U8(second_cells)) =
        (first.column(0).unwrap(), second.column(0).unwrap())
    else {
        panic!("small relation keeps byte cells");
    };
    assert!(std::ptr::eq(first_cells, second_cells));
    let query = first.query(&[], Limits::default()).unwrap();
    let rows = second.all(Limits::default()).unwrap();
    assert!(matches!(
        second.select(&query, &rows, Limits::default()),
        Err(Failure::Owner)
    ));
}

#[test]
fn construction_reports_its_completed_column_work() {
    let catalog = owner();
    assert_eq!(catalog.construction().construction_work, 2);
    assert_eq!(
        catalog.construction().retained_bytes,
        catalog.retained_bytes()
    );
    let Err(failure) = Fixture::new(
        &Predicate::new("pair", 2).unwrap(),
        Limits {
            max_work: 1,
            ..Default::default()
        },
    ) else {
        panic!("the second column must exceed the work allowance");
    };
    assert_eq!(failure.work, 1);
    assert_eq!(failure.retained_bytes, 0);
    assert_eq!(
        failure.error,
        Failure::Limit {
            resource: Resource::Work,
            observed: 2,
            limit: 1
        }
    );
}

#[test]
fn lookup_reports_inclusive_work_admission() {
    let mut catalog = owner();
    catalog.insert(&atom(4, 7), Limits::default()).unwrap();
    let receipt = catalog.lookup(&atom(4, 7), Limits::default()).unwrap();
    assert_eq!(receipt.row, Some(0));
    let required = u64::try_from(receipt.storage.construction_work).unwrap();
    assert!(required > 0);
    let exact = catalog
        .lookup(
            &atom(4, 7),
            Limits {
                max_work: required,
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(exact, receipt);
    let short = catalog
        .lookup(
            &atom(4, 7),
            Limits {
                max_work: required - 1,
                ..Default::default()
            },
        )
        .unwrap_err();
    assert!(short.work < u128::from(required));
    assert_eq!(short.retained_bytes, catalog.retained_bytes());
    assert_eq!(
        short.error,
        Failure::Limit {
            resource: Resource::Work,
            observed: u128::from(required),
            limit: u128::from(required - 1)
        }
    );
}

#[test]
fn borrowed_views_do_not_duplicate_owner_capacity() {
    let mut catalog = owner();
    catalog.insert(&atom(4, 7), Limits::default()).unwrap();
    let first = catalog.view();
    let second = catalog.view();
    assert_eq!(
        first.storage().retained_bytes,
        std::mem::size_of_val(&first)
    );
    assert_eq!(
        second.storage().retained_bytes,
        std::mem::size_of_val(&second)
    );
    assert!(catalog.retained_bytes() > first.storage().retained_bytes);
}

#[test]
fn sorted_positions_borrow_the_original_atoms() {
    let mut catalog = owner();
    for value in [9, 2, 5] {
        catalog.insert(&atom(value, 0), Limits::default()).unwrap();
    }
    catalog.prepare_ordered(Limits::default()).unwrap();
    assert_eq!(ids(&catalog), [1, 2, 0]);
    assert_eq!(catalog.ordered().unwrap().len(), 3);
}

#[test]
fn append_dictionary_preserves_complete_value_kinds() {
    let mut catalog = owner();
    let compound = Value::from_nodes(
        vec![ValueNode::Tuple { arity: 1 }, ValueNode::Number(1)],
        ValueLimits::default(),
    )
    .unwrap();
    let values = [
        Value::Number(1),
        Value::String("1".into()),
        Value::Symbol("1".into()),
        compound,
        Value::Infimum,
        Value::Supremum,
    ];
    for value in &values {
        catalog
            .insert(
                &Atom::new(
                    Predicate::new("pair", 2).unwrap(),
                    vec![value.clone(), value.clone()],
                )
                .unwrap(),
                Limits::default(),
            )
            .unwrap();
    }
    for (row, value) in values.iter().enumerate() {
        let view = catalog.view();
        assert_eq!(view.row(row).unwrap().value(0), Some(TermRef::from(value)));
        assert_eq!(view.row(row).unwrap().value(1), Some(TermRef::from(value)));
        assert_eq!(
            catalog
                .lookup(catalog.atoms()[row], Limits::default())
                .unwrap()
                .row,
            Some(row)
        );
    }
    assert_eq!(catalog.rows.layout.dictionary.len(), values.len());
}

#[test]
fn opposite_predicate_sign_refuses_without_publication() {
    let mut catalog = owner();
    let negative = Atom::new(
        Predicate::with_sign("pair", 2, Sign::Negative).unwrap(),
        vec![Value::Number(1), Value::Number(2)],
    )
    .unwrap();
    assert_eq!(
        catalog
            .insert(&negative, Limits::default())
            .unwrap_err()
            .error,
        Failure::Read(ReadError::Predicate)
    );
    assert_eq!(catalog.atoms(), [] as [crate::relation::AtomRef<'_>; 0]);
}

#[test]
fn nullary_append_retains_one_empty_tuple() {
    let predicate = Predicate::new("p", 0).unwrap();
    let mut catalog = Fixture::new(&predicate, Limits::default()).unwrap();
    let atom = Atom::new(predicate, vec![]).unwrap();
    assert!(catalog.insert(&atom, Limits::default()).unwrap().inserted);
    assert!(!catalog.insert(&atom, Limits::default()).unwrap().inserted);
    assert_eq!(catalog.view().row_count(), 1);
    assert_eq!(catalog.view().columns().len(), 0);
}

#[test]
fn insertion_admits_exact_peak_capacity() {
    let mut reference = owner();
    reference.insert(&atom(4, 7), Limits::default()).unwrap();
    let peak = reference
        .insert(&atom(1, 9), Limits::default())
        .unwrap()
        .storage
        .peak_construction_bytes;
    let mut exact = owner();
    exact.insert(&atom(4, 7), Limits::default()).unwrap();
    assert!(
        exact
            .insert(
                &atom(1, 9),
                Limits {
                    max_bytes: peak,
                    ..Default::default()
                }
            )
            .unwrap()
            .inserted
    );
    let mut short = owner();
    short.insert(&atom(4, 7), Limits::default()).unwrap();
    let failure = short
        .insert(
            &atom(1, 9),
            Limits {
                max_bytes: peak - 1,
                ..Default::default()
            },
        )
        .unwrap_err();
    assert!(matches!(
        failure.error,
        Failure::Limit {
            resource: Resource::Bytes,
            ..
        }
    ));
    assert_eq!(short.atoms(), &[atom(4, 7)]);
    assert_eq!(failure.retained_bytes, short.retained_bytes());
    dictionary::assert_translation(&short);
    assert!(
        short
            .insert(&atom(1, 9), Limits::default())
            .unwrap()
            .inserted
    );
}

proptest! {
    #[test]
    fn append_views_match_bulk_typed_selection(tuples in prop::collection::vec((-8_i32..8,-8_i32..8),0..48), left in -9_i32..9, right in -9_i32..9) {
        let mut catalog=owner();
        for (x,y) in tuples { catalog.insert(&atom(x,y),Limits::default()).unwrap(); }
        let expected=catalog.atoms().iter().enumerate().filter_map(|(row,atom)|(atom.values().iter().eq([Value::Number(left),Value::Number(right)].iter().map(TermRef::from))).then_some(row)).collect::<Vec<_>>();
        let view=catalog.view();
        let bulk=Relation::from_refs(catalog.predicate(),catalog.source(),Limits::default()).unwrap();
        for relation in [&view,&bulk] {
            let l=Value::Number(left);let r=Value::Number(right);
            let query=relation.query(&[(0,TermRef::from(&l)),(1,TermRef::from(&r))],Limits::default()).unwrap();
            let rows=relation.all(Limits::default()).unwrap();
            let selected = relation.select(&query,&rows,Limits::default()).unwrap();
            prop_assert_eq!(selected.positions(),expected.as_slice());
        }
    }
}

#[test]
fn prepared_order_reuses_the_published_extent() {
    let mut catalog = owner();
    for value in [9, 2, 5] {
        catalog.insert(&atom(value, 0), Limits::default()).unwrap();
    }
    assert!(catalog.ordered().is_none());
    let preparation = catalog.prepare_ordered(Limits::default()).unwrap().storage;
    assert!(preparation.construction_work > 0);
    let reused = catalog
        .prepare_ordered(Limits {
            max_work: 0,
            ..Limits::default()
        })
        .unwrap();
    assert_eq!(reused.storage.construction_work, 0);
    assert_eq!(reused.storage.retained_bytes, preparation.retained_bytes);
    assert_eq!(reused.runs.len(), 3);
    for (position, value) in [2, 5, 9].into_iter().enumerate() {
        assert_eq!(catalog.atoms()[ids(&catalog)[position]], atom(value, 0));
    }
}

#[test]
fn duplicate_insert_preserves_prepared_order() {
    let mut catalog = owner();
    catalog.insert(&atom(2, 9), Limits::default()).unwrap();
    catalog.prepare_ordered(Limits::default()).unwrap();
    assert!(
        !catalog
            .insert(&atom(2, 9), Limits::default())
            .unwrap()
            .inserted
    );
    assert_eq!(ids(&catalog), [0]);
    assert_eq!(
        catalog
            .prepare_ordered(Limits {
                max_work: 0,
                ..Limits::default()
            })
            .unwrap()
            .storage
            .construction_work,
        0
    );
}

fn rotation_owner() -> Fixture {
    let predicate = Predicate::new("quad", 4).unwrap();
    let mut catalog = Fixture::new(&predicate, Limits::default()).unwrap();
    catalog
        .insert(
            &Atom::new(predicate, vec![Value::Number(40); 4]).unwrap(),
            Limits::default(),
        )
        .unwrap();
    catalog.prepare_ordered(Limits::default()).unwrap();
    catalog
}

fn rotating_tuple() -> Atom {
    Atom::new(
        Predicate::new("quad", 4).unwrap(),
        [30, 20, 10, 50].map(Value::Number).to_vec(),
    )
    .unwrap()
}

#[test]
fn refused_rotation_preserves_the_published_extent() {
    let mut reference = rotation_owner();
    let before = dictionary::inverse_bytes(&reference);
    let required = reference
        .insert(&rotating_tuple(), Limits::default())
        .unwrap()
        .storage
        .construction_work;
    assert_eq!(reference.rows.layout.dictionary.len(), 5);
    assert!(dictionary::inverse_bytes(&reference) > before);
    dictionary::assert_translation(&reference);
    for limit in 0..required {
        let mut catalog = rotation_owner();
        let original: Vec<Atom> = catalog
            .atoms()
            .into_iter()
            .map(|atom| atom.to_atom(ValueLimits::default()).unwrap())
            .collect();
        let original_ids: Vec<Vec<u32>> = catalog
            .view()
            .columns()
            .map(|column| column.iter().collect::<Vec<_>>())
            .collect();
        let failure = catalog
            .insert(
                &rotating_tuple(),
                Limits {
                    max_work: u64::try_from(limit).unwrap(),
                    ..Limits::default()
                },
            )
            .unwrap_err();
        assert!(matches!(failure.error, Failure::Limit {
            resource: Resource::Work, observed, limit: bound
        } if bound == limit && observed > bound));
        assert!(failure.work <= limit);
        assert_eq!(catalog.atoms(), original);
        assert_eq!(catalog.rows.layout.dictionary.len(), 1);
        assert_eq!(
            catalog
                .view()
                .columns()
                .map(|column| column.iter().collect::<Vec<_>>())
                .collect::<Vec<_>>(),
            original_ids
        );
        let rows = catalog
            .ordered()
            .expect("refusal preserves prior preparation");
        assert_eq!(rows.len(), 1);
        assert_eq!(ids(&catalog), [0]);
        assert_eq!(
            catalog
                .lookup(&rotating_tuple(), Limits::default())
                .unwrap()
                .row,
            None
        );
        assert_eq!(failure.retained_bytes, catalog.retained_bytes());
        dictionary::assert_translation(&catalog);
        catalog
            .insert(&rotating_tuple(), Limits::default())
            .unwrap();
        dictionary::assert_translation(&catalog);
    }
    let mut exact = rotation_owner();
    let insertion = exact
        .insert(
            &rotating_tuple(),
            Limits {
                max_work: u64::try_from(required).unwrap(),
                ..Limits::default()
            },
        )
        .unwrap();
    assert_eq!(insertion.row, 1);
    assert!(exact.ordered().is_none());
    assert_eq!(
        exact
            .lookup(&rotating_tuple(), Limits::default())
            .unwrap()
            .row,
        Some(1)
    );
}

#[test]
fn refused_preparation_publishes_no_partial_order() {
    let mut reference = owner();
    for value in [9, 2, 5] {
        reference
            .insert(&atom(value, 0), Limits::default())
            .unwrap();
    }
    let required = reference
        .prepare_ordered(Limits::default())
        .unwrap()
        .storage
        .construction_work;
    for limit in 0..required {
        let mut catalog = owner();
        for value in [9, 2, 5] {
            catalog.insert(&atom(value, 0), Limits::default()).unwrap();
        }
        let Err(failure) = catalog.prepare_ordered(Limits {
            max_work: u64::try_from(limit).unwrap(),
            ..Limits::default()
        }) else {
            panic!("every shorter prefix must refuse preparation");
        };
        assert!(matches!(
            failure.error,
            Failure::Limit {
                resource: Resource::Work,
                ..
            }
        ));
        assert!(catalog.ordered().is_none());
        assert_eq!(catalog.atoms(), [atom(9, 0), atom(2, 0), atom(5, 0)]);
        assert_eq!(
            catalog
                .prepare_ordered(Limits::default())
                .unwrap()
                .runs
                .len(),
            3
        );
        for (position, value) in [2, 5, 9].into_iter().enumerate() {
            assert_eq!(catalog.atoms()[ids(&catalog)[position]], atom(value, 0));
        }
    }
}

#[test]
fn nested_capacity_includes_owned_spare_storage() {
    // The predicate's name is shared and counted by its bytes; the values'
    // spare storage is owned and counted by capacity.
    let mut name = String::with_capacity(64);
    name.push('p');
    let mut text = String::with_capacity(128);
    text.push('x');
    let mut values = Vec::with_capacity(8);
    let expected = name.len() as u128
        + values.capacity() as u128 * std::mem::size_of::<Value>() as u128
        + text.capacity() as u128;
    values.push(Value::String(text));
    let atom = Atom::new(Predicate::new(name, 1).unwrap(), values).unwrap();
    assert_eq!(atom.checked_payload_capacity_bytes(), Some(expected));
    assert!(
        atom.checked_payload_capacity_bytes().unwrap() > atom.values()[0].payload_bytes() as u128
    );
}

#[test]
fn clear_starts_a_new_local_extent() {
    let mut catalog = owner();
    catalog.insert(&atom(9, 3), Limits::default()).unwrap();
    catalog.insert(&atom(1, 8), Limits::default()).unwrap();
    catalog.prepare_ordered(Limits::default()).unwrap();
    let receipt = catalog.clear(Limits::default()).unwrap();
    assert_eq!(catalog.atoms(), [] as [crate::relation::AtomRef<'_>; 0]);
    assert!(catalog.ordered().unwrap().is_empty());
    assert!(
        catalog
            .view()
            .columns()
            .all(crate::relation::Column::is_empty)
    );
    assert_eq!(
        catalog.lookup(&atom(9, 3), Limits::default()).unwrap().row,
        None
    );
    assert_eq!(receipt.retained_bytes, catalog.retained_bytes());
    assert!(catalog.retained_bytes() > owner().retained_bytes());
    let inserted = catalog.insert(&atom(7, 2), Limits::default()).unwrap();
    assert_eq!(inserted.row, 0);
    assert_eq!(
        catalog.view().column(0).unwrap().iter().collect::<Vec<_>>(),
        [0]
    );
    assert_eq!(
        catalog.view().column(1).unwrap().iter().collect::<Vec<_>>(),
        [1]
    );
    dictionary::assert_translation(&catalog);
    // Clearing extensional truth neither transfers nor deletes canonical identity.
    assert_eq!(catalog.authority.get(0).unwrap(), atom(9, 3));
    assert_eq!(catalog.authority.get(1).unwrap(), atom(1, 8));
}

#[test]
fn refused_clear_preserves_the_prepared_extent() {
    let mut catalog = owner();
    catalog.insert(&atom(9, 3), Limits::default()).unwrap();
    catalog.prepare_ordered(Limits::default()).unwrap();
    let mut reference = owner();
    reference.insert(&atom(9, 3), Limits::default()).unwrap();
    reference.prepare_ordered(Limits::default()).unwrap();
    let required = u64::try_from(
        reference
            .clear(Limits::default())
            .unwrap()
            .construction_work,
    )
    .unwrap();
    let Err(failure) = catalog.clear(Limits {
        max_work: required - 1,
        ..Limits::default()
    }) else {
        panic!("reset must be admitted before clearing membership");
    };
    assert_eq!(
        failure.error,
        Failure::Limit {
            resource: Resource::Work,
            observed: required.into(),
            limit: (required - 1).into()
        }
    );
    assert_eq!(catalog.atoms(), [atom(9, 3)]);
    assert_eq!(ids(&catalog), [0]);
    assert_eq!(
        catalog.view().column(0).unwrap().iter().collect::<Vec<_>>(),
        [0]
    );
    assert_eq!(
        catalog.view().column(1).unwrap().iter().collect::<Vec<_>>(),
        [1]
    );
    catalog
        .clear(Limits {
            max_work: required,
            ..Limits::default()
        })
        .unwrap();
    assert_eq!(catalog.atoms(), [] as [crate::relation::AtomRef<'_>; 0]);
}

#[test]
fn ordered_ids_preserve_rows_when_ranks_move() {
    let mut catalog = owner();
    assert!(catalog.ordered().unwrap().is_empty());
    for (id, value) in [9, 2, 5].into_iter().enumerate() {
        assert_eq!(
            catalog
                .insert(&atom(value, 0), Limits::default())
                .unwrap()
                .row,
            id
        );
    }
    catalog.prepare_ordered(Limits::default()).unwrap();
    assert_eq!(ids(&catalog), [1, 2, 0]);
    assert_eq!(
        catalog.insert(&atom(0, 0), Limits::default()).unwrap().row,
        3
    );
    catalog.prepare_ordered(Limits::default()).unwrap();
    let canonical = ids(&catalog);
    for (rank, (id, value)) in [(3, 0), (1, 2), (2, 5), (0, 9)].into_iter().enumerate() {
        assert_eq!(canonical[rank], id);
        assert_eq!(catalog.atoms()[id], atom(value, 0));
    }
    // The appended smaller tuple is its own run; the older rows kept theirs.
    let runs = catalog.ordered().unwrap();
    assert_eq!(runs.levels(), [vec![1, 2, 0]]);
    assert_eq!(runs.tail(), [3]);
}

#[test]
fn ordered_ids_preserve_complete_typed_identity() {
    let nested = Value::from_nodes(
        vec![
            ValueNode::Function {
                name: "f".into(),
                arity: 1,
                sign: Sign::Negative,
            },
            ValueNode::Number(1),
        ],
        ValueLimits::default(),
    )
    .unwrap();
    for sign in [Sign::Positive, Sign::Negative] {
        let predicate = Predicate::with_sign("typed", 1, sign).unwrap();
        let mut catalog = Fixture::new(&predicate, Limits::default()).unwrap();
        let values = [
            Value::String("1".into()),
            Value::Number(1),
            nested.clone(),
            Value::Symbol("1".into()),
            Value::Infimum,
            Value::Supremum,
        ];
        for value in &values {
            catalog
                .insert(
                    &Atom::new(predicate.clone(), vec![value.clone()]).unwrap(),
                    Limits::default(),
                )
                .unwrap();
        }
        catalog.prepare_ordered(Limits::default()).unwrap();
        // Storage order: infimum, integer, string, symbol, constructor, supremum.
        // It is independent of printed spelling and differs from ASP term order.
        assert_eq!(ids(&catalog), [4, 1, 0, 3, 2, 5]);
        for id in [4, 1, 0, 3, 2, 5] {
            let atom = &catalog.atoms()[id];
            assert_eq!(atom.predicate(), predicate);
            assert!(
                atom.values()
                    .iter()
                    .eq(std::iter::once(TermRef::from(&values[id])))
            );
        }
    }
}

/// Two rows prepared, then two more appended and prepared: the first view
/// `[1, 0]` is the one level and the appended rows are the run `[3, 2]`.
fn prepared_twice() -> Fixture {
    let mut catalog = owner();
    for value in [4, 2] {
        catalog.insert(&atom(value, 0), Limits::default()).unwrap();
    }
    catalog.prepare_ordered(Limits::default()).unwrap();
    for value in [3, 1] {
        catalog.insert(&atom(value, 0), Limits::default()).unwrap();
    }
    catalog.prepare_ordered(Limits::default()).unwrap();
    catalog
}

#[test]
fn a_preparation_merges_the_appended_rows_into_the_view() {
    let mut catalog = owner();
    for value in [4, 2] {
        catalog.insert(&atom(value, 0), Limits::default()).unwrap();
    }
    catalog.prepare_ordered(Limits::default()).unwrap();
    assert_eq!(ids(&catalog), [1, 0]);
    for value in [3, 1] {
        catalog.insert(&atom(value, 0), Limits::default()).unwrap();
    }
    assert!(catalog.ordered().is_none());
    catalog.prepare_ordered(Limits::default()).unwrap();
    assert_eq!(ids(&catalog), [3, 1, 2, 0]);
    let runs = catalog.ordered().unwrap();
    assert_eq!(runs.levels(), [vec![1, 0]]);
    assert_eq!(runs.tail(), [3, 2]);
}

#[test]
fn a_preparation_with_nothing_appended_keeps_the_view_and_the_runs() {
    let mut catalog = prepared_twice();
    catalog
        .prepare_ordered(Limits {
            max_work: 0,
            ..Limits::default()
        })
        .unwrap();
    let runs = catalog.ordered().unwrap();
    assert_eq!(
        (runs.levels(), runs.tail()),
        (&[vec![1, 0]][..], &[3, 2][..])
    );
}

#[test]
fn the_first_preparation_is_one_run_over_nothing() {
    let mut catalog = owner();
    for value in [9, 2, 5] {
        catalog.insert(&atom(value, 0), Limits::default()).unwrap();
    }
    catalog.prepare_ordered(Limits::default()).unwrap();
    let runs = catalog.ordered().unwrap();
    assert_eq!(runs.levels(), [] as [Vec<usize>; 0]);
    assert_eq!(runs.tail(), [1, 2, 0]);
}

#[test]
fn one_append_to_a_large_extent_costs_its_own_run_not_a_copy_of_the_extent() {
    let mut catalog = owner();
    for value in 0..2048 {
        catalog
            .insert(&atom(value * 2, 0), Limits::default())
            .unwrap();
    }
    catalog.prepare_ordered(Limits::default()).unwrap();
    catalog.insert(&atom(1, 0), Limits::default()).unwrap();
    let work = catalog
        .prepare_ordered(Limits::default())
        .unwrap()
        .storage
        .construction_work;
    // The previous run becomes a level unchanged and the new row is a run of
    // one; nothing of the 2,048 older rows is compared or copied.
    assert!(work < 64, "{work}");
    assert_eq!(ids(&catalog)[..3], [0, 2048, 1]);
    let runs = catalog.ordered().unwrap();
    assert_eq!(runs.levels().len(), 1);
    assert_eq!(runs.tail(), [2048]);
}

/// Append `count` rows one at a time, preparing after each and showing
/// `each` the levels after every preparation; the charged construction
/// work of all the preparations.
fn append_one_at_a_time(count: i32, mut each: impl FnMut(&[Vec<usize>])) -> u128 {
    let mut catalog = owner();
    let mut work = 0;
    for value in 0..count {
        catalog
            .insert(&atom(value * 7 % count, value), Limits::default())
            .unwrap();
        work += catalog
            .prepare_ordered(Limits::default())
            .unwrap()
            .storage
            .construction_work;
        each(catalog.ordered().unwrap().levels());
    }
    assert_eq!(ids(&catalog).len(), usize::try_from(count).unwrap());
    work
}

#[test]
fn levels_shrink_by_more_than_half_at_every_step() {
    append_one_at_a_time(4096, |levels| {
        for pair in levels.windows(2) {
            assert!(
                pair[1].len() * 2 < pair[0].len(),
                "{:?}",
                levels.iter().map(Vec::len).collect::<Vec<_>>()
            );
        }
        assert!(levels.len() <= 13);
    });
}

#[test]
fn merging_rows_one_at_a_time_costs_n_log_n() {
    // n log n doubles to 2.18 times; n squared to 4 times.
    let (half, whole) = (
        append_one_at_a_time(2048, |_| {}),
        append_one_at_a_time(4096, |_| {}),
    );
    assert!(whole < half * 5 / 2, "{half} then {whole}");
}

proptest! {
    #[test]
    fn incremental_preparation_matches_a_rebuild(
        rows in proptest::collection::vec((-8i32..8, -8i32..8), 1..40),
        prepare in proptest::collection::vec(any::<bool>(), 40),
    ) {
        let mut incremental = owner();
        // The view at the last preparation that merged, and its runs; a
        // preparation with nothing appended keeps both.
        let mut merged_from: Vec<usize> = Vec::new();
        let mut runs: Option<(Vec<Vec<usize>>, Vec<usize>)> = None;
        for (index, (left, right)) in rows.iter().enumerate() {
            incremental.insert(&atom(*left, *right), Limits::default()).unwrap();
            if prepare[index] {
                let grew = incremental.ordered().is_none();
                incremental.prepare_ordered(Limits::default()).unwrap();
                let mut rebuilt = owner();
                for (left, right) in &rows[..=index] {
                    rebuilt.insert(&atom(*left, *right), Limits::default()).unwrap();
                }
                rebuilt.prepare_ordered(Limits::default()).unwrap();
                prop_assert_eq!(ids(&incremental), ids(&rebuilt));
                let canonical = ids(&incremental);
                let mut rank = vec![usize::MAX; canonical.len()];
                for (position, &id) in canonical.iter().enumerate() {
                    rank[id] = position;
                }
                let view = incremental.ordered().unwrap();
                let levels: Vec<Vec<usize>> = view.levels().to_vec();
                let tail = view.tail().to_vec();
                // Every run is in canonical order and the runs partition the rows.
                let mut union = Vec::new();
                for run in view.runs() {
                    prop_assert!(run.windows(2).all(|pair| rank[pair[0]] < rank[pair[1]]));
                    union.extend_from_slice(run);
                }
                union.sort_unstable();
                let mut all = canonical.clone();
                all.sort_unstable();
                prop_assert_eq!(union, all);
                prop_assert!(levels.windows(2).all(|pair| pair[1].len() * 2 < pair[0].len()));
                if grew {
                    // The rows before this preparation are exactly the levels.
                    let mut before: Vec<usize> = levels.iter().flatten().copied().collect();
                    before.sort_unstable();
                    let mut expected = merged_from.clone();
                    expected.sort_unstable();
                    prop_assert_eq!(before, expected);
                    merged_from = canonical.clone();
                    runs = Some((levels, tail));
                } else if let Some((kept_levels, kept_tail)) = &runs {
                    prop_assert_eq!(&levels, kept_levels);
                    prop_assert_eq!(&tail, kept_tail);
                }
            }
        }
    }
}

#[test]
fn the_merge_charges_its_run_slices_and_cursors_to_the_byte_ceiling() {
    // Beside the merged ids the merge holds one slice and one cursor per
    // run; all three are reserved through the work, so the peak reports
    // them and the byte ceiling bounds them.
    let mut catalog = owner();
    for value in [9, 2, 5] {
        catalog.insert(&atom(value, 0), Limits::default()).unwrap();
    }
    catalog.prepare_ordered(Limits::default()).unwrap();
    catalog.insert(&atom(7, 0), Limits::default()).unwrap();
    catalog.prepare_ordered(Limits::default()).unwrap();
    let runs = catalog.ordered().unwrap().runs().count();
    assert_eq!(runs, 2);
    let canonical = catalog.canonical(Limits::default()).unwrap();
    let scratch = canonical.storage.peak_construction_bytes - canonical.storage.retained_bytes;
    let ids = canonical.ids.len() * size_of::<usize>();
    let per_run = size_of::<&[usize]>() + size_of::<usize>();
    assert!(
        scratch >= ids + runs * per_run,
        "{scratch} < {ids} + {runs} * {per_run}"
    );
}

#[test]
fn empty_signed_predicate_requires_no_atom() {
    let predicate = Predicate::with_sign("empty", 2, Sign::Negative).unwrap();
    let catalog = Fixture::new(&predicate, Limits::default()).unwrap();
    assert!(catalog.authority.is_empty());
    let view = catalog.view();
    assert_eq!(view.predicate(), predicate);
    assert_eq!(view.row_count(), 0);
    assert_eq!(view.columns().len(), 2);
}

#[test]
fn uninterned_ingress_cannot_become_membership() {
    let mut catalog = owner();
    let ingress = atom(1, 2);
    let failure = catalog
        .rows
        .insert((&ingress).into(), Limits::default())
        .unwrap_err();
    assert_eq!(failure.error, Failure::Read(ReadError::Uninterned));
    assert!(catalog.rows.is_empty());
}

#[test]
fn independent_atom_scopes_cannot_exchange_rows() {
    let mut first = owner();
    let mut second = owner();
    first.insert(&atom(1, 2), Limits::default()).unwrap();
    second.insert(&atom(3, 4), Limits::default()).unwrap();
    let foreign = second.authority.get(0).unwrap();
    let failure = first.rows.insert(foreign, Limits::default()).unwrap_err();
    assert_eq!(failure.error, Failure::Read(ReadError::ForeignCatalog));
    assert_eq!(first.atoms(), [atom(1, 2)]);
    assert!(matches!(
        first.rows.view(second.authority.read()),
        Err(Failure::Read(ReadError::ForeignCatalog))
    ));
}

#[test]
fn predicate_declaration_requires_a_covering_prefix() {
    let mut authority = AtomRegistry::default();
    let (committed, mut appender) = authority.split();
    let predicate = Predicate::with_sign("later", 0, Sign::Negative).unwrap();
    let declared = appender
        .declare_predicate_with(&predicate, atom_limits(), || Ok::<_, ()>(()))
        .unwrap();
    let Err(failure) = Catalog::new(committed.read(), declared, Limits::default()) else {
        panic!("the earlier prefix does not contain the declared predicate");
    };
    assert_eq!(failure.error, Failure::Read(ReadError::OutsidePrefix));
}

#[test]
fn appended_membership_requires_a_covering_prefix() {
    let mut authority = AtomRegistry::default();
    let predicate = Predicate::new("pair", 2).unwrap();
    let declared = authority
        .declare_predicate_with(&predicate, atom_limits(), || Ok::<_, ()>(()))
        .unwrap();
    authority
        .commit_with(atom_limits(), || Ok::<_, ()>(()))
        .unwrap();
    let (committed, mut appender) = authority.split();
    let mut rows = Catalog::new(committed.read(), declared, Limits::default()).unwrap();
    let ingress = atom(1, 2);
    let row = appender
        .entry_atom_with(&ingress, atom_limits(), || Ok::<_, ()>(()))
        .unwrap()
        .insert_ref_with(atom_limits(), || Ok::<_, ()>(()))
        .unwrap();
    rows.insert(row, Limits::default()).unwrap();
    assert!(matches!(
        rows.view(committed.read()),
        Err(Failure::Read(ReadError::OutsidePrefix))
    ));
    let Err(failure) = rows.prepare_ordered(committed.read(), Limits::default()) else {
        panic!("the earlier prefix does not cover the appended row");
    };
    assert_eq!(failure.error, Failure::Read(ReadError::OutsidePrefix));
    assert!(rows.ordered().is_none());
    assert_eq!(rows.view(appender.read()).unwrap().row_count(), 1);
}

#[test]
fn existing_identity_can_be_new_relation_truth() {
    let mut catalog = owner();
    catalog.insert(&atom(1, 2), Limits::default()).unwrap();
    catalog.clear(Limits::default()).unwrap();
    let existing = catalog.authority.get(0).unwrap();
    let insertion = catalog.rows.insert(existing, Limits::default()).unwrap();
    assert!(insertion.inserted);
    assert_eq!(insertion.row, 0);
    assert_eq!(catalog.authority.len(), 1);
    assert_eq!(catalog.atoms(), [atom(1, 2)]);
}

#[test]
fn canonical_insertion_does_not_recheck_predicate() {
    let mut catalog = owner();
    catalog.insert(&atom(4, 7), Limits::default()).unwrap();
    let canonical = catalog.authority.get(0).unwrap();
    let lookup = catalog
        .rows
        .lookup(catalog.authority.read(), canonical, Limits::default())
        .unwrap();
    let occupied = catalog.rows.insert(canonical, Limits::default()).unwrap();
    assert_eq!(lookup.row, Some(occupied.row));
    assert!(!occupied.inserted);
    // Both paths admit the operation, bind the rows, and probe the same row hash.
    // Only public lookup must compare the query's canonical predicate after
    // binding; insertion already established it through Membership::member.
    assert_eq!(
        lookup.storage.construction_work,
        occupied.storage.construction_work + 1
    );
}

#[test]
fn occupied_insertion_refuses_each_work_cutoff() {
    let mut catalog = owner();
    catalog.insert(&atom(4, 7), Limits::default()).unwrap();
    let canonical = catalog.authority.get(0).unwrap();
    let receipt = catalog.rows.insert(canonical, Limits::default()).unwrap();
    let required = u64::try_from(receipt.storage.construction_work).unwrap();
    let bytes = catalog.rows.retained_bytes();
    for maximum in 0..required {
        let failure = catalog
            .rows
            .insert(
                canonical,
                Limits {
                    max_work: maximum,
                    max_bytes: bytes,
                    ..Limits::default()
                },
            )
            .unwrap_err();
        assert_eq!(failure.work, u128::from(maximum));
        assert_eq!(
            failure.error,
            Failure::Limit {
                resource: Resource::Work,
                observed: u128::from(maximum) + 1,
                limit: u128::from(maximum),
            }
        );
        assert_eq!(failure.retained_bytes, bytes);
        assert_eq!(failure.peak_construction_bytes, bytes);
        assert_eq!(catalog.rows.len(), 1);
    }
    assert_eq!(
        catalog
            .rows
            .insert(
                canonical,
                Limits {
                    max_work: required,
                    max_bytes: bytes,
                    ..Limits::default()
                },
            )
            .unwrap(),
        receipt
    );
}

#[test]
fn public_lookup_rejects_a_foreign_reader() {
    let mut catalog = owner();
    catalog.insert(&atom(1, 2), Limits::default()).unwrap();
    let mut foreign = owner();
    foreign.insert(&atom(1, 2), Limits::default()).unwrap();
    let failure = catalog
        .rows
        .lookup(
            foreign.authority.read(),
            catalog.authority.get(0).unwrap(),
            Limits::default(),
        )
        .unwrap_err();
    assert_eq!(failure.error, Failure::Read(ReadError::ForeignCatalog));
}

#[test]
fn public_lookup_accepts_a_foreign_equal_atom() {
    let mut catalog = owner();
    catalog.insert(&atom(1, 2), Limits::default()).unwrap();
    let mut foreign = owner();
    foreign.insert(&atom(1, 2), Limits::default()).unwrap();
    assert_eq!(
        catalog
            .lookup(foreign.authority.get(0).unwrap(), Limits::default())
            .unwrap()
            .row,
        Some(0)
    );
}

#[test]
fn public_lookup_refuses_an_opposite_sign() {
    let predicate = Predicate::new("p", 0).unwrap();
    let mut catalog = Fixture::new(&predicate, Limits::default()).unwrap();
    catalog
        .insert(&Atom::new(predicate, vec![]).unwrap(), Limits::default())
        .unwrap();
    let negative = Atom::new(
        Predicate::with_sign("p", 0, Sign::Negative).unwrap(),
        vec![],
    )
    .unwrap();
    assert_eq!(
        catalog
            .lookup(&negative, Limits::default())
            .unwrap_err()
            .error,
        Failure::Predicate
    );
}

#[test]
fn public_lookup_requires_the_membership_prefix() {
    let mut catalog = owner();
    catalog.insert(&atom(1, 2), Limits::default()).unwrap();
    catalog
        .authority
        .commit_with(atom_limits(), || Ok::<_, ()>(()))
        .unwrap();
    let (committed, mut append) = catalog.authority.split();
    let original = committed.get(0).unwrap();
    let later = atom(3, 4);
    let canonical = append
        .entry_atom_with(&later, atom_limits(), || Ok::<_, ()>(()))
        .unwrap()
        .insert_ref_with(atom_limits(), || Ok::<_, ()>(()))
        .unwrap();
    catalog.rows.insert(canonical, Limits::default()).unwrap();
    // The query itself is in the old prefix. The reader must also cover all
    // retained relation members before any search, even for an existing hit.
    let failure = catalog
        .rows
        .lookup(committed.read(), original, Limits::default())
        .unwrap_err();
    assert_eq!(failure.error, Failure::Read(ReadError::OutsidePrefix));
}

/// Work charged to insert one wide row per value, in the given order.
fn row_work(values: impl Iterator<Item = i32>) -> u128 {
    let predicate = Predicate::new("w", 6).unwrap();
    let limits = Limits {
        max_rows: 1 << 16,
        max_columns: 6,
        max_values: 1 << 16,
        max_bytes: 1 << 30,
        max_work: u64::MAX,
    };
    let mut fixture = Fixture::new(&predicate, limits).unwrap();
    let mut work = 0;
    for value in values {
        // Leading columns shared, as a rule's derived heads share them: every
        // typed comparison reads each column.
        let wide = Atom::new(
            predicate.clone(),
            vec![
                Value::Number(1),
                Value::Number(2),
                Value::Number(3),
                Value::Number(4),
                Value::Number(value / 64),
                Value::Number(value % 64),
            ],
        )
        .unwrap();
        work += fixture
            .insert(&wide, limits)
            .unwrap()
            .storage
            .construction_work;
    }
    work
}

#[test]
fn row_work_does_not_depend_on_insertion_order() {
    const COUNT: i32 = 1 << 12;
    let ascending = row_work(0..COUNT);
    let scrambled = row_work((0..COUNT).map(|index| index.wrapping_mul(7919) % COUNT));
    // No row is placed by comparison; only shared hash chains differ.
    assert!(
        ascending.abs_diff(scrambled) * 1000 <= ascending,
        "ascending {ascending}, scrambled {scrambled}"
    );
}

#[test]
fn a_closed_catalog_reads_rows_as_its_writer_did() {
    let tuples = [atom(5, 6), atom(1, 2), atom(3, 4)];
    let mut catalog = owner();
    for tuple in &tuples {
        catalog.insert(tuple, Limits::default()).unwrap();
    }
    let Fixture { authority, rows } = catalog;
    let closed = authority
        .into_closed_with(atom_limits(), || Ok::<_, ()>(()))
        .unwrap();
    let read: Vec<AtomRef<'_>> = rows.atoms(closed.read()).unwrap().iter().collect();
    let expected: Vec<AtomRef<'_>> = tuples.iter().map(AtomRef::from).collect();
    assert_eq!(read, expected);
}

#[test]
fn a_closed_catalog_refuses_another_writers_rows() {
    let mut catalog = owner();
    catalog.insert(&atom(1, 2), Limits::default()).unwrap();
    let mut other = owner();
    other.insert(&atom(1, 2), Limits::default()).unwrap();
    let closed = other
        .authority
        .into_closed_with(atom_limits(), || Ok::<_, ()>(()))
        .unwrap();
    assert!(matches!(
        catalog.rows.atoms(closed.read()),
        Err(Failure::Read(ReadError::ForeignCatalog))
    ));
}

/// Work charged to insert `count` rows whose first column ascends and whose
/// second column is a new value in scrambled order.
fn new_value_work(count: i32) -> u128 {
    let predicate = Predicate::new("v", 2).unwrap();
    let limits = Limits {
        max_rows: 1 << 18,
        max_columns: 2,
        max_values: 1 << 19,
        max_bytes: 1 << 30,
        max_work: u64::MAX,
    };
    let mut fixture = Fixture::new(&predicate, limits).unwrap();
    let mut work = 0;
    for index in 0..count {
        let scrambled = index.wrapping_mul(7919) % count;
        let row = Atom::new(
            predicate.clone(),
            vec![Value::Number(index), Value::Number(count + scrambled)],
        )
        .unwrap();
        work += fixture
            .insert(&row, limits)
            .unwrap()
            .storage
            .construction_work;
    }
    work
}

#[test]
fn new_values_take_no_ordered_search() {
    // The canonical inverse decides a new value; no value-order search or
    // rebalancing is charged, so the work per row does not grow with the
    // catalog (it did by ~log2 n with the per-insert value tree).
    let small = new_value_work(1 << 12);
    let large = new_value_work(1 << 14);
    assert!(
        large * 100 <= small * 4 * 105,
        "small {small}, large {large}"
    );
}

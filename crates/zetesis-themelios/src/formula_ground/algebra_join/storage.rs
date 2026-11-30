//! Source-owned hook storage. Payload leases move with cache loans; headers
//! embedded in another named owner are counted by that owner exactly once.

use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::Hash;
use std::ops::{Deref, DerefMut};

use crate::formula_support::{Computation, Context, Counters, StorageLease, reserve};
use crate::{FormulaFailure, FormulaLimits, ProgramSite};
use zetesis_core::catalog::{AssignmentError, AssignmentFailure, Error};

pub(super) struct Resources<'a, 'b, 'source> {
    pub(super) computation: &'a Computation<'b, 'source>,
    pub(super) limits: &'a FormulaLimits,
    pub(super) counters: RefCell<&'a mut Counters>,
    pub(super) location: ProgramSite,
}

impl<'a, 'b, 'source> Resources<'a, 'b, 'source> {
    pub(super) fn new(
        computation: &'a Computation<'b, 'source>,
        limits: &'a FormulaLimits,
        counters: &'a mut Counters,
        location: ProgramSite,
    ) -> Self {
        Self {
            computation,
            limits,
            counters: RefCell::new(counters),
            location,
        }
    }

    pub(super) fn charge(&self, amount: u64) -> Result<(), FormulaFailure> {
        super::charge(
            &mut self.counters.borrow_mut(),
            self.limits,
            self.location,
            amount,
        )
    }

    /// Existing atomic range admission for an indivisible initialization.
    /// Refusal contributes no prefix receipt for effects that did not occur.
    pub(super) fn group(&self, amount: u128) -> Result<(), FormulaFailure> {
        self.counters
            .borrow_mut()
            .charge_work(amount, self.limits, self.location)
    }

    pub(super) fn header(&self, bytes: usize) -> Result<StorageLease, FormulaFailure> {
        let mut lease = self.computation.lease();
        let maximum = self
            .computation
            .allowance(&lease, self.limits, self.location)?;
        self.check(&lease, bytes as u128, maximum)?;
        lease.observe(bytes, self.location)?;
        self.computation.storage_observed(
            &lease,
            0,
            bytes,
            self.limits,
            &self.counters.borrow(),
            self.location,
        )?;
        Ok(lease)
    }

    fn check(
        &self,
        lease: &StorageLease,
        required: u128,
        maximum: usize,
    ) -> Result<(), FormulaFailure> {
        let result = if required <= maximum as u128 {
            Ok(())
        } else {
            Err(AssignmentFailure::Assignment(AssignmentError::Storage(
                Error::Storage {
                    required,
                    limit: maximum,
                },
            )))
        };
        self.computation
            .storage_result(result, lease, self.limits, self.location)
    }

    pub(super) fn reserve<T>(
        &self,
        values: &mut Vec<T>,
        additional: usize,
        lease: &mut StorageLease,
        other: usize,
    ) -> Result<(), FormulaFailure> {
        reserve(
            values,
            additional,
            lease,
            other,
            Context::new(
                self.computation,
                self.limits,
                &mut self.counters.borrow_mut(),
                self.location,
            ),
        )
    }
}

/// One vector's capacity receipt; a standalone vector also owns its header.
/// Default creates an empty field whose header belongs to its enclosing owner.
#[derive(Debug)]
pub(crate) struct Vector<T> {
    pub(super) values: Vec<T>,
    lease: Option<StorageLease>,
    header: usize,
}

impl<T> Default for Vector<T> {
    fn default() -> Self {
        Self {
            values: Vec::new(),
            lease: None,
            header: 0,
        }
    }
}

impl<T> Vector<T> {
    pub(super) fn new(resources: &Resources<'_, '_, '_>) -> Result<Self, FormulaFailure> {
        Ok(Self {
            values: Vec::new(),
            lease: Some(resources.header(size_of::<Self>())?),
            header: size_of::<Self>(),
        })
    }

    pub(super) fn reserve(
        &mut self,
        additional: usize,
        resources: &Resources<'_, '_, '_>,
    ) -> Result<(), FormulaFailure> {
        if self.lease.is_none() {
            self.lease = Some(resources.header(self.header)?);
        }
        resources.reserve(
            &mut self.values,
            additional,
            self.lease.as_mut().expect("initialized"),
            self.header,
        )
    }

    pub(super) fn push(
        &mut self,
        value: T,
        resources: &Resources<'_, '_, '_>,
    ) -> Result<(), FormulaFailure> {
        self.reserve(1, resources)?;
        resources.charge(1)?;
        self.values.push(value);
        Ok(())
    }

    pub(super) fn resize(
        &mut self,
        len: usize,
        value: T,
        resources: &Resources<'_, '_, '_>,
    ) -> Result<(), FormulaFailure>
    where
        T: Copy,
    {
        let additional = len.saturating_sub(self.len());
        self.reserve(additional, resources)?;
        // Match the source Buffer initialization tariff: added cells plus one
        // resize visit, admitted atomically before the indivisible resize.
        resources.group(additional as u128 + 1)?;
        self.values.resize(len, value);
        Ok(())
    }

    pub(super) fn copy_from_slice(
        &mut self,
        values: &[T],
        resources: &Resources<'_, '_, '_>,
    ) -> Result<(), FormulaFailure>
    where
        T: Copy,
    {
        self.reserve(values.len(), resources)?;
        for &value in values {
            resources.charge(1)?;
            self.values.push(value);
        }
        Ok(())
    }

    /// Move a standalone scratch vector into an enclosing named owner. The
    /// payload receipt follows the allocation; that owner's header counts us.
    pub(super) fn embedded(mut self, location: ProgramSite) -> Result<Self, FormulaFailure> {
        if let Some(lease) = &mut self.lease {
            lease.observe(lease.bytes() - self.header, location)?;
        }
        self.header = 0;
        Ok(self)
    }
}

impl<T> Deref for Vector<T> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        &self.values
    }
}
impl<T> DerefMut for Vector<T> {
    fn deref_mut(&mut self) -> &mut [T] {
        &mut self.values
    }
}

/// Addressable entry capacity, following catalog/storage/index.rs. Hash-table
/// control bytes, allocator metadata and RSS are not claimed by this receipt.
#[derive(Debug)]
pub(super) struct Map<K, V> {
    pub(super) values: HashMap<K, V>,
    lease: Option<StorageLease>,
    header: usize,
}
impl<K, V> Default for Map<K, V> {
    fn default() -> Self {
        Self {
            values: HashMap::new(),
            lease: None,
            header: 0,
        }
    }
}
impl<K: Eq + Hash, V> Map<K, V> {
    pub(super) fn new(resources: &Resources<'_, '_, '_>) -> Result<Self, FormulaFailure> {
        Ok(Self {
            values: HashMap::new(),
            lease: Some(resources.header(size_of::<Self>())?),
            header: size_of::<Self>(),
        })
    }

    fn reserve(&mut self, resources: &Resources<'_, '_, '_>) -> Result<(), FormulaFailure> {
        if self.lease.is_none() {
            self.lease = Some(resources.header(self.header)?);
        }
        let lease = self.lease.as_mut().expect("initialized");
        // Authentication/current live allowance occurs even if spare room is
        // available, so a map cannot attach to another source workspace.
        let maximum =
            resources
                .computation
                .allowance(lease, resources.limits, resources.location)?;
        if self.values.len() < self.values.capacity() {
            return Ok(());
        }
        let previous = lease.bytes();
        let count = self.values.len().checked_add(1).ok_or_else(|| {
            crate::formula_binding::assignment(
                AssignmentError::Storage(Error::Overflow),
                resources.location,
            )
        })?;
        let required = previous as u128 + count as u128 * size_of::<(K, V)>() as u128;
        resources.check(lease, required, maximum)?;
        // The existing catalog map tariff pays relocation of current entries
        // and the reservation before asking the allocator for capacity.
        resources.charge(u64::try_from(self.values.len()).unwrap_or(u64::MAX))?;
        resources.charge(1)?;
        let result = self.values.try_reserve(1).map_err(|_| {
            AssignmentFailure::Assignment(AssignmentError::Storage(Error::Allocation))
        });
        let actual = self
            .values
            .capacity()
            .checked_mul(size_of::<(K, V)>())
            .and_then(|bytes| bytes.checked_add(self.header))
            .ok_or_else(|| {
                crate::formula_binding::assignment(
                    AssignmentError::Storage(Error::Overflow),
                    resources.location,
                )
            })?;
        lease.observe(actual, resources.location)?;
        let observed = resources.computation.storage_observed(
            lease,
            previous,
            self.header,
            resources.limits,
            &resources.counters.borrow(),
            resources.location,
        );
        resources.computation.storage_result(
            result,
            lease,
            resources.limits,
            resources.location,
        )?;
        observed
    }

    pub(super) fn insert(
        &mut self,
        key: K,
        value: V,
        resources: &Resources<'_, '_, '_>,
    ) -> Result<Option<V>, FormulaFailure> {
        resources.charge(1)?;
        if !self.values.contains_key(&key) {
            self.reserve(resources)?;
        }
        Ok(self.values.insert(key, value))
    }
}

/// Source-created column copies. The outer vector includes each Vec header;
/// this lease additionally holds the capacities of all initialized columns.
#[derive(Debug, Default)]
pub(super) struct Columns {
    pub(super) values: Vec<Vec<i32>>,
    lease: Option<StorageLease>,
    header: usize,
}
impl Columns {
    pub(super) fn new(resources: &Resources<'_, '_, '_>) -> Result<Self, FormulaFailure> {
        Ok(Self {
            values: Vec::new(),
            lease: Some(resources.header(size_of::<Self>())?),
            header: size_of::<Self>(),
        })
    }
    fn ensure(&mut self, resources: &Resources<'_, '_, '_>) -> Result<(), FormulaFailure> {
        if self.lease.is_none() {
            self.lease = Some(resources.header(self.header)?);
        }
        Ok(())
    }
    pub(super) fn push_empty(
        &mut self,
        resources: &Resources<'_, '_, '_>,
    ) -> Result<(), FormulaFailure> {
        self.ensure(resources)?;
        let lease = self.lease.as_mut().expect("initialized");
        let other = lease.bytes() - self.values.capacity() * size_of::<Vec<i32>>();
        resources.reserve(&mut self.values, 1, lease, other)?;
        resources.charge(1)?;
        self.values.push(Vec::new());
        Ok(())
    }
    pub(super) fn reserve_column(
        &mut self,
        index: usize,
        additional: usize,
        resources: &Resources<'_, '_, '_>,
    ) -> Result<(), FormulaFailure> {
        self.ensure(resources)?;
        let lease = self.lease.as_mut().expect("initialized");
        let column = &mut self.values[index];
        let other = lease.bytes() - column.capacity() * size_of::<i32>();
        resources.reserve(column, additional, lease, other)
    }
    pub(super) fn push_cell(
        &mut self,
        index: usize,
        value: i32,
        resources: &Resources<'_, '_, '_>,
    ) -> Result<(), FormulaFailure> {
        self.reserve_column(index, 1, resources)?;
        resources.charge(1)?;
        self.values[index].push(value);
        Ok(())
    }
    pub(super) fn copy_column(
        &mut self,
        values: &[i32],
        resources: &Resources<'_, '_, '_>,
    ) -> Result<(), FormulaFailure> {
        self.push_empty(resources)?;
        let index = self.values.len() - 1;
        self.reserve_column(index, values.len(), resources)?;
        for &value in values {
            resources.charge(1)?;
            self.values[index].push(value);
        }
        Ok(())
    }
    pub(super) fn push_vector(
        &mut self,
        mut row: Vector<i32>,
        resources: &Resources<'_, '_, '_>,
    ) -> Result<(), FormulaFailure> {
        self.ensure(resources)?;
        let lease = self.lease.as_mut().expect("initialized");
        let other = lease.bytes() - self.values.capacity() * size_of::<Vec<i32>>();
        resources.reserve(&mut self.values, 1, lease, other)?;
        resources.charge(1)?;
        let mut payload = row.lease.take().expect("standalone row owns its capacity");
        payload.observe(payload.bytes() - row.header, resources.location)?;
        payload.transfer_to(lease, resources.location)?;
        self.values.push(std::mem::take(&mut row.values));
        Ok(())
    }

    pub(super) fn truncate(
        &mut self,
        len: usize,
        resources: &Resources<'_, '_, '_>,
    ) -> Result<(), FormulaFailure> {
        self.values.truncate(len);
        let bytes = self.header
            + self.values.capacity() * size_of::<Vec<i32>>()
            + self
                .values
                .iter()
                .map(|column| column.capacity() * size_of::<i32>())
                .sum::<usize>();
        if let Some(lease) = &mut self.lease {
            lease.observe(bytes, resources.location)?;
        }
        Ok(())
    }

    /// The algebra constructor adopts these exact vectors without allocation.
    /// The receipt follows their payload through the returned binding owner.
    pub(super) fn bindings(
        mut self,
        resources: &Resources<'_, '_, '_>,
    ) -> Result<Option<OwnedBindings>, FormulaFailure> {
        let len = self.values.first().map_or(0, Vec::len);
        for column in &self.values {
            resources.charge(1)?;
            if column.len() != len {
                return Ok(None);
            }
        }
        self.ensure(resources)?;
        let mut lease = self.lease.take().expect("initialized");
        let bytes = lease.bytes() - self.header + size_of::<OwnedBindings>();
        let maximum =
            resources
                .computation
                .allowance(&lease, resources.limits, resources.location)?;
        resources.check(&lease, bytes as u128, maximum)?;
        lease.observe(bytes, resources.location)?;
        resources.computation.storage_peak(
            &lease,
            bytes as u128,
            resources.limits,
            &resources.counters.borrow(),
            resources.location,
        )?;
        let bindings = zetesis_algebra::Bindings::from_columns(std::mem::take(&mut self.values))
            .expect("equal column lengths checked before transfer");
        Ok(Some(OwnedBindings {
            bindings,
            _lease: lease,
        }))
    }
}
impl Deref for Columns {
    type Target = [Vec<i32>];
    fn deref(&self) -> &[Vec<i32>] {
        &self.values
    }
}

/// Source-created binding columns retain the same sole payload receipt after
/// the allocation-free algebra constructor adopts their vectors.
#[derive(Debug)]
pub(crate) struct OwnedBindings {
    bindings: zetesis_algebra::Bindings,
    _lease: StorageLease,
}
impl Deref for OwnedBindings {
    type Target = zetesis_algebra::Bindings;
    fn deref(&self) -> &Self::Target {
        &self.bindings
    }
}

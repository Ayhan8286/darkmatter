//! Test-only bounded slot-arena and atomic-copy prototype for v0.3 research.
//!
//! This deliberately remains outside the compiler, IR, verifier, and interpreter.
//! It explores bounded storage, checked ranges, snapshot copy, and fuel preflight.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Range {
    start: usize,
    len: usize,
}

impl Range {
    fn end(self) -> Option<usize> {
        self.start.checked_add(self.len)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cell {
    Zero,
    I64(i64),
    Bool(bool),
    Tag(u32),
}

#[derive(Debug, Clone, Copy)]
struct Limits {
    max_live_slots: usize,
    max_value_slots: usize,
    max_copy_temporary_slots: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum ArenaError {
    ArithmeticOverflow,
    ValueLimit {
        requested: usize,
        limit: usize,
    },
    StorageLimit {
        requested_total: usize,
        limit: usize,
    },
    TemporaryLimit {
        requested: usize,
        limit: usize,
    },
    AllocationFailed,
    InvalidRange,
    FuelExhausted {
        required: u64,
        remaining: u64,
    },
}

#[derive(Debug)]
struct Arena {
    cells: Vec<Cell>,
    limits: Limits,
}

impl Arena {
    fn new(limits: Limits) -> Self {
        Self {
            cells: Vec::new(),
            limits,
        }
    }

    fn live_slots(&self) -> usize {
        self.cells.len()
    }

    fn allocate(&mut self, slots: usize) -> Result<Range, ArenaError> {
        if slots > self.limits.max_value_slots {
            return Err(ArenaError::ValueLimit {
                requested: slots,
                limit: self.limits.max_value_slots,
            });
        }

        let end = self
            .cells
            .len()
            .checked_add(slots)
            .ok_or(ArenaError::ArithmeticOverflow)?;
        if end > self.limits.max_live_slots {
            return Err(ArenaError::StorageLimit {
                requested_total: end,
                limit: self.limits.max_live_slots,
            });
        }

        self.cells
            .try_reserve_exact(slots)
            .map_err(|_| ArenaError::AllocationFailed)?;
        let range = Range {
            start: self.cells.len(),
            len: slots,
        };
        self.cells.resize(end, Cell::Zero);
        Ok(range)
    }

    fn validate(&self, range: Range) -> Result<std::ops::Range<usize>, ArenaError> {
        let end = range.end().ok_or(ArenaError::ArithmeticOverflow)?;
        if end > self.cells.len() {
            return Err(ArenaError::InvalidRange);
        }
        Ok(range.start..end)
    }

    fn write(&mut self, range: Range, offset: usize, value: Cell) -> Result<(), ArenaError> {
        let indices = self.validate(range)?;
        if offset >= indices.len() {
            return Err(ArenaError::InvalidRange);
        }
        self.cells[indices.start + offset] = value;
        Ok(())
    }

    fn read(&self, range: Range, offset: usize) -> Result<Cell, ArenaError> {
        let indices = self.validate(range)?;
        if offset >= indices.len() {
            return Err(ArenaError::InvalidRange);
        }
        Ok(self.cells[indices.start + offset])
    }

    // Copy is snapshot-based: source is staged before destination changes.
    // Fuel and temporary allocation are checked before the commit point.
    fn copy_atomic(
        &mut self,
        source: Range,
        destination: Range,
        fuel_remaining: &mut u64,
        base_cost: u64,
    ) -> Result<(), ArenaError> {
        let source_indices = self.validate(source)?;
        let destination_indices = self.validate(destination)?;
        if source.len != destination.len {
            return Err(ArenaError::InvalidRange);
        }

        let slot_cost = u64::try_from(source.len).map_err(|_| ArenaError::ArithmeticOverflow)?;
        let required = base_cost
            .checked_add(slot_cost)
            .ok_or(ArenaError::ArithmeticOverflow)?;
        if *fuel_remaining < required {
            return Err(ArenaError::FuelExhausted {
                required,
                remaining: *fuel_remaining,
            });
        }

        if source.len > self.limits.max_copy_temporary_slots {
            return Err(ArenaError::TemporaryLimit {
                requested: source.len,
                limit: self.limits.max_copy_temporary_slots,
            });
        }
        let mut snapshot = Vec::new();
        snapshot
            .try_reserve_exact(source.len)
            .map_err(|_| ArenaError::AllocationFailed)?;
        snapshot.extend_from_slice(&self.cells[source_indices]);

        // Commit point: all validation, allocation, and fuel checks succeeded.
        self.cells[destination_indices].copy_from_slice(&snapshot);
        *fuel_remaining -= required;
        Ok(())
    }

    fn write_atomic(
        &mut self,
        range: Range,
        offset: usize,
        value: Cell,
        fuel_remaining: &mut u64,
        cost: u64,
    ) -> Result<(), ArenaError> {
        let indices = self.validate(range)?;
        if offset >= indices.len() {
            return Err(ArenaError::InvalidRange);
        }
        if *fuel_remaining < cost {
            return Err(ArenaError::FuelExhausted {
                required: cost,
                remaining: *fuel_remaining,
            });
        }

        // Commit point: no fallible work remains.
        self.cells[indices.start + offset] = value;
        *fuel_remaining -= cost;
        Ok(())
    }
}

fn test_arena() -> Arena {
    Arena::new(Limits {
        max_live_slots: 32,
        max_value_slots: 16,
        max_copy_temporary_slots: 8,
    })
}

#[test]
fn allocates_with_exact_value_and_total_storage_limits() {
    let mut arena = test_arena();
    let first = arena.allocate(16).unwrap();
    let second = arena.allocate(16).unwrap();
    assert_eq!(first, Range { start: 0, len: 16 });
    assert_eq!(second, Range { start: 16, len: 16 });
    assert_eq!(arena.live_slots(), 32);
    assert_eq!(
        arena.allocate(1),
        Err(ArenaError::StorageLimit {
            requested_total: 33,
            limit: 32,
        })
    );
    assert_eq!(
        arena.allocate(17),
        Err(ArenaError::ValueLimit {
            requested: 17,
            limit: 16,
        })
    );
}

#[test]
fn allocation_failure_does_not_change_live_storage() {
    let mut arena = test_arena();
    arena.allocate(16).unwrap();
    arena.allocate(16).unwrap();
    let before = arena.live_slots();
    assert!(matches!(
        arena.allocate(1),
        Err(ArenaError::StorageLimit { .. })
    ));
    assert_eq!(arena.live_slots(), before);
}

#[test]
fn copy_is_deep_snapshot_and_charges_base_plus_slots() {
    let mut arena = test_arena();
    let source = arena.allocate(3).unwrap();
    let destination = arena.allocate(3).unwrap();
    arena.write(source, 0, Cell::I64(7)).unwrap();
    arena.write(source, 1, Cell::Bool(true)).unwrap();
    arena.write(source, 2, Cell::Tag(4)).unwrap();

    let mut fuel = 20;
    arena
        .copy_atomic(source, destination, &mut fuel, 2)
        .unwrap();
    assert_eq!(fuel, 15);
    for offset in 0..3 {
        assert_eq!(arena.read(source, offset), arena.read(destination, offset));
    }

    arena.write(source, 0, Cell::I64(99)).unwrap();
    assert_eq!(arena.read(destination, 0), Ok(Cell::I64(7)));
}

#[test]
fn overlapping_copy_uses_snapshot_semantics() {
    let mut arena = test_arena();
    let whole = arena.allocate(5).unwrap();
    for (index, value) in [1, 2, 3, 4, 5].into_iter().enumerate() {
        arena.write(whole, index, Cell::I64(value)).unwrap();
    }

    let source = Range { start: 0, len: 4 };
    let destination = Range { start: 1, len: 4 };
    let mut fuel = 100;
    arena
        .copy_atomic(source, destination, &mut fuel, 1)
        .unwrap();

    let actual: Vec<Cell> = (0..5).map(|i| arena.read(whole, i).unwrap()).collect();
    assert_eq!(
        actual,
        vec![
            Cell::I64(1),
            Cell::I64(1),
            Cell::I64(2),
            Cell::I64(3),
            Cell::I64(4)
        ]
    );
}

#[test]
fn fuel_exhaustion_leaves_destination_and_fuel_unchanged() {
    let mut arena = test_arena();
    let source = arena.allocate(2).unwrap();
    let destination = arena.allocate(2).unwrap();
    arena.write(source, 0, Cell::I64(10)).unwrap();
    arena.write(source, 1, Cell::I64(20)).unwrap();
    arena.write(destination, 0, Cell::I64(-1)).unwrap();
    arena.write(destination, 1, Cell::I64(-2)).unwrap();

    let before = [arena.read(destination, 0), arena.read(destination, 1)];
    let mut fuel = 2;
    assert_eq!(
        arena.copy_atomic(source, destination, &mut fuel, 1),
        Err(ArenaError::FuelExhausted {
            required: 3,
            remaining: 2,
        })
    );
    assert_eq!(
        [arena.read(destination, 0), arena.read(destination, 1)],
        before
    );
    assert_eq!(fuel, 2);
}

#[test]
fn failed_write_is_atomic_for_value_and_fuel() {
    let mut arena = test_arena();
    let value = arena.allocate(1).unwrap();
    arena.write(value, 0, Cell::I64(5)).unwrap();
    let mut fuel = 0;
    assert_eq!(
        arena.write_atomic(value, 0, Cell::I64(6), &mut fuel, 1),
        Err(ArenaError::FuelExhausted {
            required: 1,
            remaining: 0,
        })
    );
    assert_eq!(arena.read(value, 0), Ok(Cell::I64(5)));
    assert_eq!(fuel, 0);
}

#[test]
fn rejects_invalid_and_overflowing_ranges_without_mutation() {
    let mut arena = test_arena();
    let value = arena.allocate(2).unwrap();
    let before = arena.live_slots();
    assert_eq!(
        arena.read(
            Range {
                start: usize::MAX,
                len: 2,
            },
            0
        ),
        Err(ArenaError::ArithmeticOverflow)
    );
    assert_eq!(
        arena.write(value, 2, Cell::I64(8)),
        Err(ArenaError::InvalidRange)
    );
    assert_eq!(arena.live_slots(), before);
}

#[test]
fn zero_length_values_are_valid_and_copy_for_zero_slot_cost() {
    let mut arena = test_arena();
    let empty_a = arena.allocate(0).unwrap();
    let empty_b = arena.allocate(0).unwrap();
    let mut fuel = 5;
    arena.copy_atomic(empty_a, empty_b, &mut fuel, 1).unwrap();
    assert_eq!(fuel, 4);
    assert_eq!(arena.live_slots(), 0);
}

#[test]
fn temporary_budget_is_checked_before_destination_or_fuel_changes() {
    let mut arena = test_arena();
    let source = arena.allocate(9).unwrap();
    let destination = arena.allocate(9).unwrap();
    arena.write(destination, 0, Cell::I64(123)).unwrap();
    let mut fuel = 100;
    assert_eq!(
        arena.copy_atomic(source, destination, &mut fuel, 1),
        Err(ArenaError::TemporaryLimit {
            requested: 9,
            limit: 8,
        })
    );
    assert_eq!(arena.read(destination, 0), Ok(Cell::I64(123)));
    assert_eq!(fuel, 100);
}

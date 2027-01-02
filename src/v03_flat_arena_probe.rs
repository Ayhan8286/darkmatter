//! Test-only single-arena execution-storage prototype for v0.3 research.
//!
//! This is not connected to the compiler, IR, verifier, CLI, or interpreter.
//! It tests LIFO frame/temporary lifetimes in one contiguous logical-cell arena.

use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};

use crate::v03_growth_probe::{CapacitySnapshot, GrowthClass, GrowthLedger};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Limits {
    max_frames: usize,
    max_slots_per_frame: usize,
    max_frame_slots: usize,
    max_temporary_slots: usize,
    max_temporary_scopes: usize,
    max_total_slots: usize,
    max_tasks: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cell {
    Empty,
    I64(i64),
    Bool(bool),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Frame {
    function_id: u32,
    program_counter: u32,
    base: usize,
    local_slots: usize,
    temporary_depth_at_entry: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct TemporaryScope {
    base: usize,
    slots: usize,
    frame_depth: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct TempRange {
    base: usize,
    slots: usize,
    scope_index: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Footprint {
    arena_capacity_bytes: usize,
    frame_metadata_capacity_bytes: usize,
    scope_metadata_capacity_bytes: usize,
    task_capacity_bytes: usize,
    total_vector_payload_capacity_bytes: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Error {
    FrameLimit,
    FrameSlotLimit { requested: usize, limit: usize },
    TotalFrameSlotLimit { requested: usize, limit: usize },
    TemporaryLimit { requested: usize, limit: usize },
    TemporaryScopeLimit,
    TotalSlotLimit { requested: usize, limit: usize },
    TaskLimit,
    EmptyFrameStack,
    InvalidLocal,
    InvalidTemporary,
    NonLifoFrameReturn,
    AllocationFailed,
    ArithmeticOverflow,
    FuelExhausted { required: u64, remaining: u64 },
}

#[derive(Debug)]
struct Machine {
    limits: Limits,
    arena: Vec<Cell>,
    frames: Vec<Frame>,
    temporary_scopes: Vec<TemporaryScope>,
    tasks: Vec<u32>,
    fuel: u64,
    growth: GrowthLedger,
    peak_capacity: CapacitySnapshot,
    peak_logical: crate::v03_growth_probe::LogicalSnapshot,
}

impl Machine {
    fn new(limits: Limits, fuel: u64) -> Self {
        Self {
            limits,
            arena: Vec::new(),
            frames: Vec::new(),
            temporary_scopes: Vec::new(),
            tasks: Vec::new(),
            fuel,
            growth: GrowthLedger::default(),
            peak_capacity: CapacitySnapshot::default(),
            peak_logical: crate::v03_growth_probe::LogicalSnapshot::default(),
        }
    }

    fn growth_ledger(&self) -> GrowthLedger {
        self.growth
    }

    fn capacity_snapshot(&self) -> Result<CapacitySnapshot, Error> {
        let footprint = self.footprint()?;
        Ok(CapacitySnapshot {
            frame_descriptor_capacity_elements: self.frames.capacity(),
            frame_cell_capacity_elements: 0,
            temporary_descriptor_capacity_elements: self.temporary_scopes.capacity(),
            temporary_cell_capacity_elements: 0,
            task_capacity_elements: self.tasks.capacity(),
            shared_cell_arena_capacity_elements: self.arena.capacity(),
            total_cell_capacity_elements: self.arena.capacity(),
            total_vector_payload_capacity_bytes: footprint.total_vector_payload_capacity_bytes,
        })
    }

    fn update_peak_capacity(&mut self) {
        let current = self
            .capacity_snapshot()
            .expect("research capacity snapshot arithmetic");
        self.peak_capacity = self.peak_capacity.merge_high_water(current);
        let logical = crate::v03_growth_probe::LogicalSnapshot {
            frame_depth: self.frames.len(),
            frame_slots: self.live_frame_slots(),
            temporary_scope_depth: self.temporary_scopes.len(),
            temporary_slots: self.live_temporary_slots(),
            task_entries: self.tasks.len(),
        };
        self.peak_logical = self.peak_logical.merge_high_water(logical);
    }

    fn peak_capacity_snapshot(&self) -> CapacitySnapshot {
        self.peak_capacity
    }

    fn peak_logical_snapshot(&self) -> crate::v03_growth_probe::LogicalSnapshot {
        self.peak_logical
    }

    fn live_frame_slots(&self) -> usize {
        self.frames.iter().map(|frame| frame.local_slots).sum()
    }

    fn live_temporary_slots(&self) -> usize {
        self.temporary_scopes.iter().map(|scope| scope.slots).sum()
    }

    fn push_frame(
        &mut self,
        function_id: u32,
        program_counter: u32,
        local_slots: usize,
    ) -> Result<(), Error> {
        if self.frames.len() >= self.limits.max_frames {
            return Err(Error::FrameLimit);
        }
        if local_slots > self.limits.max_slots_per_frame {
            return Err(Error::FrameSlotLimit {
                requested: local_slots,
                limit: self.limits.max_slots_per_frame,
            });
        }
        let frame_total = self
            .live_frame_slots()
            .checked_add(local_slots)
            .ok_or(Error::ArithmeticOverflow)?;
        if frame_total > self.limits.max_frame_slots {
            return Err(Error::TotalFrameSlotLimit {
                requested: frame_total,
                limit: self.limits.max_frame_slots,
            });
        }
        let total = self
            .arena
            .len()
            .checked_add(local_slots)
            .ok_or(Error::ArithmeticOverflow)?;
        if total > self.limits.max_total_slots {
            return Err(Error::TotalSlotLimit {
                requested: total,
                limit: self.limits.max_total_slots,
            });
        }

        let frame_capacity_before = self.frames.capacity();
        self.frames
            .try_reserve(1)
            .map_err(|_| Error::AllocationFailed)?;
        self.growth.record(
            GrowthClass::FrameDescriptors,
            frame_capacity_before,
            1,
            self.frames.capacity(),
        );

        let arena_capacity_before = self.arena.capacity();
        self.arena
            .try_reserve_exact(local_slots)
            .map_err(|_| Error::AllocationFailed)?;
        self.growth.record(
            GrowthClass::FlatArenaCells,
            arena_capacity_before,
            local_slots,
            self.arena.capacity(),
        );
        let base = self.arena.len();
        self.arena.resize(total, Cell::Empty);
        self.frames.push(Frame {
            function_id,
            program_counter,
            base,
            local_slots,
            temporary_depth_at_entry: self.temporary_scopes.len(),
        });
        self.update_peak_capacity();
        Ok(())
    }

    fn pop_frame(&mut self) -> Result<(), Error> {
        let frame = *self.frames.last().ok_or(Error::EmptyFrameStack)?;
        if self.temporary_scopes.len() != frame.temporary_depth_at_entry {
            return Err(Error::NonLifoFrameReturn);
        }
        self.frames.pop();
        self.arena.truncate(frame.base);
        Ok(())
    }

    fn write_local(
        &mut self,
        frame_index: usize,
        local_index: usize,
        value: Cell,
        fuel_cost: u64,
    ) -> Result<(), Error> {
        let frame = self.frames.get(frame_index).ok_or(Error::InvalidLocal)?;
        if local_index >= frame.local_slots {
            return Err(Error::InvalidLocal);
        }
        let absolute = frame.base + local_index;
        self.charge(fuel_cost)?;
        self.arena[absolute] = value;
        Ok(())
    }

    fn read_local(&self, frame_index: usize, local_index: usize) -> Result<Cell, Error> {
        let frame = self.frames.get(frame_index).ok_or(Error::InvalidLocal)?;
        if local_index >= frame.local_slots {
            return Err(Error::InvalidLocal);
        }
        Ok(self.arena[frame.base + local_index])
    }

    fn with_temporary<R>(
        &mut self,
        slots: usize,
        operation: impl FnOnce(&mut Self, TempRange) -> Result<R, Error>,
    ) -> Result<R, Error> {
        if self.temporary_scopes.len() >= self.limits.max_temporary_scopes {
            return Err(Error::TemporaryScopeLimit);
        }
        let temporary_total = self
            .live_temporary_slots()
            .checked_add(slots)
            .ok_or(Error::ArithmeticOverflow)?;
        if temporary_total > self.limits.max_temporary_slots {
            return Err(Error::TemporaryLimit {
                requested: temporary_total,
                limit: self.limits.max_temporary_slots,
            });
        }
        let total = self
            .arena
            .len()
            .checked_add(slots)
            .ok_or(Error::ArithmeticOverflow)?;
        if total > self.limits.max_total_slots {
            return Err(Error::TotalSlotLimit {
                requested: total,
                limit: self.limits.max_total_slots,
            });
        }

        let scope_capacity_before = self.temporary_scopes.capacity();
        self.temporary_scopes
            .try_reserve(1)
            .map_err(|_| Error::AllocationFailed)?;
        self.growth.record(
            GrowthClass::TemporaryScopeDescriptors,
            scope_capacity_before,
            1,
            self.temporary_scopes.capacity(),
        );

        let arena_capacity_before = self.arena.capacity();
        self.arena
            .try_reserve_exact(slots)
            .map_err(|_| Error::AllocationFailed)?;
        self.growth.record(
            GrowthClass::FlatArenaCells,
            arena_capacity_before,
            slots,
            self.arena.capacity(),
        );
        let base = self.arena.len();
        let scope_index = self.temporary_scopes.len();
        let frame_depth = self.frames.len();
        self.arena.resize(total, Cell::Empty);
        self.temporary_scopes.push(TemporaryScope {
            base,
            slots,
            frame_depth,
        });
        self.update_peak_capacity();

        // Restore the exact stack checkpoint on success, error, or host unwind.
        let outcome = catch_unwind(AssertUnwindSafe(|| {
            operation(
                self,
                TempRange {
                    base,
                    slots,
                    scope_index,
                },
            )
        }));
        self.frames.truncate(frame_depth);
        self.temporary_scopes.truncate(scope_index);
        self.arena.truncate(base);

        match outcome {
            Ok(result) => result,
            Err(payload) => resume_unwind(payload),
        }
    }

    fn write_temporary(
        &mut self,
        range: TempRange,
        index: usize,
        value: Cell,
        fuel_cost: u64,
    ) -> Result<(), Error> {
        let scope = self
            .temporary_scopes
            .get(range.scope_index)
            .ok_or(Error::InvalidTemporary)?;
        if scope.base != range.base || scope.slots != range.slots || index >= range.slots {
            return Err(Error::InvalidTemporary);
        }
        let absolute = range.base + index;
        self.charge(fuel_cost)?;
        self.arena[absolute] = value;
        Ok(())
    }

    fn read_temporary(&self, range: TempRange, index: usize) -> Result<Cell, Error> {
        let scope = self
            .temporary_scopes
            .get(range.scope_index)
            .ok_or(Error::InvalidTemporary)?;
        if scope.base != range.base || scope.slots != range.slots || index >= range.slots {
            return Err(Error::InvalidTemporary);
        }
        Ok(self.arena[range.base + index])
    }

    fn copy_range(
        &mut self,
        source_base: usize,
        destination_base: usize,
        slots: usize,
        fuel_cost: u64,
    ) -> Result<(), Error> {
        let source_end = source_base
            .checked_add(slots)
            .ok_or(Error::ArithmeticOverflow)?;
        let destination_end = destination_base
            .checked_add(slots)
            .ok_or(Error::ArithmeticOverflow)?;
        if source_end > self.arena.len() || destination_end > self.arena.len() {
            return Err(Error::InvalidTemporary);
        }

        // Snapshot into a bounded arena temporary first. Destination mutation
        // occurs only after the snapshot and complete fuel preflight succeed.
        self.with_temporary(slots, |machine, snapshot| {
            for offset in 0..slots {
                let value = machine.arena[source_base + offset];
                machine.write_temporary(snapshot, offset, value, 0)?;
            }
            machine.charge(fuel_cost)?;
            for offset in 0..slots {
                let value = machine.read_temporary(snapshot, offset)?;
                machine.arena[destination_base + offset] = value;
            }
            Ok(())
        })
    }

    fn push_task(&mut self, task: u32) -> Result<(), Error> {
        if self.tasks.len() >= self.limits.max_tasks {
            return Err(Error::TaskLimit);
        }
        let task_capacity_before = self.tasks.capacity();
        self.tasks
            .try_reserve(1)
            .map_err(|_| Error::AllocationFailed)?;
        self.growth.record(
            GrowthClass::TaskEntries,
            task_capacity_before,
            1,
            self.tasks.capacity(),
        );
        self.tasks.push(task);
        self.update_peak_capacity();
        Ok(())
    }

    fn charge(&mut self, cost: u64) -> Result<(), Error> {
        if self.fuel < cost {
            return Err(Error::FuelExhausted {
                required: cost,
                remaining: self.fuel,
            });
        }
        self.fuel -= cost;
        Ok(())
    }

    fn footprint(&self) -> Result<Footprint, Error> {
        fn bytes(capacity: usize, element_size: usize) -> Result<usize, Error> {
            capacity
                .checked_mul(element_size)
                .ok_or(Error::ArithmeticOverflow)
        }
        let arena_capacity_bytes = bytes(self.arena.capacity(), std::mem::size_of::<Cell>())?;
        let frame_metadata_capacity_bytes =
            bytes(self.frames.capacity(), std::mem::size_of::<Frame>())?;
        let scope_metadata_capacity_bytes = bytes(
            self.temporary_scopes.capacity(),
            std::mem::size_of::<TemporaryScope>(),
        )?;
        let task_capacity_bytes = bytes(self.tasks.capacity(), std::mem::size_of::<u32>())?;
        let total_vector_payload_capacity_bytes = [
            arena_capacity_bytes,
            frame_metadata_capacity_bytes,
            scope_metadata_capacity_bytes,
            task_capacity_bytes,
        ]
        .into_iter()
        .try_fold(0_usize, |total, item| {
            total.checked_add(item).ok_or(Error::ArithmeticOverflow)
        })?;
        Ok(Footprint {
            arena_capacity_bytes,
            frame_metadata_capacity_bytes,
            scope_metadata_capacity_bytes,
            task_capacity_bytes,
            total_vector_payload_capacity_bytes,
        })
    }
}

fn test_machine() -> Machine {
    Machine::new(
        Limits {
            max_frames: 4,
            max_slots_per_frame: 8,
            max_frame_slots: 24,
            max_temporary_slots: 12,
            max_temporary_scopes: 4,
            max_total_slots: 30,
            max_tasks: 8,
        },
        100,
    )
}

#[test]
fn nested_frames_share_one_arena_and_release_only_the_callee_suffix() {
    let mut machine = test_machine();
    machine.push_frame(1, 0, 8).unwrap();
    machine.write_local(0, 0, Cell::I64(41), 1).unwrap();
    let caller_base = machine.frames[0].base;

    machine.push_frame(2, 7, 8).unwrap();
    machine.write_local(1, 0, Cell::I64(99), 1).unwrap();
    assert_eq!(machine.frames[1].function_id, 2);
    assert_eq!(machine.frames[1].program_counter, 7);
    assert_eq!(machine.arena.len(), 16);

    machine.pop_frame().unwrap();
    assert_eq!(machine.arena.len(), 8);
    assert_eq!(machine.frames[0].base, caller_base);
    assert_eq!(machine.read_local(0, 0), Ok(Cell::I64(41)));
}

#[test]
fn caller_temporary_survives_a_nested_call() {
    let mut machine = test_machine();
    machine.push_frame(1, 0, 4).unwrap();
    machine
        .with_temporary(3, |machine, caller_temp| {
            machine.write_temporary(caller_temp, 0, Cell::I64(77), 1)?;
            machine.push_frame(2, 0, 5)?;
            machine.write_local(1, 0, Cell::I64(88), 1)?;
            machine.pop_frame()?;
            assert_eq!(machine.read_temporary(caller_temp, 0), Ok(Cell::I64(77)));
            Ok(())
        })
        .unwrap();
    assert_eq!(machine.arena.len(), 4);
    assert_eq!(machine.temporary_scopes.len(), 0);
}

#[test]
fn nested_temporary_scopes_release_in_lifo_order() {
    let mut machine = test_machine();
    machine.push_frame(1, 0, 2).unwrap();
    machine
        .with_temporary(4, |machine, outer| {
            machine.write_temporary(outer, 0, Cell::I64(12), 1)?;
            assert_eq!(machine.temporary_scopes[0].frame_depth, 1);
            machine.with_temporary(3, |machine, inner| {
                assert_eq!(machine.arena.len(), 9);
                machine.write_temporary(inner, 2, Cell::Bool(true), 1)?;
                assert_eq!(machine.read_temporary(outer, 0), Ok(Cell::I64(12)));
                Ok(())
            })?;
            assert_eq!(machine.arena.len(), 6);
            assert_eq!(machine.read_temporary(outer, 0), Ok(Cell::I64(12)));
            Ok(())
        })
        .unwrap();
    assert_eq!(machine.arena.len(), 2);
    assert!(machine.temporary_scopes.is_empty());
}

#[test]
fn temporary_storage_is_released_after_closure_error() {
    let mut machine = test_machine();
    machine.push_frame(1, 0, 2).unwrap();
    let result: Result<(), Error> =
        machine.with_temporary(5, |_machine, _range| Err(Error::InvalidTemporary));
    assert_eq!(result, Err(Error::InvalidTemporary));
    assert_eq!(machine.arena.len(), 2);
    assert!(machine.temporary_scopes.is_empty());
}

#[test]
fn temporary_storage_is_released_after_host_unwind() {
    let mut machine = test_machine();
    machine.push_frame(1, 0, 2).unwrap();
    let result = catch_unwind(AssertUnwindSafe(|| {
        let _ = machine.with_temporary(5, |_machine, _range| -> Result<(), Error> {
            panic!("probe unwind");
        });
    }));
    assert!(result.is_err());
    assert_eq!(machine.arena.len(), 2);
    assert!(machine.temporary_scopes.is_empty());
}

#[test]
fn frame_cannot_return_while_its_temporary_scope_is_live() {
    let mut machine = test_machine();
    machine.push_frame(1, 0, 2).unwrap();
    machine
        .with_temporary(2, |machine, _range| {
            assert_eq!(machine.pop_frame(), Err(Error::NonLifoFrameReturn));
            Ok(())
        })
        .unwrap();
    machine.pop_frame().unwrap();
}

#[test]
fn combined_frame_and_temporary_slots_are_preflighted_atomically() {
    let mut machine = test_machine();
    machine.push_frame(1, 0, 8).unwrap();
    machine.push_frame(2, 0, 8).unwrap();
    machine.push_frame(3, 0, 8).unwrap();
    let before = machine.arena.len();
    let result = machine.with_temporary(7, |_machine, _range| Ok(()));
    assert_eq!(
        result,
        Err(Error::TotalSlotLimit {
            requested: 31,
            limit: 30,
        })
    );
    assert_eq!(machine.arena.len(), before);
    assert!(machine.temporary_scopes.is_empty());
}

#[test]
fn temporary_category_limit_is_enforced_across_nested_scopes() {
    let mut machine = test_machine();
    machine.push_frame(1, 0, 1).unwrap();
    machine
        .with_temporary(7, |machine, _outer| {
            assert_eq!(
                machine.with_temporary(6, |_machine, _inner| Ok(())),
                Err(Error::TemporaryLimit {
                    requested: 13,
                    limit: 12,
                })
            );
            Ok(())
        })
        .unwrap();
}

#[test]
fn frame_and_task_limits_are_enforced() {
    let mut machine = test_machine();
    for id in 0..4 {
        machine.push_frame(id, 0, 1).unwrap();
    }
    assert_eq!(machine.push_frame(5, 0, 1), Err(Error::FrameLimit));

    for task in 0..8 {
        machine.push_task(task).unwrap();
    }
    assert_eq!(machine.push_task(9), Err(Error::TaskLimit));
}

#[test]
fn insufficient_fuel_leaves_local_and_fuel_unchanged() {
    let mut machine = test_machine();
    machine.push_frame(1, 0, 1).unwrap();
    machine.fuel = 2;
    assert_eq!(
        machine.write_local(0, 0, Cell::I64(55), 3),
        Err(Error::FuelExhausted {
            required: 3,
            remaining: 2,
        })
    );
    assert_eq!(machine.read_local(0, 0), Ok(Cell::Empty));
    assert_eq!(machine.fuel, 2);
}

#[test]
fn invalid_local_or_temporary_target_does_not_consume_fuel() {
    let mut machine = test_machine();
    machine.push_frame(1, 0, 1).unwrap();
    assert_eq!(
        machine.write_local(0, 1, Cell::I64(1), 5),
        Err(Error::InvalidLocal)
    );
    assert_eq!(machine.fuel, 100);
    machine
        .with_temporary(1, |machine, range| {
            assert_eq!(
                machine.write_temporary(range, 1, Cell::I64(2), 5),
                Err(Error::InvalidTemporary)
            );
            assert_eq!(machine.fuel, 100);
            Ok(())
        })
        .unwrap();
}

#[test]
fn overlapping_aggregate_copy_uses_snapshot_semantics() {
    let mut machine = test_machine();
    machine.push_frame(1, 0, 5).unwrap();
    for (index, value) in [1, 2, 3, 4].into_iter().enumerate() {
        machine.write_local(0, index, Cell::I64(value), 0).unwrap();
    }

    let frame_base = machine.frames[0].base;
    machine
        .copy_range(frame_base, frame_base + 1, 3, 5)
        .unwrap();

    assert_eq!(
        (0..4)
            .map(|index| machine.read_local(0, index).unwrap())
            .collect::<Vec<_>>(),
        [Cell::I64(1), Cell::I64(1), Cell::I64(2), Cell::I64(3)]
    );
    assert_eq!(machine.fuel, 95);
    assert_eq!(machine.arena.len(), 5);
}

#[test]
fn return_value_is_copied_to_caller_before_callee_frame_pop() {
    let mut machine = test_machine();
    machine.push_frame(1, 0, 2).unwrap();
    machine.write_local(0, 0, Cell::I64(0), 0).unwrap();

    machine.push_frame(2, 0, 1).unwrap();
    machine.write_local(1, 0, Cell::I64(42), 0).unwrap();

    let caller_return_slot = machine.frames[0].base + 1;
    let callee_return_slot = machine.frames[1].base;
    machine
        .copy_range(callee_return_slot, caller_return_slot, 1, 2)
        .unwrap();
    machine.pop_frame().unwrap();

    assert_eq!(machine.read_local(0, 1), Ok(Cell::I64(42)));
    assert_eq!(machine.frames.len(), 1);
    assert_eq!(machine.arena.len(), 2);
    assert_eq!(machine.fuel, 98);
}

#[test]
fn capacity_report_includes_each_owned_vector() {
    let mut machine = test_machine();
    machine.push_frame(1, 0, 3).unwrap();
    machine.push_task(1).unwrap();
    machine
        .with_temporary(2, |machine, _range| {
            let footprint = machine.footprint()?;
            assert!(footprint.arena_capacity_bytes >= 5 * std::mem::size_of::<Cell>());
            assert!(footprint.frame_metadata_capacity_bytes > 0);
            assert!(footprint.scope_metadata_capacity_bytes > 0);
            assert!(footprint.task_capacity_bytes > 0);
            Ok(())
        })
        .unwrap();
}

#[test]
fn frame_pop_preserves_outer_temporary_and_releases_frame_locals() {
    let mut machine = test_machine();
    machine.push_frame(1, 0, 3).unwrap();
    machine
        .with_temporary(2, |machine, outer| {
            machine.write_temporary(outer, 1, Cell::Bool(true), 1)?;
            machine.push_frame(2, 0, 4)?;
            machine.pop_frame()?;
            assert_eq!(machine.read_temporary(outer, 1), Ok(Cell::Bool(true)));
            assert_eq!(machine.arena.len(), 5);
            Ok(())
        })
        .unwrap();
    assert_eq!(machine.arena.len(), 3);
}

#[test]
fn executes_shared_w0_to_w9_workload_matrix() {
    use crate::v03_growth_probe::{LogicalSnapshot, ScenarioReport};
    use crate::v03_workload_matrix::{MATRIX, Workload};

    let mut reports: [Option<ScenarioReport>; 10] = [None; 10];
    for (index, scenario) in MATRIX.into_iter().enumerate() {
        let mut machine = Machine::new(test_machine().limits, scenario.fuel);
        let baseline = machine.capacity_snapshot().unwrap();
        match scenario.workload {
            Workload::EmptyBaseline => {
                assert!(machine.arena.is_empty());
                assert!(machine.frames.is_empty());
            }
            Workload::FrameNesting => {
                for id in 0..scenario.frames {
                    machine
                        .push_frame(id as u32, 0, scenario.slots_per_frame)
                        .unwrap();
                }
                assert_eq!(machine.frames.len(), scenario.frames);
                for _ in 0..scenario.frames {
                    machine.pop_frame().unwrap();
                }
                assert!(machine.arena.is_empty());
            }
            Workload::RetainedCallerTemporary => {
                machine.push_frame(1, 0, scenario.slots_per_frame).unwrap();
                machine
                    .with_temporary(scenario.slots_per_scope, |machine, outer| {
                        machine.write_temporary(outer, 0, Cell::I64(77), 0)?;
                        machine.push_frame(2, 0, scenario.slots_per_frame)?;
                        machine.pop_frame()?;
                        assert_eq!(machine.read_temporary(outer, 0), Ok(Cell::I64(77)));
                        Ok(())
                    })
                    .unwrap();
                assert_eq!(machine.temporary_scopes.len(), 0);
                assert_eq!(machine.arena.len(), scenario.slots_per_frame);
            }
            Workload::NestedTemporaryScopes => {
                machine.push_frame(1, 0, scenario.slots_per_frame).unwrap();
                machine
                    .with_temporary(scenario.slots_per_scope, |machine, outer| {
                        machine.with_temporary(scenario.slots_per_scope, |machine, middle| {
                            machine.with_temporary(scenario.slots_per_scope, |machine, inner| {
                                assert_eq!(
                                    machine.temporary_scopes.len(),
                                    scenario.temporary_scopes
                                );
                                machine.write_temporary(inner, 0, Cell::Bool(true), 0)?;
                                assert_eq!(machine.read_temporary(outer, 0), Ok(Cell::Empty));
                                assert_eq!(machine.read_temporary(middle, 0), Ok(Cell::Empty));
                                Ok(())
                            })
                        })
                    })
                    .unwrap();
                assert!(machine.temporary_scopes.is_empty());
            }
            Workload::OverlappingCopy => {
                machine.push_frame(1, 0, scenario.slots_per_frame).unwrap();
                for (slot, value) in [1, 2, 3, 4].into_iter().enumerate() {
                    machine.write_local(0, slot, Cell::I64(value), 0).unwrap();
                }
                let base = machine.frames[0].base;
                machine
                    .copy_range(base, base + 1, scenario.copy_slots, 2)
                    .unwrap();
                assert_eq!(machine.read_local(0, 3), Ok(Cell::I64(3)));
            }
            Workload::ReturnValueCopy => {
                machine.push_frame(1, 0, scenario.slots_per_frame).unwrap();
                machine.push_frame(2, 0, scenario.slots_per_frame).unwrap();
                let returned = Cell::I64(42);
                machine.write_local(1, 0, returned, 0).unwrap();
                machine.write_local(0, 1, returned, 1).unwrap();
                machine.pop_frame().unwrap();
                assert_eq!(machine.read_local(0, 1), Ok(Cell::I64(42)));
            }
            Workload::RepeatedCopy => {
                machine.push_frame(1, 0, scenario.slots_per_frame).unwrap();
                for slot in 0..scenario.copy_slots {
                    machine
                        .write_local(0, slot, Cell::I64(slot as i64 + 1), 0)
                        .unwrap();
                }
                let base = machine.frames[0].base;
                for _ in 0..scenario.repetitions {
                    machine
                        .copy_range(base, base + 3, scenario.copy_slots, 1)
                        .unwrap();
                }
                assert_eq!(machine.read_local(0, 5), Ok(Cell::I64(3)));
            }
            Workload::LimitBoundary => {
                for id in 0..scenario.frames {
                    machine
                        .push_frame(id as u32, 0, scenario.slots_per_frame)
                        .unwrap();
                }
                assert_eq!(machine.push_frame(99, 0, 1), Err(Error::FrameLimit));
                assert_eq!(machine.frames.len(), scenario.frames);
            }
            Workload::FuelBoundary => {
                machine.push_frame(1, 0, scenario.slots_per_frame).unwrap();
                assert_eq!(
                    machine.write_local(0, 0, Cell::I64(9), scenario.fuel + 1),
                    Err(Error::FuelExhausted {
                        required: scenario.fuel + 1,
                        remaining: scenario.fuel,
                    })
                );
                assert_eq!(machine.read_local(0, 0), Ok(Cell::Empty));
                assert_eq!(machine.fuel, scenario.fuel);
            }
            Workload::CleanupAfterFailure => {
                let failed: Result<(), Error> =
                    machine.with_temporary(scenario.slots_per_scope, |machine, _outer| {
                        machine.with_temporary(scenario.slots_per_scope, |_machine, _inner| {
                            Err(Error::InvalidTemporary)
                        })
                    });
                assert_eq!(failed, Err(Error::InvalidTemporary));
                assert!(machine.temporary_scopes.is_empty());
                assert!(machine.arena.is_empty());
            }
        }
        let report = ScenarioReport {
            scenario_id: scenario.id,
            baseline,
            high_water: machine.peak_capacity_snapshot(),
            post_cleanup: machine.capacity_snapshot().unwrap(),
            growth: machine.growth_ledger(),
            logical_high_water: machine.peak_logical_snapshot(),
            logical_post_cleanup: LogicalSnapshot {
                frame_depth: machine.frames.len(),
                frame_slots: machine.live_frame_slots(),
                temporary_scope_depth: machine.temporary_scopes.len(),
                temporary_slots: machine.live_temporary_slots(),
                task_entries: machine.tasks.len(),
            },
        };
        reports[index] = Some(report);
    }

    for (index, scenario) in MATRIX.into_iter().enumerate() {
        let report = reports[index].expect("every workload emits one report");
        assert_eq!(report.scenario_id, scenario.id);
        assert_eq!(report.baseline, CapacitySnapshot::default());
        assert!(
            report.high_water.total_vector_payload_capacity_bytes
                >= report.baseline.total_vector_payload_capacity_bytes
        );
        assert_eq!(report.logical_post_cleanup.temporary_scope_depth, 0);
        assert_eq!(report.logical_post_cleanup.temporary_slots, 0);
        assert!(report.logical_high_water.frame_depth >= report.logical_post_cleanup.frame_depth);
        assert!(report.logical_high_water.frame_slots >= report.logical_post_cleanup.frame_slots);
        assert!(
            report.logical_high_water.temporary_scope_depth
                >= report.logical_post_cleanup.temporary_scope_depth
        );
        assert!(
            report.logical_high_water.temporary_slots
                >= report.logical_post_cleanup.temporary_slots
        );
    }
}

#[test]
fn growth_ledger_records_actual_flat_arena_reservations() {
    use crate::v03_growth_probe::GrowthLedger;

    let mut machine = test_machine();
    machine.push_frame(1, 0, 2).unwrap();
    machine.push_task(1).unwrap();
    machine
        .with_temporary(3, |_machine, _range| Ok(()))
        .unwrap();

    let growth: GrowthLedger = machine.growth_ledger();
    assert_eq!(growth.frame_descriptors.reservation_calls, 1);
    assert_eq!(growth.temporary_scope_descriptors.reservation_calls, 1);
    assert_eq!(growth.task_entries.reservation_calls, 1);
    assert_eq!(growth.flat_arena_cells.reservation_calls, 2);
    assert_eq!(growth.flat_arena_cells.requested_additional_elements, 5);
    assert!(growth.flat_arena_cells.capacity_after_elements >= 5);
    assert!(growth.flat_arena_cells.capacity_growth_elements >= 5);
}

#[test]
fn capacity_snapshots_capture_peak_and_retained_flat_arena_capacity() {
    let mut machine = test_machine();
    let baseline = machine.capacity_snapshot().unwrap();

    machine.push_frame(1, 0, 2).unwrap();
    machine.push_task(1).unwrap();
    machine
        .with_temporary(3, |machine, _range| {
            let during = machine.capacity_snapshot()?;
            assert!(during.shared_cell_arena_capacity_elements >= 5);
            Ok(())
        })
        .unwrap();

    let peak = machine.peak_capacity_snapshot();
    assert!(peak.shared_cell_arena_capacity_elements >= 5);
    assert!(
        peak.total_vector_payload_capacity_bytes >= baseline.total_vector_payload_capacity_bytes
    );

    machine.tasks.pop().unwrap();
    machine.pop_frame().unwrap();
    let after = machine.capacity_snapshot().unwrap();
    assert_eq!(machine.arena.len(), 0);
    assert_eq!(
        after.shared_cell_arena_capacity_elements,
        peak.shared_cell_arena_capacity_elements
    );
    assert!(
        after.total_vector_payload_capacity_bytes >= baseline.total_vector_payload_capacity_bytes
    );
}

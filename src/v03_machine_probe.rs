//! Test-only scoped execution-machine prototype for v0.3 resource research.
//!
//! This is deliberately not connected to the compiler, typed IR, verifier, CLI,
//! or production interpreter. It tests explicit frames/tasks, shared budgets,
//! scoped temporary storage, and preflight fuel/mutation behavior.

use std::cell::RefCell;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Rc;

use crate::v03_growth_probe::{CapacitySnapshot, GrowthClass, GrowthLedger};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Limits {
    max_frames: usize,
    max_slots_per_frame: usize,
    max_frame_slots: usize,
    max_temporary_slots: usize,
    max_temporary_scopes: usize,
    max_task_entries: usize,
    max_total_slots: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Usage {
    frame_slots: usize,
    temporary_slots: usize,
    temporary_scopes: usize,
    task_entries: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cell {
    Empty,
    I64(i64),
    Bool(bool),
    Tag(u32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Task {
    Evaluate(u32),
    Jump(u32),
    Return,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Frame {
    function_id: u32,
    program_counter: u32,
    locals: Vec<Cell>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct TempRange {
    scope_index: usize,
    len: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum MachineError {
    FrameLimit,
    FrameSlotLimit { requested: usize, limit: usize },
    FrameStorageLimit { requested: usize, limit: usize },
    TemporaryLimit { requested: usize, limit: usize },
    TemporaryScopeLimit { requested: usize, limit: usize },
    TaskLimit { requested: usize, limit: usize },
    TotalSlotLimit { requested: usize, limit: usize },
    ArithmeticOverflow,
    AllocationFailed,
    EmptyFrameStack,
    EmptyTaskStack,
    InvalidLocal,
    InvalidTemporary,
    FuelExhausted { required: u64, remaining: u64 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct VectorFootprint {
    frame_metadata_bytes: usize,
    frame_local_capacity_bytes: usize,
    task_capacity_bytes: usize,
    temporary_region_metadata_bytes: usize,
    temporary_cell_capacity_bytes: usize,
    total_vector_payload_capacity_bytes: usize,
}

#[derive(Debug)]
struct Machine {
    limits: Limits,
    usage: Rc<RefCell<Usage>>,
    frames: Vec<Frame>,
    tasks: Vec<Task>,
    temporary_regions: Rc<RefCell<Vec<Vec<Cell>>>>,
    fuel_remaining: u64,
    growth: GrowthLedger,
    peak_capacity: CapacitySnapshot,
    peak_logical: crate::v03_growth_probe::LogicalSnapshot,
}

impl Machine {
    fn new(limits: Limits, fuel: u64) -> Self {
        Self {
            limits,
            usage: Rc::new(RefCell::new(Usage::default())),
            frames: Vec::new(),
            tasks: Vec::new(),
            temporary_regions: Rc::new(RefCell::new(Vec::new())),
            fuel_remaining: fuel,
            growth: GrowthLedger::default(),
            peak_capacity: CapacitySnapshot::default(),
            peak_logical: crate::v03_growth_probe::LogicalSnapshot::default(),
        }
    }

    fn usage(&self) -> Usage {
        *self.usage.borrow()
    }

    fn growth_ledger(&self) -> GrowthLedger {
        self.growth
    }

    fn capacity_snapshot(&self) -> Result<CapacitySnapshot, MachineError> {
        let footprint = self.vector_payload_footprint()?;
        let frame_cell_capacity_elements =
            self.frames.iter().try_fold(0_usize, |total, frame| {
                total
                    .checked_add(frame.locals.capacity())
                    .ok_or(MachineError::ArithmeticOverflow)
            })?;
        let temporary_cell_capacity_elements =
            self.temporary_regions
                .borrow()
                .iter()
                .try_fold(0_usize, |total, cells| {
                    total
                        .checked_add(cells.capacity())
                        .ok_or(MachineError::ArithmeticOverflow)
                })?;
        let total_cell_capacity_elements = frame_cell_capacity_elements
            .checked_add(temporary_cell_capacity_elements)
            .ok_or(MachineError::ArithmeticOverflow)?;

        Ok(CapacitySnapshot {
            frame_descriptor_capacity_elements: self.frames.capacity(),
            frame_cell_capacity_elements,
            temporary_descriptor_capacity_elements: self.temporary_regions.borrow().capacity(),
            temporary_cell_capacity_elements,
            task_capacity_elements: self.tasks.capacity(),
            shared_cell_arena_capacity_elements: 0,
            total_cell_capacity_elements,
            total_vector_payload_capacity_bytes: footprint.total_vector_payload_capacity_bytes,
        })
    }

    fn update_peak_capacity(&mut self) {
        let current = self
            .capacity_snapshot()
            .expect("research capacity snapshot arithmetic");
        self.peak_capacity = self.peak_capacity.merge_high_water(current);
        let usage = self.usage();
        let logical = crate::v03_growth_probe::LogicalSnapshot {
            frame_depth: self.frame_depth(),
            frame_slots: usage.frame_slots,
            temporary_scope_depth: self.temporary_scope_depth(),
            temporary_slots: usage.temporary_slots,
            task_entries: self.task_depth(),
        };
        self.peak_logical = self.peak_logical.merge_high_water(logical);
    }

    fn peak_capacity_snapshot(&self) -> CapacitySnapshot {
        self.peak_capacity
    }

    fn peak_logical_snapshot(&self) -> crate::v03_growth_probe::LogicalSnapshot {
        self.peak_logical
    }

    fn frame_depth(&self) -> usize {
        self.frames.len()
    }

    fn task_depth(&self) -> usize {
        self.tasks.len()
    }

    fn temporary_len(&self) -> usize {
        self.temporary_regions.borrow().iter().map(Vec::len).sum()
    }

    fn temporary_scope_depth(&self) -> usize {
        self.temporary_regions.borrow().len()
    }

    fn fuel_remaining(&self) -> u64 {
        self.fuel_remaining
    }

    fn vector_payload_footprint(&self) -> Result<VectorFootprint, MachineError> {
        fn capacity_bytes(capacity: usize, element_size: usize) -> Result<usize, MachineError> {
            capacity
                .checked_mul(element_size)
                .ok_or(MachineError::ArithmeticOverflow)
        }

        let frame_metadata_bytes =
            capacity_bytes(self.frames.capacity(), std::mem::size_of::<Frame>())?;
        let frame_local_capacity_bytes = self.frames.iter().try_fold(0_usize, |total, frame| {
            let bytes = capacity_bytes(frame.locals.capacity(), std::mem::size_of::<Cell>())?;
            total
                .checked_add(bytes)
                .ok_or(MachineError::ArithmeticOverflow)
        })?;
        let task_capacity_bytes =
            capacity_bytes(self.tasks.capacity(), std::mem::size_of::<Task>())?;
        let regions = self.temporary_regions.borrow();
        let temporary_region_metadata_bytes =
            capacity_bytes(regions.capacity(), std::mem::size_of::<Vec<Cell>>())?;
        let temporary_cell_capacity_bytes = regions.iter().try_fold(0_usize, |total, cells| {
            let bytes = capacity_bytes(cells.capacity(), std::mem::size_of::<Cell>())?;
            total
                .checked_add(bytes)
                .ok_or(MachineError::ArithmeticOverflow)
        })?;

        let total_vector_payload_capacity_bytes = [
            frame_metadata_bytes,
            frame_local_capacity_bytes,
            task_capacity_bytes,
            temporary_region_metadata_bytes,
            temporary_cell_capacity_bytes,
        ]
        .into_iter()
        .try_fold(0_usize, |total, bytes| {
            total
                .checked_add(bytes)
                .ok_or(MachineError::ArithmeticOverflow)
        })?;

        Ok(VectorFootprint {
            frame_metadata_bytes,
            frame_local_capacity_bytes,
            task_capacity_bytes,
            temporary_region_metadata_bytes,
            temporary_cell_capacity_bytes,
            total_vector_payload_capacity_bytes,
        })
    }

    fn check_total(&self, frame_slots: usize, temporary_slots: usize) -> Result<(), MachineError> {
        let requested = frame_slots
            .checked_add(temporary_slots)
            .ok_or(MachineError::ArithmeticOverflow)?;
        if requested > self.limits.max_total_slots {
            return Err(MachineError::TotalSlotLimit {
                requested,
                limit: self.limits.max_total_slots,
            });
        }
        Ok(())
    }

    fn push_frame(&mut self, function_id: u32, local_count: usize) -> Result<(), MachineError> {
        if self.frames.len() >= self.limits.max_frames {
            return Err(MachineError::FrameLimit);
        }
        if local_count > self.limits.max_slots_per_frame {
            return Err(MachineError::FrameSlotLimit {
                requested: local_count,
                limit: self.limits.max_slots_per_frame,
            });
        }

        let current = self.usage();
        let next_frame_slots = current
            .frame_slots
            .checked_add(local_count)
            .ok_or(MachineError::ArithmeticOverflow)?;
        if next_frame_slots > self.limits.max_frame_slots {
            return Err(MachineError::FrameStorageLimit {
                requested: next_frame_slots,
                limit: self.limits.max_frame_slots,
            });
        }
        self.check_total(next_frame_slots, current.temporary_slots)?;

        let mut locals = Vec::new();
        let locals_capacity_before = locals.capacity();
        locals
            .try_reserve_exact(local_count)
            .map_err(|_| MachineError::AllocationFailed)?;
        self.growth.record(
            GrowthClass::FrameLocalCells,
            locals_capacity_before,
            local_count,
            locals.capacity(),
        );
        locals.resize(local_count, Cell::Empty);

        let frame_capacity_before = self.frames.capacity();
        self.frames
            .try_reserve(1)
            .map_err(|_| MachineError::AllocationFailed)?;
        self.growth.record(
            GrowthClass::FrameDescriptors,
            frame_capacity_before,
            1,
            self.frames.capacity(),
        );

        // Commit only after every limit check and allocation succeeds.
        self.frames.push(Frame {
            function_id,
            program_counter: 0,
            locals,
        });
        self.usage.borrow_mut().frame_slots = next_frame_slots;
        self.update_peak_capacity();
        Ok(())
    }

    fn pop_frame(&mut self) -> Result<Frame, MachineError> {
        let frame = self.frames.pop().ok_or(MachineError::EmptyFrameStack)?;
        let mut usage = self.usage.borrow_mut();
        usage.frame_slots = usage
            .frame_slots
            .checked_sub(frame.locals.len())
            .expect("frame storage accounting invariant");
        Ok(frame)
    }

    fn set_program_counter(&mut self, next: u32) -> Result<(), MachineError> {
        let frame = self
            .frames
            .last_mut()
            .ok_or(MachineError::EmptyFrameStack)?;
        frame.program_counter = next;
        Ok(())
    }

    fn read_local(&self, frame_index: usize, slot: usize) -> Result<Cell, MachineError> {
        self.frames
            .get(frame_index)
            .and_then(|frame| frame.locals.get(slot))
            .copied()
            .ok_or(MachineError::InvalidLocal)
    }

    fn write_local(
        &mut self,
        frame_index: usize,
        slot: usize,
        value: Cell,
        fuel_cost: u64,
    ) -> Result<(), MachineError> {
        if self
            .frames
            .get(frame_index)
            .and_then(|frame| frame.locals.get(slot))
            .is_none()
        {
            return Err(MachineError::InvalidLocal);
        }
        self.charge(fuel_cost)?;
        let local = self
            .frames
            .get_mut(frame_index)
            .and_then(|frame| frame.locals.get_mut(slot))
            .ok_or(MachineError::InvalidLocal)?;
        *local = value;
        Ok(())
    }

    fn copy_frame_range(
        &mut self,
        frame_index: usize,
        source_start: usize,
        destination_start: usize,
        slots: usize,
        fuel_cost: u64,
    ) -> Result<(), MachineError> {
        let frame = self
            .frames
            .get(frame_index)
            .ok_or(MachineError::InvalidLocal)?;
        let source_end = source_start
            .checked_add(slots)
            .ok_or(MachineError::ArithmeticOverflow)?;
        let destination_end = destination_start
            .checked_add(slots)
            .ok_or(MachineError::ArithmeticOverflow)?;
        if source_end > frame.locals.len() || destination_end > frame.locals.len() {
            return Err(MachineError::InvalidLocal);
        }

        self.with_temporary(slots, |machine, snapshot| {
            for offset in 0..slots {
                let value = machine.read_local(frame_index, source_start + offset)?;
                machine.write_temporary(snapshot, offset, value, 0)?;
            }
            machine.charge(fuel_cost)?;
            for offset in 0..slots {
                let value = machine.read_temporary(snapshot, offset)?;
                let local = machine
                    .frames
                    .get_mut(frame_index)
                    .and_then(|frame| frame.locals.get_mut(destination_start + offset))
                    .ok_or(MachineError::InvalidLocal)?;
                *local = value;
            }
            Ok(())
        })
    }

    fn push_task(&mut self, task: Task) -> Result<(), MachineError> {
        let next = self
            .usage()
            .task_entries
            .checked_add(1)
            .ok_or(MachineError::ArithmeticOverflow)?;
        if next > self.limits.max_task_entries {
            return Err(MachineError::TaskLimit {
                requested: next,
                limit: self.limits.max_task_entries,
            });
        }
        let capacity_before = self.tasks.capacity();
        self.tasks
            .try_reserve(1)
            .map_err(|_| MachineError::AllocationFailed)?;
        self.growth.record(
            GrowthClass::TaskEntries,
            capacity_before,
            1,
            self.tasks.capacity(),
        );
        self.tasks.push(task);
        self.usage.borrow_mut().task_entries = next;
        self.update_peak_capacity();
        Ok(())
    }

    fn pop_task(&mut self) -> Result<Task, MachineError> {
        let task = self.tasks.pop().ok_or(MachineError::EmptyTaskStack)?;
        let mut usage = self.usage.borrow_mut();
        usage.task_entries = usage
            .task_entries
            .checked_sub(1)
            .expect("task accounting invariant");
        Ok(task)
    }

    fn charge(&mut self, cost: u64) -> Result<(), MachineError> {
        let remaining = self.fuel_remaining;
        let next = remaining
            .checked_sub(cost)
            .ok_or(MachineError::FuelExhausted {
                required: cost,
                remaining,
            })?;
        self.fuel_remaining = next;
        Ok(())
    }

    fn with_temporary<T>(
        &mut self,
        slots: usize,
        operation: impl FnOnce(&mut Self, TempRange) -> Result<T, MachineError>,
    ) -> Result<T, MachineError> {
        let current = self.usage();
        let next_temporary = current
            .temporary_slots
            .checked_add(slots)
            .ok_or(MachineError::ArithmeticOverflow)?;
        if next_temporary > self.limits.max_temporary_slots {
            return Err(MachineError::TemporaryLimit {
                requested: next_temporary,
                limit: self.limits.max_temporary_slots,
            });
        }
        self.check_total(current.frame_slots, next_temporary)?;

        let next_scope_count = current
            .temporary_scopes
            .checked_add(1)
            .ok_or(MachineError::ArithmeticOverflow)?;
        if next_scope_count > self.limits.max_temporary_scopes {
            return Err(MachineError::TemporaryScopeLimit {
                requested: next_scope_count,
                limit: self.limits.max_temporary_scopes,
            });
        }

        let mut cells = Vec::new();
        let cells_capacity_before = cells.capacity();
        cells
            .try_reserve_exact(slots)
            .map_err(|_| MachineError::AllocationFailed)?;
        self.growth.record(
            GrowthClass::TemporaryCells,
            cells_capacity_before,
            slots,
            cells.capacity(),
        );
        cells.resize(slots, Cell::Empty);
        let start = self.temporary_scope_depth();
        {
            let mut regions = self.temporary_regions.borrow_mut();
            let regions_capacity_before = regions.capacity();
            regions
                .try_reserve(1)
                .map_err(|_| MachineError::AllocationFailed)?;
            self.growth.record(
                GrowthClass::TemporaryRegionDescriptors,
                regions_capacity_before,
                1,
                regions.capacity(),
            );
            regions.push(cells);
        }
        {
            let mut usage = self.usage.borrow_mut();
            usage.temporary_slots = next_temporary;
            usage.temporary_scopes = next_scope_count;
        }
        self.update_peak_capacity();

        // Each scope owns a separate buffer. Dropping it releases that buffer
        // and its logical reservation, including on errors or panic unwinding.
        let scope = TemporaryScope {
            usage: Rc::clone(&self.usage),
            regions: Rc::clone(&self.temporary_regions),
            start,
            slots,
        };
        let result = operation(
            self,
            TempRange {
                scope_index: start,
                len: slots,
            },
        );
        drop(scope);
        result
    }

    fn read_temporary(&self, range: TempRange, index: usize) -> Result<Cell, MachineError> {
        if index >= range.len {
            return Err(MachineError::InvalidTemporary);
        }
        self.temporary_regions
            .borrow()
            .get(range.scope_index)
            .and_then(|cells| cells.get(index))
            .copied()
            .ok_or(MachineError::InvalidTemporary)
    }

    fn write_temporary(
        &mut self,
        range: TempRange,
        index: usize,
        value: Cell,
        fuel_cost: u64,
    ) -> Result<(), MachineError> {
        if index >= range.len {
            return Err(MachineError::InvalidTemporary);
        }
        if self
            .temporary_regions
            .borrow()
            .get(range.scope_index)
            .and_then(|cells| cells.get(index))
            .is_none()
        {
            return Err(MachineError::InvalidTemporary);
        }
        self.charge(fuel_cost)?;
        let mut regions = self.temporary_regions.borrow_mut();
        let cell = regions
            .get_mut(range.scope_index)
            .and_then(|cells| cells.get_mut(index))
            .ok_or(MachineError::InvalidTemporary)?;
        *cell = value;
        Ok(())
    }
}

struct TemporaryScope {
    usage: Rc<RefCell<Usage>>,
    regions: Rc<RefCell<Vec<Vec<Cell>>>>,
    start: usize,
    slots: usize,
}

impl Drop for TemporaryScope {
    fn drop(&mut self) {
        self.regions.borrow_mut().truncate(self.start);
        let mut usage = self.usage.borrow_mut();
        usage.temporary_slots = usage
            .temporary_slots
            .checked_sub(self.slots)
            .expect("temporary storage accounting invariant");
        usage.temporary_scopes = usage
            .temporary_scopes
            .checked_sub(1)
            .expect("temporary scope accounting invariant");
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
            max_task_entries: 8,
            max_total_slots: 30,
        },
        100,
    )
}

#[test]
fn nested_temporary_scopes_release_in_lifo_order() {
    let mut machine = test_machine();
    machine.push_frame(1, 8).unwrap();

    machine
        .with_temporary(4, |machine, outer| {
            machine.write_temporary(outer, 0, Cell::I64(17), 1).unwrap();
            machine.with_temporary(3, |machine, inner| {
                assert_eq!(machine.temporary_len(), 7);
                assert_eq!(machine.temporary_scope_depth(), 2);
                assert_eq!(machine.read_temporary(outer, 0), Ok(Cell::I64(17)));
                machine.write_temporary(inner, 2, Cell::Bool(true), 1)?;
                Ok(())
            })?;
            assert_eq!(machine.temporary_len(), 4);
            assert_eq!(machine.temporary_scope_depth(), 1);
            assert_eq!(machine.read_temporary(outer, 0), Ok(Cell::I64(17)));
            Ok(())
        })
        .unwrap();

    assert_eq!(machine.temporary_len(), 0);
    assert_eq!(machine.temporary_scope_depth(), 0);
    assert_eq!(machine.usage().temporary_slots, 0);
    assert_eq!(machine.usage().temporary_scopes, 0);
    assert_eq!(machine.usage().frame_slots, 8);
}

#[test]
fn temporary_scope_releases_on_error_and_panic() {
    let mut machine = test_machine();
    let failed: Result<(), MachineError> =
        machine.with_temporary(5, |_machine, _range| Err(MachineError::InvalidTemporary));
    assert_eq!(failed, Err(MachineError::InvalidTemporary));
    assert_eq!(machine.temporary_len(), 0);
    assert_eq!(machine.temporary_scope_depth(), 0);
    assert_eq!(machine.usage().temporary_slots, 0);
    assert_eq!(machine.usage().temporary_scopes, 0);

    let panic_result = catch_unwind(AssertUnwindSafe(|| {
        let _ = machine.with_temporary(6, |_machine, _range| -> Result<(), MachineError> {
            panic!("simulated host unwind");
        });
    }));
    assert!(panic_result.is_err());
    assert_eq!(machine.temporary_len(), 0);
    assert_eq!(machine.temporary_scope_depth(), 0);
    assert_eq!(machine.usage().temporary_slots, 0);
    assert_eq!(machine.usage().temporary_scopes, 0);
}

#[test]
fn nested_temporary_scope_depth_has_an_exact_limit() {
    let mut machine = test_machine();
    machine
        .with_temporary(0, |machine, _| {
            machine.with_temporary(0, |machine, _| {
                machine.with_temporary(0, |machine, _| {
                    machine.with_temporary(0, |machine, _| {
                        assert_eq!(machine.temporary_scope_depth(), 4);
                        assert_eq!(
                            machine.with_temporary(0, |_machine, _| Ok(())),
                            Err(MachineError::TemporaryScopeLimit {
                                requested: 5,
                                limit: 4,
                            })
                        );
                        assert_eq!(machine.temporary_scope_depth(), 4);
                        Ok(())
                    })
                })
            })
        })
        .unwrap();
    assert_eq!(machine.temporary_scope_depth(), 0);
    assert_eq!(machine.usage(), Usage::default());
}

#[test]
fn frame_and_temporary_storage_share_one_atomic_total_budget() {
    let mut machine = test_machine();
    machine.push_frame(1, 8).unwrap();
    machine.push_frame(2, 8).unwrap();
    machine.push_frame(3, 8).unwrap();
    let before = machine.usage();

    let result = machine.with_temporary(7, |_machine, _range| Ok(()));
    assert_eq!(
        result,
        Err(MachineError::TotalSlotLimit {
            requested: 31,
            limit: 30,
        })
    );
    assert_eq!(machine.usage(), before);
    assert_eq!(machine.temporary_len(), 0);
}

#[test]
fn recursive_frames_retain_slots_until_each_return() {
    let mut machine = test_machine();
    machine.push_frame(7, 6).unwrap();
    machine.push_frame(7, 6).unwrap();
    machine.push_frame(7, 6).unwrap();
    assert_eq!(machine.frame_depth(), 3);
    assert_eq!(machine.usage().frame_slots, 18);

    let returned = machine.pop_frame().unwrap();
    assert_eq!(returned.function_id, 7);
    assert_eq!(machine.usage().frame_slots, 12);
    machine.push_frame(9, 8).unwrap();
    assert_eq!(machine.usage().frame_slots, 20);
}

#[test]
fn explicit_program_counter_and_task_stack_are_bounded() {
    let mut machine = test_machine();
    machine.push_frame(1, 1).unwrap();
    machine.set_program_counter(12).unwrap();
    machine.push_task(Task::Evaluate(4)).unwrap();
    machine.push_task(Task::Jump(12)).unwrap();
    assert_eq!(machine.task_depth(), 2);
    assert_eq!(machine.pop_task(), Ok(Task::Jump(12)));
    assert_eq!(machine.pop_task(), Ok(Task::Evaluate(4)));
    assert_eq!(machine.usage().task_entries, 0);
    assert_eq!(machine.pop_task(), Err(MachineError::EmptyTaskStack));
}

#[test]
fn frame_and_task_limit_failures_do_not_change_state() {
    let mut machine = test_machine();
    for id in 0..4 {
        machine.push_frame(id, 1).unwrap();
    }
    let before_frames = machine.usage();
    assert_eq!(machine.push_frame(5, 1), Err(MachineError::FrameLimit));
    assert_eq!(machine.usage(), before_frames);
    assert_eq!(machine.frame_depth(), 4);

    for id in 0..8 {
        machine.push_task(Task::Evaluate(id)).unwrap();
    }
    let before_tasks = machine.usage();
    assert_eq!(
        machine.push_task(Task::Return),
        Err(MachineError::TaskLimit {
            requested: 9,
            limit: 8,
        })
    );
    assert_eq!(machine.usage(), before_tasks);
    assert_eq!(machine.task_depth(), 8);
}

#[test]
fn fuel_is_preflighted_and_failed_mutations_are_atomic() {
    let mut machine = test_machine();
    machine.push_frame(1, 1).unwrap();
    machine.write_local(0, 0, Cell::I64(10), 3).unwrap();
    let fuel_before = machine.fuel_remaining();

    assert_eq!(
        machine.write_local(0, 0, Cell::I64(99), 1_000),
        Err(MachineError::FuelExhausted {
            required: 1_000,
            remaining: fuel_before,
        })
    );
    assert_eq!(machine.read_local(0, 0), Ok(Cell::I64(10)));
    assert_eq!(machine.fuel_remaining(), fuel_before);

    machine
        .with_temporary(1, |machine, range| {
            let remaining = machine.fuel_remaining();
            assert_eq!(
                machine.write_temporary(range, 0, Cell::Tag(4), remaining + 1),
                Err(MachineError::FuelExhausted {
                    required: remaining + 1,
                    remaining,
                })
            );
            assert_eq!(machine.read_temporary(range, 0), Ok(Cell::Empty));
            Ok(())
        })
        .unwrap();
}

#[test]
fn invalid_mutation_targets_do_not_consume_fuel() {
    let mut machine = test_machine();
    machine.push_frame(1, 1).unwrap();
    let before = machine.fuel_remaining();
    assert_eq!(
        machine.write_local(0, 4, Cell::I64(5), 3),
        Err(MachineError::InvalidLocal)
    );
    assert_eq!(machine.fuel_remaining(), before);
}

#[test]
fn successful_fuel_charge_precedes_a_single_mutation() {
    let mut machine = test_machine();
    machine.push_frame(1, 1).unwrap();
    let before = machine.fuel_remaining();
    machine.write_local(0, 0, Cell::I64(42), 7).unwrap();
    assert_eq!(machine.read_local(0, 0), Ok(Cell::I64(42)));
    assert_eq!(machine.fuel_remaining(), before - 7);
}

#[test]
fn loop_like_program_counter_transitions_use_no_host_recursion() {
    let mut machine = test_machine();
    machine.push_frame(1, 1).unwrap();
    let mut iterations = 0_u32;

    while iterations < 20 {
        machine.set_program_counter(iterations).unwrap();
        machine.charge(1).unwrap();
        iterations += 1;
    }

    assert_eq!(iterations, 20);
    assert_eq!(machine.fuel_remaining(), 80);
    assert_eq!(machine.frames[0].program_counter, 19);
}

#[test]
fn overlapping_frame_aggregate_copy_uses_snapshot_semantics() {
    let mut machine = test_machine();
    machine.push_frame(1, 5).unwrap();
    for (index, value) in [1, 2, 3, 4].into_iter().enumerate() {
        machine.write_local(0, index, Cell::I64(value), 0).unwrap();
    }

    machine.copy_frame_range(0, 0, 1, 3, 5).unwrap();

    assert_eq!(
        (0..4)
            .map(|index| machine.read_local(0, index).unwrap())
            .collect::<Vec<_>>(),
        [Cell::I64(1), Cell::I64(1), Cell::I64(2), Cell::I64(3)]
    );
    assert_eq!(machine.fuel_remaining(), 95);
    assert_eq!(machine.usage().temporary_slots, 0);
}

#[test]
fn callee_return_value_is_copied_before_frame_pop() {
    let mut machine = test_machine();
    machine.push_frame(1, 2).unwrap();
    machine.push_frame(2, 1).unwrap();
    machine.write_local(1, 0, Cell::I64(42), 0).unwrap();

    let returned = machine.read_local(1, 0).unwrap();
    machine.write_local(0, 1, returned, 2).unwrap();
    machine.pop_frame().unwrap();

    assert_eq!(machine.read_local(0, 1), Ok(Cell::I64(42)));
    assert_eq!(machine.frame_depth(), 1);
    assert_eq!(machine.usage().frame_slots, 2);
    assert_eq!(machine.fuel_remaining(), 98);
}

#[test]
fn vector_footprint_measures_owned_capacity_and_temporary_buffers_are_freed() {
    let mut machine = test_machine();
    machine.push_frame(1, 3).unwrap();
    machine.push_task(Task::Evaluate(0)).unwrap();

    let before = machine.vector_payload_footprint().unwrap();
    assert!(before.frame_metadata_bytes > 0);
    assert!(before.frame_local_capacity_bytes >= 3 * std::mem::size_of::<Cell>());
    assert!(before.task_capacity_bytes > 0);

    machine
        .with_temporary(5, |machine, _range| {
            let during = machine.vector_payload_footprint()?;
            assert!(during.temporary_cell_capacity_bytes >= 5 * std::mem::size_of::<Cell>());
            assert!(
                during.total_vector_payload_capacity_bytes
                    >= before.total_vector_payload_capacity_bytes
            );
            Ok(())
        })
        .unwrap();

    let after = machine.vector_payload_footprint().unwrap();
    assert_eq!(after.temporary_cell_capacity_bytes, 0);
    assert!(after.temporary_region_metadata_bytes >= before.temporary_region_metadata_bytes);
    assert!(
        after.total_vector_payload_capacity_bytes
            <= before.total_vector_payload_capacity_bytes + after.temporary_region_metadata_bytes
    );
}

#[test]
fn aggregate_storage_and_task_counters_return_to_zero_after_execution() {
    let mut machine = test_machine();
    machine.push_frame(1, 3).unwrap();
    machine.push_task(Task::Evaluate(0)).unwrap();
    machine
        .with_temporary(5, |machine, range| {
            machine.write_temporary(range, 4, Cell::I64(99), 1)?;
            Ok(())
        })
        .unwrap();
    machine.pop_task().unwrap();
    machine.pop_frame().unwrap();

    assert_eq!(machine.usage(), Usage::default());
    assert_eq!(machine.temporary_len(), 0);
}

#[test]
fn temporary_and_frame_storage_limits_are_checked_independently() {
    let mut machine = test_machine();
    machine.push_frame(1, 9).unwrap_err();
    assert_eq!(machine.usage(), Usage::default());

    let result = machine.with_temporary(13, |_machine, _range| Ok(()));
    assert_eq!(
        result,
        Err(MachineError::TemporaryLimit {
            requested: 13,
            limit: 12,
        })
    );
    assert_eq!(machine.usage(), Usage::default());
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
                assert_eq!(machine.usage(), Usage::default());
                assert_eq!(machine.frame_depth(), 0);
            }
            Workload::FrameNesting => {
                for id in 0..scenario.frames {
                    machine
                        .push_frame(id as u32, scenario.slots_per_frame)
                        .unwrap();
                }
                assert_eq!(machine.frame_depth(), scenario.frames);
                for _ in 0..scenario.frames {
                    machine.pop_frame().unwrap();
                }
                assert_eq!(machine.usage().frame_slots, 0);
            }
            Workload::RetainedCallerTemporary => {
                machine.push_frame(1, scenario.slots_per_frame).unwrap();
                machine
                    .with_temporary(scenario.slots_per_scope, |machine, outer| {
                        machine.write_temporary(outer, 0, Cell::I64(77), 0)?;
                        machine.push_frame(2, scenario.slots_per_frame)?;
                        machine.pop_frame()?;
                        assert_eq!(machine.read_temporary(outer, 0), Ok(Cell::I64(77)));
                        Ok(())
                    })
                    .unwrap();
                assert_eq!(machine.usage().temporary_slots, 0);
                assert_eq!(machine.usage().frame_slots, scenario.slots_per_frame);
            }
            Workload::NestedTemporaryScopes => {
                machine.push_frame(1, scenario.slots_per_frame).unwrap();
                machine
                    .with_temporary(scenario.slots_per_scope, |machine, outer| {
                        machine.with_temporary(scenario.slots_per_scope, |machine, middle| {
                            machine.with_temporary(scenario.slots_per_scope, |machine, inner| {
                                assert_eq!(
                                    machine.temporary_scope_depth(),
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
                assert_eq!(machine.usage().temporary_scopes, 0);
            }
            Workload::OverlappingCopy => {
                machine.push_frame(1, scenario.slots_per_frame).unwrap();
                for (slot, value) in [1, 2, 3, 4].into_iter().enumerate() {
                    machine.write_local(0, slot, Cell::I64(value), 0).unwrap();
                }
                machine
                    .copy_frame_range(0, 0, 1, scenario.copy_slots, 2)
                    .unwrap();
                assert_eq!(machine.read_local(0, 3), Ok(Cell::I64(3)));
            }
            Workload::ReturnValueCopy => {
                machine.push_frame(1, scenario.slots_per_frame).unwrap();
                machine.push_frame(2, scenario.slots_per_frame).unwrap();
                let returned = Cell::I64(42);
                machine.write_local(1, 0, returned, 0).unwrap();
                machine.write_local(0, 1, returned, 1).unwrap();
                machine.pop_frame().unwrap();
                assert_eq!(machine.read_local(0, 1), Ok(Cell::I64(42)));
            }
            Workload::RepeatedCopy => {
                machine.push_frame(1, scenario.slots_per_frame).unwrap();
                for slot in 0..scenario.copy_slots {
                    machine
                        .write_local(0, slot, Cell::I64(slot as i64 + 1), 0)
                        .unwrap();
                }
                for _ in 0..scenario.repetitions {
                    machine
                        .copy_frame_range(0, 0, 3, scenario.copy_slots, 1)
                        .unwrap();
                }
                assert_eq!(machine.read_local(0, 5), Ok(Cell::I64(3)));
            }
            Workload::LimitBoundary => {
                for id in 0..scenario.frames {
                    machine
                        .push_frame(id as u32, scenario.slots_per_frame)
                        .unwrap();
                }
                assert_eq!(machine.push_frame(99, 1), Err(MachineError::FrameLimit));
                assert_eq!(machine.frame_depth(), scenario.frames);
            }
            Workload::FuelBoundary => {
                machine.push_frame(1, scenario.slots_per_frame).unwrap();
                assert_eq!(
                    machine.write_local(0, 0, Cell::I64(9), scenario.fuel + 1),
                    Err(MachineError::FuelExhausted {
                        required: scenario.fuel + 1,
                        remaining: scenario.fuel,
                    })
                );
                assert_eq!(machine.read_local(0, 0), Ok(Cell::Empty));
                assert_eq!(machine.fuel_remaining(), scenario.fuel);
            }
            Workload::CleanupAfterFailure => {
                let failed: Result<(), MachineError> =
                    machine.with_temporary(scenario.slots_per_scope, |machine, _outer| {
                        machine.with_temporary(scenario.slots_per_scope, |_machine, _inner| {
                            Err(MachineError::InvalidTemporary)
                        })
                    });
                assert_eq!(failed, Err(MachineError::InvalidTemporary));
                assert_eq!(machine.usage().temporary_slots, 0);
                assert_eq!(machine.usage().temporary_scopes, 0);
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
                frame_depth: machine.frame_depth(),
                frame_slots: machine.usage().frame_slots,
                temporary_scope_depth: machine.temporary_scope_depth(),
                temporary_slots: machine.usage().temporary_slots,
                task_entries: machine.task_depth(),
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
fn growth_ledger_records_actual_multi_buffer_reservations() {
    use crate::v03_growth_probe::GrowthLedger;

    let mut machine = test_machine();
    machine.push_frame(1, 2).unwrap();
    machine.push_task(Task::Evaluate(1)).unwrap();
    machine
        .with_temporary(3, |machine, _range| {
            let during = machine.growth_ledger();
            assert_eq!(during.temporary_cells.reservation_calls, 1);
            assert_eq!(during.temporary_cells.requested_additional_elements, 3);
            assert!(during.temporary_cells.capacity_after_elements >= 3);
            Ok(())
        })
        .unwrap();

    let growth: GrowthLedger = machine.growth_ledger();
    assert_eq!(growth.frame_local_cells.reservation_calls, 1);
    assert_eq!(growth.frame_local_cells.requested_additional_elements, 2);
    assert!(growth.frame_local_cells.capacity_after_elements >= 2);
    assert_eq!(growth.frame_descriptors.reservation_calls, 1);
    assert_eq!(growth.task_entries.reservation_calls, 1);
    assert_eq!(growth.temporary_region_descriptors.reservation_calls, 1);
    assert!(growth.temporary_cells.capacity_growth_elements >= 3);
}

#[test]
fn capacity_snapshots_capture_peak_and_post_cleanup_multi_buffer_storage() {
    let mut machine = test_machine();
    let baseline = machine.capacity_snapshot().unwrap();

    machine.push_frame(1, 2).unwrap();
    machine.push_task(Task::Evaluate(1)).unwrap();
    machine
        .with_temporary(3, |machine, _range| {
            let during = machine.capacity_snapshot()?;
            assert!(during.frame_cell_capacity_elements >= 2);
            assert!(during.temporary_cell_capacity_elements >= 3);
            Ok(())
        })
        .unwrap();

    let peak = machine.peak_capacity_snapshot();
    assert!(peak.frame_cell_capacity_elements >= 2);
    assert!(peak.temporary_cell_capacity_elements >= 3);
    assert!(
        peak.total_vector_payload_capacity_bytes >= baseline.total_vector_payload_capacity_bytes
    );

    machine.pop_task().unwrap();
    machine.pop_frame().unwrap();
    let after = machine.capacity_snapshot().unwrap();
    assert_eq!(after.frame_cell_capacity_elements, 0);
    assert_eq!(after.temporary_cell_capacity_elements, 0);
    assert!(
        after.temporary_descriptor_capacity_elements >= peak.temporary_descriptor_capacity_elements
    );
    assert!(after.total_vector_payload_capacity_bytes < peak.total_vector_payload_capacity_bytes);
}

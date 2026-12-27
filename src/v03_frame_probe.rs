//! Test-only explicit frame-stack probe for v0.3 resource-model research.
//!
//! This models frame lifetime and aggregate-slot accounting without executing
//! DM-LANG or changing the production interpreter.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Limits {
    max_frames: usize,
    max_slots_per_frame: usize,
    max_live_frame_slots: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Frame {
    function_id: u32,
    program_counter: u32,
    slot_count: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FrameError {
    FrameLimit,
    FrameSlotLimit { requested: usize, limit: usize },
    LiveSlotLimit { requested: usize, limit: usize },
    ArithmeticOverflow,
    AllocationFailed,
    EmptyStack,
}

#[derive(Debug)]
struct FrameStack {
    frames: Vec<Frame>,
    live_slots: usize,
    limits: Limits,
}

impl FrameStack {
    fn new(limits: Limits) -> Self {
        Self {
            frames: Vec::new(),
            live_slots: 0,
            limits,
        }
    }

    fn depth(&self) -> usize {
        self.frames.len()
    }

    fn live_slots(&self) -> usize {
        self.live_slots
    }

    fn push(&mut self, frame: Frame) -> Result<(), FrameError> {
        if self.frames.len() >= self.limits.max_frames {
            return Err(FrameError::FrameLimit);
        }
        if frame.slot_count > self.limits.max_slots_per_frame {
            return Err(FrameError::FrameSlotLimit {
                requested: frame.slot_count,
                limit: self.limits.max_slots_per_frame,
            });
        }

        let next_live = self
            .live_slots
            .checked_add(frame.slot_count)
            .ok_or(FrameError::ArithmeticOverflow)?;
        if next_live > self.limits.max_live_frame_slots {
            return Err(FrameError::LiveSlotLimit {
                requested: next_live,
                limit: self.limits.max_live_frame_slots,
            });
        }

        self.frames
            .try_reserve(1)
            .map_err(|_| FrameError::AllocationFailed)?;

        // Commit point: all checks and capacity reservation have succeeded.
        self.frames.push(frame);
        self.live_slots = next_live;
        Ok(())
    }

    fn set_program_counter(&mut self, next: u32) -> Result<(), FrameError> {
        let frame = self.frames.last_mut().ok_or(FrameError::EmptyStack)?;
        frame.program_counter = next;
        Ok(())
    }

    fn pop(&mut self) -> Result<Frame, FrameError> {
        let frame = self.frames.pop().ok_or(FrameError::EmptyStack)?;
        self.live_slots -= frame.slot_count;
        Ok(frame)
    }
}

fn test_limits() -> Limits {
    Limits {
        max_frames: 3,
        max_slots_per_frame: 8,
        max_live_frame_slots: 20,
    }
}

fn frame(function_id: u32, slot_count: usize) -> Frame {
    Frame {
        function_id,
        program_counter: 0,
        slot_count,
    }
}

#[test]
fn recursive_calls_retain_caller_aggregates_until_return() {
    let mut stack = FrameStack::new(test_limits());
    stack.push(frame(1, 6)).unwrap();
    stack.push(frame(1, 6)).unwrap();
    stack.push(frame(1, 6)).unwrap();

    assert_eq!(stack.depth(), 3);
    assert_eq!(stack.live_slots(), 18);
    assert_eq!(
        stack.push(frame(1, 1)),
        Err(FrameError::FrameLimit)
    );

    let returned = stack.pop().unwrap();
    assert_eq!(returned.function_id, 1);
    assert_eq!(stack.live_slots(), 12);
    stack.push(frame(2, 8)).unwrap();
    assert_eq!(stack.live_slots(), 20);
}

#[test]
fn aggregate_frame_storage_limit_is_exact_and_failure_is_atomic() {
    let mut stack = FrameStack::new(test_limits());
    stack.push(frame(1, 8)).unwrap();
    stack.push(frame(2, 8)).unwrap();
    let before_depth = stack.depth();
    let before_slots = stack.live_slots();

    assert_eq!(
        stack.push(frame(3, 5)),
        Err(FrameError::LiveSlotLimit {
            requested: 21,
            limit: 20,
        })
    );
    assert_eq!(stack.depth(), before_depth);
    assert_eq!(stack.live_slots(), before_slots);
}

#[test]
fn per_frame_limit_is_checked_before_stack_changes() {
    let mut stack = FrameStack::new(test_limits());
    assert_eq!(
        stack.push(frame(1, 9)),
        Err(FrameError::FrameSlotLimit {
            requested: 9,
            limit: 8,
        })
    );
    assert_eq!(stack.depth(), 0);
    assert_eq!(stack.live_slots(), 0);
}

#[test]
fn popping_releases_frame_budget_for_later_calls() {
    let mut stack = FrameStack::new(test_limits());
    stack.push(frame(1, 8)).unwrap();
    stack.push(frame(2, 8)).unwrap();
    assert_eq!(stack.pop().unwrap().function_id, 2);
    stack.push(frame(3, 8)).unwrap();
    assert_eq!(stack.depth(), 2);
    assert_eq!(stack.live_slots(), 16);
}

#[test]
fn explicit_program_counter_changes_only_top_frame() {
    let mut stack = FrameStack::new(test_limits());
    stack.push(frame(1, 2)).unwrap();
    stack.push(frame(2, 3)).unwrap();
    stack.set_program_counter(17).unwrap();

    assert_eq!(stack.frames[0].program_counter, 0);
    assert_eq!(stack.frames[1].program_counter, 17);
}

#[test]
fn empty_stack_operations_are_reported() {
    let mut stack = FrameStack::new(test_limits());
    assert_eq!(stack.pop(), Err(FrameError::EmptyStack));
    assert_eq!(
        stack.set_program_counter(1),
        Err(FrameError::EmptyStack)
    );
}

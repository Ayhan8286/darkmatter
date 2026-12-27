//! Test-only unified resource ledger for v0.3 execution research.
//!
//! Tracks simultaneous frame slots, temporary slots, and interpreter tasks.
//! It intentionally models logical counts only; it is not a production
//! allocator and does not claim to prove process RSS or allocator overhead.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Limits {
    max_frame_slots: usize,
    max_temporary_slots: usize,
    max_task_entries: usize,
    max_total_slots: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ResourceError {
    FrameLimit { requested: usize, limit: usize },
    TemporaryLimit { requested: usize, limit: usize },
    TaskLimit { requested: usize, limit: usize },
    TotalSlotLimit { requested: usize, limit: usize },
    ArithmeticOverflow,
    ReleaseUnderflow,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Usage {
    frame_slots: usize,
    temporary_slots: usize,
    task_entries: usize,
}

impl Usage {
    fn total_slots(self) -> Result<usize, ResourceError> {
        self.frame_slots
            .checked_add(self.temporary_slots)
            .ok_or(ResourceError::ArithmeticOverflow)
    }
}

#[derive(Debug)]
struct ResourceLedger {
    limits: Limits,
    usage: Usage,
}

impl ResourceLedger {
    fn new(limits: Limits) -> Self {
        Self {
            limits,
            usage: Usage::default(),
        }
    }

    fn usage(&self) -> Usage {
        self.usage
    }

    fn reserve_frame_slots(&mut self, count: usize) -> Result<(), ResourceError> {
        let next = self
            .usage
            .frame_slots
            .checked_add(count)
            .ok_or(ResourceError::ArithmeticOverflow)?;
        if next > self.limits.max_frame_slots {
            return Err(ResourceError::FrameLimit {
                requested: next,
                limit: self.limits.max_frame_slots,
            });
        }
        self.check_total(next, self.usage.temporary_slots)?;
        self.usage.frame_slots = next;
        Ok(())
    }

    fn release_frame_slots(&mut self, count: usize) -> Result<(), ResourceError> {
        let next = self
            .usage
            .frame_slots
            .checked_sub(count)
            .ok_or(ResourceError::ReleaseUnderflow)?;
        self.usage.frame_slots = next;
        Ok(())
    }

    fn reserve_temporary_slots(&mut self, count: usize) -> Result<(), ResourceError> {
        let next = self
            .usage
            .temporary_slots
            .checked_add(count)
            .ok_or(ResourceError::ArithmeticOverflow)?;
        if next > self.limits.max_temporary_slots {
            return Err(ResourceError::TemporaryLimit {
                requested: next,
                limit: self.limits.max_temporary_slots,
            });
        }
        self.check_total(self.usage.frame_slots, next)?;
        self.usage.temporary_slots = next;
        Ok(())
    }

    fn release_temporary_slots(&mut self, count: usize) -> Result<(), ResourceError> {
        let next = self
            .usage
            .temporary_slots
            .checked_sub(count)
            .ok_or(ResourceError::ReleaseUnderflow)?;
        self.usage.temporary_slots = next;
        Ok(())
    }

    fn push_tasks(&mut self, count: usize) -> Result<(), ResourceError> {
        let next = self
            .usage
            .task_entries
            .checked_add(count)
            .ok_or(ResourceError::ArithmeticOverflow)?;
        if next > self.limits.max_task_entries {
            return Err(ResourceError::TaskLimit {
                requested: next,
                limit: self.limits.max_task_entries,
            });
        }
        self.usage.task_entries = next;
        Ok(())
    }

    fn pop_tasks(&mut self, count: usize) -> Result<(), ResourceError> {
        let next = self
            .usage
            .task_entries
            .checked_sub(count)
            .ok_or(ResourceError::ReleaseUnderflow)?;
        self.usage.task_entries = next;
        Ok(())
    }

    fn check_total(
        &self,
        frame_slots: usize,
        temporary_slots: usize,
    ) -> Result<(), ResourceError> {
        let requested = frame_slots
            .checked_add(temporary_slots)
            .ok_or(ResourceError::ArithmeticOverflow)?;
        if requested > self.limits.max_total_slots {
            return Err(ResourceError::TotalSlotLimit {
                requested,
                limit: self.limits.max_total_slots,
            });
        }
        Ok(())
    }
}

fn test_ledger() -> ResourceLedger {
    ResourceLedger::new(Limits {
        max_frame_slots: 24,
        max_temporary_slots: 12,
        max_task_entries: 10,
        max_total_slots: 30,
    })
}

#[test]
fn nested_temporaries_are_counted_concurrently_not_individually() {
    let mut ledger = test_ledger();
    ledger.reserve_frame_slots(18).unwrap();
    ledger.reserve_temporary_slots(6).unwrap();
    ledger.reserve_temporary_slots(6).unwrap();

    assert_eq!(
        ledger.reserve_temporary_slots(1),
        Err(ResourceError::TemporaryLimit {
            requested: 13,
            limit: 12,
        })
    );
    assert_eq!(
        ledger.usage(),
        Usage {
            frame_slots: 18,
            temporary_slots: 12,
            task_entries: 0,
        }
    );
}

#[test]
fn total_budget_catches_valid_individual_budgets_combined() {
    let mut ledger = test_ledger();
    ledger.reserve_frame_slots(24).unwrap();
    assert_eq!(
        ledger.reserve_temporary_slots(7),
        Err(ResourceError::TotalSlotLimit {
            requested: 31,
            limit: 30,
        })
    );
    assert_eq!(
        ledger.usage(),
        Usage {
            frame_slots: 24,
            temporary_slots: 0,
            task_entries: 0,
        }
    );
}

#[test]
fn releasing_a_nested_temporary_restores_capacity() {
    let mut ledger = test_ledger();
    ledger.reserve_frame_slots(20).unwrap();
    ledger.reserve_temporary_slots(10).unwrap();
    ledger.release_temporary_slots(4).unwrap();
    ledger.reserve_temporary_slots(4).unwrap();
    assert_eq!(ledger.usage().total_slots(), Ok(30));
}

#[test]
fn recursive_frame_growth_and_temporaries_share_one_total_budget() {
    let mut ledger = test_ledger();
    ledger.reserve_frame_slots(8).unwrap();
    ledger.reserve_temporary_slots(4).unwrap();
    ledger.reserve_frame_slots(10).unwrap();

    assert_eq!(
        ledger.reserve_temporary_slots(9),
        Err(ResourceError::TemporaryLimit {
            requested: 13,
            limit: 12,
        })
    );
    assert_eq!(
        ledger.usage(),
        Usage {
            frame_slots: 18,
            temporary_slots: 4,
            task_entries: 0,
        }
    );
}

#[test]
fn task_stack_has_an_independent_exact_limit() {
    let mut ledger = test_ledger();
    ledger.push_tasks(10).unwrap();
    assert_eq!(
        ledger.push_tasks(1),
        Err(ResourceError::TaskLimit {
            requested: 11,
            limit: 10,
        })
    );
    assert_eq!(ledger.usage().task_entries, 10);
    ledger.pop_tasks(3).unwrap();
    ledger.push_tasks(3).unwrap();
    assert_eq!(ledger.usage().task_entries, 10);
}

#[test]
fn failed_reservations_leave_every_counter_unchanged() {
    let mut ledger = test_ledger();
    ledger.reserve_frame_slots(24).unwrap();
    ledger.reserve_temporary_slots(6).unwrap();
    let before = ledger.usage();

    assert_eq!(
        ledger.reserve_frame_slots(1),
        Err(ResourceError::FrameLimit {
            requested: 25,
            limit: 24,
        })
    );
    assert_eq!(ledger.usage(), before);
}

#[test]
fn release_underflow_is_reported_without_wrapping() {
    let mut ledger = test_ledger();
    assert_eq!(
        ledger.release_frame_slots(1),
        Err(ResourceError::ReleaseUnderflow)
    );
    assert_eq!(
        ledger.release_temporary_slots(1),
        Err(ResourceError::ReleaseUnderflow)
    );
    assert_eq!(ledger.pop_tasks(1), Err(ResourceError::ReleaseUnderflow));
    assert_eq!(ledger.usage(), Usage::default());
}

#[test]
fn zero_sized_reservations_are_no_ops() {
    let mut ledger = test_ledger();
    ledger.reserve_frame_slots(0).unwrap();
    ledger.reserve_temporary_slots(0).unwrap();
    ledger.push_tasks(0).unwrap();
    assert_eq!(ledger.usage(), Usage::default());
}

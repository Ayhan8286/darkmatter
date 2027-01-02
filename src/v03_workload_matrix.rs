//! Shared deterministic workload definitions for comparing v0.3 storage probes.
//!
//! These scenarios are research fixtures, not normative language limits or fuel prices.
//! Both storage adapters must execute the same IDs with the same shape and outcomes.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Workload {
    EmptyBaseline,
    FrameNesting,
    RetainedCallerTemporary,
    NestedTemporaryScopes,
    OverlappingCopy,
    ReturnValueCopy,
    RepeatedCopy,
    LimitBoundary,
    FuelBoundary,
    CleanupAfterFailure,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Scenario {
    pub(crate) id: &'static str,
    pub(crate) workload: Workload,
    pub(crate) frames: usize,
    pub(crate) slots_per_frame: usize,
    pub(crate) temporary_scopes: usize,
    pub(crate) slots_per_scope: usize,
    pub(crate) copy_slots: usize,
    pub(crate) repetitions: usize,
    pub(crate) fuel: u64,
}

/// Shared fixture dimensions used by both storage models. These values only
/// make the experiments reproducible; they are not proposed DM-LANG limits.
pub(crate) const MATRIX: [Scenario; 10] = [
    Scenario {
        id: "W0",
        workload: Workload::EmptyBaseline,
        frames: 0,
        slots_per_frame: 0,
        temporary_scopes: 0,
        slots_per_scope: 0,
        copy_slots: 0,
        repetitions: 0,
        fuel: 100,
    },
    Scenario {
        id: "W1",
        workload: Workload::FrameNesting,
        frames: 4,
        slots_per_frame: 2,
        temporary_scopes: 0,
        slots_per_scope: 0,
        copy_slots: 0,
        repetitions: 1,
        fuel: 100,
    },
    Scenario {
        id: "W2",
        workload: Workload::RetainedCallerTemporary,
        frames: 2,
        slots_per_frame: 2,
        temporary_scopes: 1,
        slots_per_scope: 2,
        copy_slots: 0,
        repetitions: 1,
        fuel: 100,
    },
    Scenario {
        id: "W3",
        workload: Workload::NestedTemporaryScopes,
        frames: 1,
        slots_per_frame: 1,
        temporary_scopes: 3,
        slots_per_scope: 1,
        copy_slots: 0,
        repetitions: 1,
        fuel: 100,
    },
    Scenario {
        id: "W4",
        workload: Workload::OverlappingCopy,
        frames: 1,
        slots_per_frame: 5,
        temporary_scopes: 1,
        slots_per_scope: 3,
        copy_slots: 3,
        repetitions: 1,
        fuel: 10,
    },
    Scenario {
        id: "W5",
        workload: Workload::ReturnValueCopy,
        frames: 2,
        slots_per_frame: 2,
        temporary_scopes: 0,
        slots_per_scope: 0,
        copy_slots: 1,
        repetitions: 1,
        fuel: 10,
    },
    Scenario {
        id: "W6",
        workload: Workload::RepeatedCopy,
        frames: 1,
        slots_per_frame: 6,
        temporary_scopes: 1,
        slots_per_scope: 3,
        copy_slots: 3,
        repetitions: 8,
        fuel: 80,
    },
    Scenario {
        id: "W7",
        workload: Workload::LimitBoundary,
        frames: 4,
        slots_per_frame: 1,
        temporary_scopes: 0,
        slots_per_scope: 0,
        copy_slots: 0,
        repetitions: 1,
        fuel: 100,
    },
    Scenario {
        id: "W8",
        workload: Workload::FuelBoundary,
        frames: 1,
        slots_per_frame: 1,
        temporary_scopes: 0,
        slots_per_scope: 0,
        copy_slots: 0,
        repetitions: 1,
        fuel: 2,
    },
    Scenario {
        id: "W9",
        workload: Workload::CleanupAfterFailure,
        frames: 0,
        slots_per_frame: 0,
        temporary_scopes: 2,
        slots_per_scope: 2,
        copy_slots: 0,
        repetitions: 1,
        fuel: 100,
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matrix_has_unique_ordered_ids_and_all_ten_workload_families() {
        let expected = ["W0", "W1", "W2", "W3", "W4", "W5", "W6", "W7", "W8", "W9"];
        assert_eq!(MATRIX.map(|scenario| scenario.id), expected);
        assert_eq!(MATRIX[0].workload, Workload::EmptyBaseline);
        assert_eq!(MATRIX[9].workload, Workload::CleanupAfterFailure);
        assert!(MATRIX.iter().all(|scenario| scenario.frames <= 4));
        assert!(MATRIX.iter().all(|scenario| scenario.temporary_scopes <= 3));
    }
}

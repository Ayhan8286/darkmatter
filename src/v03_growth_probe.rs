//! Fixed-size allocation-growth counters shared by the v0.3 research probes.
//!
//! This instrumentation records requested reservation sizes and actual Vec
//! capacity changes without allocating an event log. It is test-only evidence,
//! not a production memory-accounting contract.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum GrowthClass {
    FrameDescriptors,
    FrameLocalCells,
    TaskEntries,
    TemporaryRegionDescriptors,
    TemporaryCells,
    FlatArenaCells,
    TemporaryScopeDescriptors,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct GrowthCounter {
    pub(crate) reservation_calls: usize,
    pub(crate) requested_additional_elements: usize,
    pub(crate) capacity_before_elements: usize,
    pub(crate) capacity_after_elements: usize,
    pub(crate) capacity_growth_elements: usize,
    pub(crate) peak_capacity_elements: usize,
}

impl GrowthCounter {
    fn record(&mut self, before: usize, requested: usize, after: usize) -> Result<(), ()> {
        self.reservation_calls = self.reservation_calls.checked_add(1).ok_or(())?;
        self.requested_additional_elements = self
            .requested_additional_elements
            .checked_add(requested)
            .ok_or(())?;
        self.capacity_before_elements = self
            .capacity_before_elements
            .checked_add(before)
            .ok_or(())?;
        self.capacity_after_elements = self.capacity_after_elements.checked_add(after).ok_or(())?;
        self.capacity_growth_elements = self
            .capacity_growth_elements
            .checked_add(after.saturating_sub(before))
            .ok_or(())?;
        self.peak_capacity_elements = self.peak_capacity_elements.max(after);
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct GrowthLedger {
    pub(crate) frame_descriptors: GrowthCounter,
    pub(crate) frame_local_cells: GrowthCounter,
    pub(crate) task_entries: GrowthCounter,
    pub(crate) temporary_region_descriptors: GrowthCounter,
    pub(crate) temporary_cells: GrowthCounter,
    pub(crate) flat_arena_cells: GrowthCounter,
    pub(crate) temporary_scope_descriptors: GrowthCounter,
}

impl GrowthLedger {
    pub(crate) fn record(
        &mut self,
        class: GrowthClass,
        before: usize,
        requested: usize,
        after: usize,
    ) {
        let counter = match class {
            GrowthClass::FrameDescriptors => &mut self.frame_descriptors,
            GrowthClass::FrameLocalCells => &mut self.frame_local_cells,
            GrowthClass::TaskEntries => &mut self.task_entries,
            GrowthClass::TemporaryRegionDescriptors => &mut self.temporary_region_descriptors,
            GrowthClass::TemporaryCells => &mut self.temporary_cells,
            GrowthClass::FlatArenaCells => &mut self.flat_arena_cells,
            GrowthClass::TemporaryScopeDescriptors => &mut self.temporary_scope_descriptors,
        };
        counter
            .record(before, requested, after)
            .expect("research allocation-growth counter overflow");
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct CapacitySnapshot {
    pub(crate) frame_descriptor_capacity_elements: usize,
    pub(crate) frame_cell_capacity_elements: usize,
    pub(crate) temporary_descriptor_capacity_elements: usize,
    pub(crate) temporary_cell_capacity_elements: usize,
    pub(crate) task_capacity_elements: usize,
    pub(crate) shared_cell_arena_capacity_elements: usize,
    pub(crate) total_cell_capacity_elements: usize,
    pub(crate) total_vector_payload_capacity_bytes: usize,
}

impl CapacitySnapshot {
    pub(crate) fn merge_high_water(self, other: Self) -> Self {
        Self {
            frame_descriptor_capacity_elements: self
                .frame_descriptor_capacity_elements
                .max(other.frame_descriptor_capacity_elements),
            frame_cell_capacity_elements: self
                .frame_cell_capacity_elements
                .max(other.frame_cell_capacity_elements),
            temporary_descriptor_capacity_elements: self
                .temporary_descriptor_capacity_elements
                .max(other.temporary_descriptor_capacity_elements),
            temporary_cell_capacity_elements: self
                .temporary_cell_capacity_elements
                .max(other.temporary_cell_capacity_elements),
            task_capacity_elements: self
                .task_capacity_elements
                .max(other.task_capacity_elements),
            shared_cell_arena_capacity_elements: self
                .shared_cell_arena_capacity_elements
                .max(other.shared_cell_arena_capacity_elements),
            total_cell_capacity_elements: self
                .total_cell_capacity_elements
                .max(other.total_cell_capacity_elements),
            total_vector_payload_capacity_bytes: self
                .total_vector_payload_capacity_bytes
                .max(other.total_vector_payload_capacity_bytes),
        }
    }
}

/// Logical live-storage counts captured alongside each capacity report.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct LogicalSnapshot {
    pub(crate) frame_depth: usize,
    pub(crate) frame_slots: usize,
    pub(crate) temporary_scope_depth: usize,
    pub(crate) temporary_slots: usize,
    pub(crate) task_entries: usize,
}

impl LogicalSnapshot {
    pub(crate) fn merge_high_water(self, other: Self) -> Self {
        Self {
            frame_depth: self.frame_depth.max(other.frame_depth),
            frame_slots: self.frame_slots.max(other.frame_slots),
            temporary_scope_depth: self.temporary_scope_depth.max(other.temporary_scope_depth),
            temporary_slots: self.temporary_slots.max(other.temporary_slots),
            task_entries: self.task_entries.max(other.task_entries),
        }
    }
}

/// Fixed-size per-scenario evidence. The report itself does not allocate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ScenarioReport {
    pub(crate) scenario_id: &'static str,
    pub(crate) baseline: CapacitySnapshot,
    pub(crate) high_water: CapacitySnapshot,
    pub(crate) post_cleanup: CapacitySnapshot,
    pub(crate) growth: GrowthLedger,
    pub(crate) logical_high_water: LogicalSnapshot,
    pub(crate) logical_post_cleanup: LogicalSnapshot,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_requested_reservations_and_actual_capacity_growth() {
        let mut ledger = GrowthLedger::default();
        ledger.record(GrowthClass::FrameDescriptors, 0, 1, 4);
        ledger.record(GrowthClass::FrameDescriptors, 4, 1, 4);
        assert_eq!(
            ledger.frame_descriptors,
            GrowthCounter {
                reservation_calls: 2,
                requested_additional_elements: 2,
                capacity_before_elements: 4,
                capacity_after_elements: 8,
                capacity_growth_elements: 4,
                peak_capacity_elements: 4,
            }
        );
    }
}

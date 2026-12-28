#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(crate) struct PagerWindow {
    first_slot: isize,
    slot_count: usize,
}

impl PagerWindow {
    pub(crate) fn centered_window(center_slot: isize, buffer: usize, roster_length: usize) -> Self {
        let wanted_count = buffer.saturating_mul(2).saturating_add(1);
        let slot_count = wanted_count.min(roster_length);
        let half_count = isize::try_from(slot_count / 2).unwrap_or(0);
        let first_slot = center_slot.saturating_sub(half_count);
        Self {
            first_slot,
            slot_count,
        }
    }

    pub(crate) fn first_slot(&self) -> isize {
        self.first_slot
    }

    pub(crate) fn resolve_center_slot(&self) -> isize {
        let half_count = isize::try_from(self.slot_count / 2).unwrap_or(0);
        self.first_slot.saturating_add(half_count)
    }

    pub(crate) fn slot_count(&self) -> usize {
        self.slot_count
    }

    pub(crate) fn extend_forward(&self, addition_count: usize, roster_length: usize) -> Self {
        let room = roster_length.saturating_sub(self.slot_count);
        let additional_count = addition_count.min(room);
        Self {
            first_slot: self.first_slot,
            slot_count: self.slot_count.saturating_add(additional_count),
        }
    }

    pub(crate) fn extend_backward(&self, addition_count: usize, roster_length: usize) -> Self {
        let room = roster_length.saturating_sub(self.slot_count);
        let additional_count = addition_count.min(room);
        let added_slots = isize::try_from(additional_count).unwrap_or(0);
        Self {
            first_slot: self.first_slot.saturating_sub(added_slots),
            slot_count: self.slot_count.saturating_add(additional_count),
        }
    }

    pub(crate) fn resolve_slot(&self, offset: usize) -> isize {
        let offset_slots = isize::try_from(offset).unwrap_or(0);
        self.first_slot.saturating_add(offset_slots)
    }

    pub(crate) fn resolve_nearest_slot(&self, unit_index: usize, roster_length: usize) -> isize {
        let center_slot = self.resolve_center_slot();
        let center_unit_index = RosterSlot::unit_index(center_slot, roster_length);
        let center_unit_index = center_unit_index.unwrap_or(unit_index);
        let roster_span = isize::try_from(roster_length).unwrap_or(1).max(1);
        let target_index = isize::try_from(unit_index).unwrap_or(0);
        let center_index = isize::try_from(center_unit_index).unwrap_or(0);
        let forward_distance = (target_index - center_index).rem_euclid(roster_span);
        let shortest_distance = if forward_distance > roster_span / 2 {
            forward_distance - roster_span
        } else {
            forward_distance
        };
        center_slot.saturating_add(shortest_distance)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(crate) struct RosterSlot;

impl RosterSlot {
    pub(crate) fn unit_index(slot: isize, roster_length: usize) -> Option<usize> {
        let roster_span = isize::try_from(roster_length).unwrap_or(isize::MAX);
        slot.checked_rem_euclid(roster_span)
            .map(isize::unsigned_abs)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd, Default)]
pub(crate) struct PagerAnchor {
    slot: isize,
    top_offset: f64,
}

impl From<(isize, f64)> for PagerAnchor {
    fn from((slot, top_offset): (isize, f64)) -> Self {
        Self { slot, top_offset }
    }
}

impl PagerAnchor {
    pub(crate) fn aligned_card(slot: isize) -> Self {
        Self {
            slot,
            top_offset: 0.0,
        }
    }

    pub(crate) fn slot(&self) -> isize {
        self.slot
    }

    pub(crate) fn top_offset(&self) -> f64 {
        self.top_offset
    }
}

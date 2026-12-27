#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(crate) struct PagerWindow {
    first_slot: isize,
    slot_count: usize,
}

impl PagerWindow {
    pub(crate) fn centered_on(center_slot: isize, buffer: usize, roster_len: usize) -> Self {
        let wanted_count = buffer.saturating_mul(2).saturating_add(1);
        let slot_count = wanted_count.min(roster_len);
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

    pub(crate) fn center_slot(&self) -> isize {
        let half_count = isize::try_from(self.slot_count / 2).unwrap_or(0);
        self.first_slot.saturating_add(half_count)
    }

    pub(crate) fn slot_count(&self) -> usize {
        self.slot_count
    }

    pub(crate) fn extended_forward(&self, additional: usize, roster_len: usize) -> Self {
        let room = roster_len.saturating_sub(self.slot_count);
        let additional_count = additional.min(room);
        Self {
            first_slot: self.first_slot,
            slot_count: self.slot_count.saturating_add(additional_count),
        }
    }

    pub(crate) fn extended_backward(&self, additional: usize, roster_len: usize) -> Self {
        let room = roster_len.saturating_sub(self.slot_count);
        let additional_count = additional.min(room);
        let added_slots = isize::try_from(additional_count).unwrap_or(0);
        Self {
            first_slot: self.first_slot.saturating_sub(added_slots),
            slot_count: self.slot_count.saturating_add(additional_count),
        }
    }

    pub(crate) fn slot_at(&self, offset: usize) -> isize {
        let offset_slots = isize::try_from(offset).unwrap_or(0);
        self.first_slot.saturating_add(offset_slots)
    }

    pub(crate) fn find_nearest_slot(&self, unit_index: usize, roster_len: usize) -> isize {
        let center_slot = self.center_slot();
        let Some(center_unit_index) = RosterSlot::unit_index(center_slot, roster_len) else {
            return center_slot;
        };
        let roster_span = isize::try_from(roster_len).unwrap_or(1).max(1);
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
    pub(crate) fn unit_index(slot: isize, roster_len: usize) -> Option<usize> {
        let roster_span = isize::try_from(roster_len).ok().filter(|span| *span > 0)?;
        let roster_slot = slot.rem_euclid(roster_span);
        usize::try_from(roster_slot).ok()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd, Default)]
pub(crate) struct PagerAnchor {
    slot: isize,
    offset_from_top: f64,
}

impl From<(isize, f64)> for PagerAnchor {
    fn from((slot, offset_from_top): (isize, f64)) -> Self {
        Self {
            slot,
            offset_from_top,
        }
    }
}

impl PagerAnchor {
    pub(crate) fn aligned(slot: isize) -> Self {
        Self {
            slot,
            offset_from_top: 0.0,
        }
    }

    pub(crate) fn slot(&self) -> isize {
        self.slot
    }

    pub(crate) fn offset_from_top(&self) -> f64 {
        self.offset_from_top
    }
}

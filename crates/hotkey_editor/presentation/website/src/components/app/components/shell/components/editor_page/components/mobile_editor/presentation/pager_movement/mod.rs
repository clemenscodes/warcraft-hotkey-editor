use hotkey_editor_application::identity::ObjectIdentity;
use hotkey_editor_application::race::Race;

const LAPTOP_PAGE_UNIT_COUNT: usize = 2;
const NARROW_PAGE_UNIT_COUNT: usize = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(super) struct PagerMovement {
    page_unit_count: usize,
}

impl From<bool> for PagerMovement {
    fn from(laptop_state: bool) -> Self {
        let page_unit_count = if laptop_state {
            LAPTOP_PAGE_UNIT_COUNT
        } else {
            NARROW_PAGE_UNIT_COUNT
        };
        Self { page_unit_count }
    }
}

impl PagerMovement {
    fn compose_page_starts(&self, races: &[Race]) -> Vec<usize> {
        let mut starts = Vec::new();
        let mut page_units = 0;
        let mut previous_race = None;
        for (unit_index, race) in races.iter().enumerate() {
            let race_change = previous_race.is_some_and(|earlier_race| earlier_race != *race);
            if page_units == 0 || page_units == self.page_unit_count || race_change {
                starts.push(unit_index);
                page_units = 0;
            }
            page_units += 1;
            previous_race = Some(*race);
        }
        starts
    }

    pub(super) fn page_count(&self, races: &[Race]) -> usize {
        self.compose_page_starts(races).len()
    }

    pub(super) fn resolve_page_index(&self, unit_index: usize, races: &[Race]) -> usize {
        let starts = self.compose_page_starts(races);
        starts
            .iter()
            .rposition(|first_index| *first_index <= unit_index)
            .unwrap_or(0)
    }

    pub(super) fn resolve_first_unit(&self, page_index: usize, races: &[Race]) -> usize {
        let starts = self.compose_page_starts(races);
        starts.get(page_index).copied().unwrap_or(0)
    }

    pub(super) fn list_page_units(
        &self,
        page_index: usize,
        roster: &[ObjectIdentity],
        races: &[Race],
    ) -> Vec<ObjectIdentity> {
        let starts = self.compose_page_starts(races);
        let first_unit = starts.get(page_index).copied().unwrap_or(roster.len());
        let last_index = starts.get(page_index + 1).copied().unwrap_or(roster.len());
        roster
            .iter()
            .skip(first_unit)
            .take(last_index - first_unit)
            .copied()
            .collect()
    }
}

use warcraft_core_identity::ObjectIdentity;
use warcraft_core_race::Race;

const LAPTOP_UNITS_PER_PAGE: usize = 2;
const NARROW_UNITS_PER_PAGE: usize = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(super) struct PagerPaging {
    units_per_page: usize,
}

impl From<bool> for PagerPaging {
    fn from(is_laptop: bool) -> Self {
        let units_per_page = if is_laptop {
            LAPTOP_UNITS_PER_PAGE
        } else {
            NARROW_UNITS_PER_PAGE
        };
        Self { units_per_page }
    }
}

impl PagerPaging {
    fn page_starts(&self, races: &[Race]) -> Vec<usize> {
        let mut starts = Vec::new();
        let mut units_on_page = 0;
        let mut previous_race = None;
        for (unit_index, race) in races.iter().enumerate() {
            let race_change = previous_race.is_some_and(|previous| previous != *race);
            if units_on_page == 0 || units_on_page == self.units_per_page || race_change {
                starts.push(unit_index);
                units_on_page = 0;
            }
            units_on_page += 1;
            previous_race = Some(*race);
        }
        starts
    }

    pub(super) fn page_count(&self, races: &[Race]) -> usize {
        self.page_starts(races).len()
    }

    pub(super) fn find_page(&self, unit_index: usize, races: &[Race]) -> usize {
        let starts = self.page_starts(races);
        starts
            .iter()
            .rposition(|first_index| *first_index <= unit_index)
            .unwrap_or(0)
    }

    pub(super) fn find_first_unit(&self, page_index: usize, races: &[Race]) -> usize {
        let starts = self.page_starts(races);
        starts.get(page_index).copied().unwrap_or(0)
    }

    pub(super) fn list_page_units(
        &self,
        page_index: usize,
        roster: &[ObjectIdentity],
        races: &[Race],
    ) -> Vec<ObjectIdentity> {
        let starts = self.page_starts(races);
        let Some(first_unit) = starts.get(page_index).copied() else {
            return Vec::new();
        };
        let last_index = starts.get(page_index + 1).copied().unwrap_or(roster.len());
        roster
            .iter()
            .skip(first_unit)
            .take(last_index - first_unit)
            .copied()
            .collect()
    }
}

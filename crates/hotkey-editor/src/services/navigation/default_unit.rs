use warcraft_api::{CatalogVisibility, SearchField, UnitModeSelection};
use warcraft_api::{Race, WarcraftObjectId};
use warcraft_api::{UnitListing, UnitListingRequest};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DefaultUnitRequest {
    race: Race,
    modes: UnitModeSelection,
}

impl From<(Race, UnitModeSelection)> for DefaultUnitRequest {
    fn from((race, modes): (Race, UnitModeSelection)) -> Self {
        Self { race, modes }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct DefaultUnit {
    unit_id: Option<WarcraftObjectId>,
}

impl DefaultUnit {
    pub fn unit_id(&self) -> Option<WarcraftObjectId> {
        self.unit_id
    }
}

impl From<&DefaultUnitRequest> for DefaultUnit {
    fn from(request: &DefaultUnitRequest) -> Self {
        let empty_query = String::new();
        let visibility = CatalogVisibility::default();
        let listing_request = UnitListingRequest::new(
            request.race,
            request.modes,
            empty_query,
            SearchField::UnitName,
            visibility,
        );
        let listing = UnitListing::from(&listing_request);
        let first_result = listing.first_result();
        let unit_id = first_result.map(|entry| entry.unit_id());
        Self { unit_id }
    }
}

#[cfg(test)]
mod tests {
    use super::DefaultUnit;
    use super::DefaultUnitRequest;
    use warcraft_api::{Race, UnitMode, UnitModeSelection};

    #[test]
    fn every_race_has_a_default_melee_unit() {
        let melee = UnitModeSelection::only(UnitMode::Melee);
        for race in [
            Race::Human,
            Race::Orc,
            Race::Nightelf,
            Race::Undead,
            Race::Neutral,
        ] {
            let request = DefaultUnitRequest::from((race, melee));
            let default_unit = DefaultUnit::from(&request);
            assert!(
                default_unit.unit_id().is_some(),
                "{race:?} must have a unit to land on when it is selected"
            );
        }
    }

    #[test]
    fn a_selection_admitting_no_mode_lands_nowhere() {
        let neither = UnitModeSelection {
            melee: false,
            campaign: false,
        };
        let request = DefaultUnitRequest::from((Race::Human, neither));
        let default_unit = DefaultUnit::from(&request);
        assert!(
            default_unit.unit_id().is_none(),
            "a browse that lists nothing has nothing to land on"
        );
    }
}

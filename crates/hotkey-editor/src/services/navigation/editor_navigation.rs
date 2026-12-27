use super::default_unit::DefaultUnit;
use super::default_unit::DefaultUnitRequest;
use std::str::FromStr;
use warcraft_api::UnitModeSelection;
use warcraft_api::WarcraftApi;
use warcraft_api::{Race, WarcraftObjectId};

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct DecodedEditorNavigation {
    race: Race,
    unit_modes: UnitModeSelection,
    selected_unit_id: Option<WarcraftObjectId>,
    search_query: String,
}

impl From<(Race, UnitModeSelection, Option<WarcraftObjectId>, String)> for DecodedEditorNavigation {
    fn from(
        (race, unit_modes, selected_unit_id, search_query): (
            Race,
            UnitModeSelection,
            Option<WarcraftObjectId>,
            String,
        ),
    ) -> Self {
        Self {
            race,
            unit_modes,
            selected_unit_id,
            search_query,
        }
    }
}

impl DecodedEditorNavigation {
    pub fn race(&self) -> Race {
        self.race
    }

    pub fn unit_modes(&self) -> UnitModeSelection {
        self.unit_modes
    }

    pub fn selected_unit_id(&self) -> Option<WarcraftObjectId> {
        self.selected_unit_id
    }

    pub fn search_query(&self) -> &str {
        &self.search_query
    }

    pub fn decode(
        race: Option<&str>,
        mode: Option<&str>,
        unit: Option<&str>,
        query: Option<&str>,
    ) -> Self {
        let api = WarcraftApi::default();
        let race_param = race.unwrap_or_default();
        let race = Race::try_from(race_param).unwrap_or(Race::Human);
        let mode_param = mode.unwrap_or_default();
        let unit_modes = UnitModeSelection::from_str(mode_param).unwrap_or_default();
        let unit_param = unit.unwrap_or_default();
        let selected_unit_id = if unit_param.is_empty() {
            let default_unit_request = DefaultUnitRequest::from((race, unit_modes));
            let default_unit = DefaultUnit::from(&default_unit_request);
            default_unit.unit_id()
        } else {
            api.resolve(unit_param)
        };
        let search_query = query.unwrap_or_default().to_string();
        Self {
            race,
            unit_modes,
            selected_unit_id,
            search_query,
        }
    }
}

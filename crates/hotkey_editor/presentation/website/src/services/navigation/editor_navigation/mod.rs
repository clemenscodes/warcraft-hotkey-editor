use hotkey_editor_application::game_reference::GameReference;
use std::str::FromStr;
use warcraft_application::unit::default_unit::{DefaultUnit, DefaultUnitQuery};
use warcraft_application::unit::filter::mode_selection::ModeSelection;
use warcraft_core_identity::ObjectIdentity;
use warcraft_core_race::Race;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct DecodedEditorNavigation {
    race: Race,
    unit_modes: ModeSelection,
    selected_unit_identity: Option<ObjectIdentity>,
    search_query: String,
}

impl From<(Race, ModeSelection, Option<ObjectIdentity>, String)> for DecodedEditorNavigation {
    fn from(
        (race, unit_modes, selected_unit_identity, search_query): (
            Race,
            ModeSelection,
            Option<ObjectIdentity>,
            String,
        ),
    ) -> Self {
        Self {
            race,
            unit_modes,
            selected_unit_identity,
            search_query,
        }
    }
}

impl DecodedEditorNavigation {
    pub fn race(&self) -> Race {
        self.race
    }

    pub fn unit_modes(&self) -> ModeSelection {
        self.unit_modes
    }

    pub fn selected_unit_identity(&self) -> Option<ObjectIdentity> {
        self.selected_unit_identity
    }

    pub fn search_query(&self) -> &str {
        &self.search_query
    }

    pub fn decode(
        game_reference: &GameReference,
        race: Option<&str>,
        mode: Option<&str>,
        unit: Option<&str>,
        query: Option<&str>,
    ) -> Self {
        let catalog = game_reference.catalog();
        let race_parameter = race.unwrap_or_default();
        let race = Race::try_from(race_parameter).unwrap_or(Race::Human);
        let mode_parameter = mode.unwrap_or_default();
        let unit_modes = ModeSelection::from_str(mode_parameter).unwrap_or_default();
        let unit_parameter = unit.unwrap_or_default();
        let selected_unit_identity = if unit_parameter.is_empty() {
            let default_query = DefaultUnitQuery::from((race, unit_modes));
            let default_unit = DefaultUnit::from((catalog, default_query));
            default_unit.maybe_entry().map(|entry| entry.identity())
        } else {
            catalog.maybe_identity(unit_parameter)
        };
        let search_query = query.unwrap_or_default().to_string();
        Self {
            race,
            unit_modes,
            selected_unit_identity,
            search_query,
        }
    }
}

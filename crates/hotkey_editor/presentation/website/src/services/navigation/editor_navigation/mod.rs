use crate::services::editor::model::EditorModel;
use domain_driven_design_application::query::SynchronousQueryHandler;
use hotkey_editor_application::game::query::{DefaultUnitQuery, IdentityQuery};
use hotkey_editor_application::identity::ObjectIdentity;
use hotkey_editor_application::race::Race;
use hotkey_editor_application::unit::mode::selection::ModeSelection;
use std::str::FromStr;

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
        editor_model: &EditorModel,
        race: Option<&str>,
        mode: Option<&str>,
        unit: Option<&str>,
        query: Option<&str>,
    ) -> Self {
        let game_guide = editor_model.game_guide();
        let race_parameter = race.unwrap_or_default();
        let race = Race::try_from(race_parameter).unwrap_or(Race::Human);
        let mode_parameter = mode.unwrap_or_default();
        let unit_modes = ModeSelection::from_str(mode_parameter).unwrap_or_default();
        let unit_parameter = unit.unwrap_or_default();
        let selected_unit_identity = if unit_parameter.is_empty() {
            game_guide.resolve_query(DefaultUnitQuery {
                race,
                modes: unit_modes,
            })
        } else {
            {
                let text = String::from(unit_parameter);
                game_guide.resolve_query(IdentityQuery { text })
            }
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

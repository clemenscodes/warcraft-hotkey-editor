use super::model::RaceTabsModel;
use dioxus::prelude::{EventHandler, KeyboardEvent, MouseEvent};
use hotkey_editor_application::race::Race;

pub(super) struct RaceTabsPresentation {
    pub(super) tabs: Vec<RaceTabItem>,
}

pub(super) struct RaceTabItem {
    pub(super) race: Race,
    pub(super) activity: bool,
    pub(super) label: String,
    pub(super) click_handler: EventHandler<MouseEvent>,
    pub(super) key_press_handler: EventHandler<KeyboardEvent>,
}

impl From<(Race, Race, EventHandler<Race>)> for RaceTabItem {
    fn from((race, current_race, select_handler): (Race, Race, EventHandler<Race>)) -> Self {
        let activity = race == current_race;
        let label = race.to_string();
        let click_handler = EventHandler::new(move |_event: MouseEvent| {
            select_handler.call(race);
        });
        let key_press_handler = EventHandler::new(move |event: KeyboardEvent| {
            let key = event.key();
            let key_value = key.to_string();
            let space_key_state = key_value == " ";
            let enter_key_state = key_value == "Enter";
            if space_key_state || enter_key_state {
                event.prevent_default();
                select_handler.call(race);
            }
        });
        Self {
            race,
            activity,
            label,
            click_handler,
            key_press_handler,
        }
    }
}

impl From<&RaceTabsModel> for RaceTabsPresentation {
    fn from(model: &RaceTabsModel) -> Self {
        let current_race = model.active_race;
        let select_handler = model.select_handler;
        let all_races = Race::RACES;
        let tabs = all_races
            .iter()
            .map(|race| RaceTabItem::from((*race, current_race, select_handler)))
            .collect();
        Self { tabs }
    }
}

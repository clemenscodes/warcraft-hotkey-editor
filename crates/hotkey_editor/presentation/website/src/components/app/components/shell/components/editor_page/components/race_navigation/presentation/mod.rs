use crate::services::editor::state::context::use_editor_state;
use crate::services::navigation::context::use_view_navigation;
use dioxus::prelude::{EventHandler, KeyboardEvent, MouseEvent, ReadableExt};
use hotkey_editor_application::race::Race;

pub(super) struct RaceNavigationItem {
    pub(super) key: String,
    pub(super) race: Race,
    pub(super) label: String,
    pub(super) activity: bool,
    pub(super) click_handler: EventHandler<MouseEvent>,
    pub(super) key_press_handler: EventHandler<KeyboardEvent>,
}

pub(super) fn use_mobile_race_navigation_items() -> Vec<RaceNavigationItem> {
    let navigation = use_view_navigation();
    let editor = use_editor_state();
    let active_race = navigation.active_race();
    let selected_slot = editor.selected_slot();
    let current_race = *active_race.read();
    let select_handler = EventHandler::new(move |race: Race| {
        navigation.select_race(race, selected_slot);
    });
    Race::RACES
        .into_iter()
        .map(|race| {
            let activity = race == current_race;
            let click_handler = EventHandler::new(move |_event: MouseEvent| {
                select_handler.call(race);
            });
            let key_press_handler = EventHandler::new(move |event: KeyboardEvent| {
                let key = event.key().to_string();
                if key == "Enter" || key == " " {
                    event.prevent_default();
                    select_handler.call(race);
                }
            });
            RaceNavigationItem {
                key: race.slug().to_owned(),
                race,
                label: race.to_string(),
                activity,
                click_handler,
                key_press_handler,
            }
        })
        .collect()
}

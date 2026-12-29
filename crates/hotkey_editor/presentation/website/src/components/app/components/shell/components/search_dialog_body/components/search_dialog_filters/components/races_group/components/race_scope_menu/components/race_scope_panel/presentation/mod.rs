use std::collections::BTreeSet;

use crate::services::editor::state::context::use_editor_state;
use dioxus::prelude::{EventHandler, KeyboardEvent, MouseEvent, ReadableExt, WritableExt};
use hotkey_editor_application::race::Race;
use hotkey_editor_application::unit::RaceSelection;

pub(super) struct RaceBannerChoice {
    pub(super) key: String,
    pub(super) race: Race,
    pub(super) label: String,
    pub(super) activity: bool,
    pub(super) click_handler: EventHandler<MouseEvent>,
    pub(super) key_press_handler: EventHandler<KeyboardEvent>,
}

pub(super) fn use_race_scope_panel() -> Vec<RaceBannerChoice> {
    let editor = use_editor_state();
    let scope_signal = editor.search_race_scope();
    let current_scope = scope_signal.read().clone();
    Race::RACES
        .into_iter()
        .map(|race| {
            let activity = current_scope.has_race(Some(race));
            let toggle = move || {
                let mut scope_signal = scope_signal;
                let scope = scope_signal.peek().clone();
                let mut races: BTreeSet<Race> = match &scope {
                    RaceSelection::EveryRace => Race::RACES.into_iter().collect(),
                    RaceSelection::Races { races } => races.clone(),
                };
                let previous_presence = races.contains(&race);
                if previous_presence {
                    races.remove(&race);
                } else {
                    races.insert(race);
                }
                if races.is_empty() {
                    return;
                }
                let total = Race::RACES.len();
                let next_state = if races.len() == total {
                    RaceSelection::EveryRace
                } else {
                    RaceSelection::Races { races }
                };
                scope_signal.set(next_state);
            };
            let click_handler = EventHandler::new(move |_event: MouseEvent| {
                toggle();
            });
            let key_press_handler = EventHandler::new(move |event: KeyboardEvent| {
                let key = event.key().to_string();
                if key == "Enter" || key == " " {
                    event.prevent_default();
                    toggle();
                }
            });
            RaceBannerChoice {
                key: race.slug().to_owned(),
                race,
                label: format!("{race}"),
                activity,
                click_handler,
                key_press_handler,
            }
        })
        .collect()
}

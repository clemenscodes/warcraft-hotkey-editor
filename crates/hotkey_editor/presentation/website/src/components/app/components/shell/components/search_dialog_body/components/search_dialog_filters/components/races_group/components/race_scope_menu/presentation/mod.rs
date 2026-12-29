use crate::components::app::components::shell::components::exit_presence::use_exit_presence;
use crate::services::editor::state::context::use_editor_state;
use dioxus::prelude::{EventHandler, MouseEvent, ReadableExt};
use hotkey_editor_application::race::Race;
use hotkey_editor_application::unit::RaceSelection;

pub(super) struct RaceScopeMenuPresentation {
    pub(super) summary: String,
    pub(super) open_state: bool,
    pub(super) mount_state: bool,
    pub(super) departure_state: bool,
    pub(super) toggle: EventHandler<MouseEvent>,
    pub(super) dismiss: EventHandler<MouseEvent>,
}

pub(super) fn use_race_scope_menu() -> RaceScopeMenuPresentation {
    let scope_signal = use_editor_state().search_race_scope();
    let scope = scope_signal.read().clone();
    let summary = match &scope {
        RaceSelection::EveryRace => "All races".to_owned(),
        RaceSelection::Races { .. } => {
            let names: Vec<String> = Race::RACES
                .iter()
                .filter(|race| scope.has_race(Some(**race)))
                .map(|race| format!("{race}"))
                .collect();
            names.join(", ")
        }
    };
    let mut panel = use_exit_presence();
    let presence = panel.presence();
    let open_state = presence.visibility();
    let mount_state = presence.mount_state();
    let departure_state = presence.departure_state();
    let toggle = EventHandler::new(move |_event: MouseEvent| panel.toggle());
    let dismiss = EventHandler::new(move |_event: MouseEvent| panel.hide_element());
    RaceScopeMenuPresentation {
        summary,
        open_state,
        mount_state,
        departure_state,
        toggle,
        dismiss,
    }
}

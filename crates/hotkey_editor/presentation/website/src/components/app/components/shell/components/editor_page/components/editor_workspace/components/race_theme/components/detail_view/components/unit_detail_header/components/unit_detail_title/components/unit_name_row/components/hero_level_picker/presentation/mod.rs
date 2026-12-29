use crate::services::editor::state::context::use_editor_state;
use crate::services::navigation::context::use_view_navigation;
use dioxus::prelude::{EventHandler, MouseEvent, ReadableExt, WritableExt, use_effect, use_signal};

pub(super) struct HeroLevelPickerPresentation {
    pub(super) open_state: bool,
    pub(super) level_text: String,
    pub(super) toggle: EventHandler<MouseEvent>,
    pub(super) close_handler: EventHandler<()>,
    pub(super) dismiss: EventHandler<MouseEvent>,
}

pub(super) fn use_hero_level_picker() -> HeroLevelPickerPresentation {
    let mut level_picker_state = use_signal::<bool>(|| false);
    let navigation = use_view_navigation();
    let selected_unit_identity = navigation.selected_unit_identity();
    use_effect(move || {
        drop(selected_unit_identity.read());
        level_picker_state.set(false);
    });
    let selected_hero_level = use_editor_state().selected_hero_level();
    let current_level = *selected_hero_level.read();
    let open_state = *level_picker_state.read();
    let level_text = current_level.to_string();
    let mut toggle_open_state = level_picker_state;
    let toggle = EventHandler::new(move |_event: MouseEvent| {
        let next_state = !toggle_open_state();
        toggle_open_state.set(next_state);
    });
    let mut dismissal_state = level_picker_state;
    let dismiss = EventHandler::new(move |_event: MouseEvent| dismissal_state.set(false));
    let mut level_picker_close = level_picker_state;
    let close_handler = EventHandler::new(move |()| level_picker_close.set(false));
    HeroLevelPickerPresentation {
        open_state,
        level_text,
        toggle,
        close_handler,
        dismiss,
    }
}

use crate::components::app::components::shell::components::dialog_toggle::use_dialog_toggle;
use crate::services::editor::state::context::use_editor_state;
use dioxus::prelude::{Callback, EventHandler, MouseEvent, PointerEvent};

pub(super) struct SearchButtonHostModel {
    pub(super) open_state: bool,
    pub(super) expansion_state: Option<bool>,
    pub(super) pointer_down_handler: EventHandler<PointerEvent>,
    pub(super) click_handler: EventHandler<MouseEvent>,
    pub(super) open_change_handler: Callback<bool>,
}

pub(super) fn use_search_button() -> SearchButtonHostModel {
    let editor = use_editor_state();
    let open_signal = editor.search_dialog_state();
    let open_state = open_signal();
    let toggle = use_dialog_toggle(open_signal);
    let pointer_down_handler = toggle.compose_press_handler();
    let click_handler = toggle.compose_click_handler();
    let open_change_handler = toggle.open_change_handler();
    let expansion_state = Some(open_state);
    SearchButtonHostModel {
        open_state,
        expansion_state,
        pointer_down_handler,
        click_handler,
        open_change_handler,
    }
}

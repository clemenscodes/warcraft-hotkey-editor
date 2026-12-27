use crate::components::app::components::shell::components::dialog_toggle::use_dialog_toggle;
use crate::services::editor_state::context::use_editor_state;
use dioxus::prelude::{Callback, EventHandler, MouseEvent, PointerEvent};

pub(super) struct SearchButtonHostModel {
    pub(super) open: bool,
    pub(super) expansion_state: Option<bool>,
    pub(super) onpointerdown: EventHandler<PointerEvent>,
    pub(super) onclick: EventHandler<MouseEvent>,
    pub(super) on_open_change: Callback<bool>,
}

pub(super) fn use_search_button() -> SearchButtonHostModel {
    let editor = use_editor_state();
    let open_signal = editor.search_dialog_open();
    let open = open_signal();
    let toggle = use_dialog_toggle(open_signal);
    let onpointerdown = toggle.onpointerdown();
    let onclick = toggle.onclick();
    let on_open_change = toggle.on_open_change();
    let expansion_state = Some(open);
    SearchButtonHostModel {
        open,
        expansion_state,
        onpointerdown,
        onclick,
        on_open_change,
    }
}

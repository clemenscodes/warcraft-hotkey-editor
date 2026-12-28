use crate::components::app::components::shell::components::dialog_toggle::use_dialog_toggle;
use dioxus::prelude::{Callback, EventHandler, MouseEvent, PointerEvent, use_signal};

pub(super) struct GridLayoutEditorButtonPresentation {
    pub open_state: bool,
    pub pointer_down_handler: EventHandler<PointerEvent>,
    pub click_handler: EventHandler<MouseEvent>,
    pub open_change_handler: Callback<bool>,
}

pub(super) fn use_grid_layout_editor_button() -> GridLayoutEditorButtonPresentation {
    let open_signal = use_signal::<bool>(|| false);
    let open_state = open_signal();
    let toggle = use_dialog_toggle(open_signal);
    let pointer_down_handler = toggle.compose_press_handler();
    let click_handler = toggle.compose_click_handler();
    let open_change_handler = toggle.open_change_handler();
    GridLayoutEditorButtonPresentation {
        open_state,
        pointer_down_handler,
        click_handler,
        open_change_handler,
    }
}

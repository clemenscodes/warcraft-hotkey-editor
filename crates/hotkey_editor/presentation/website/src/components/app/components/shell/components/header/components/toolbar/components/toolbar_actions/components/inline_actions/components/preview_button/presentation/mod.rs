use super::data::{HIDE_LABEL, LABEL};
use crate::components::app::components::shell::components::dialog_toggle::use_dialog_toggle;
use crate::components::app::components::shell::components::icons::ICON_PREVIEW;
use dioxus::prelude::{Callback, EventHandler, MouseEvent, PointerEvent, use_signal};

pub(super) struct PreviewButtonPresentation {
    pub(super) icon: &'static str,
    pub(super) accessible_label: &'static str,
    pub(super) press_state: Option<bool>,
    pub(super) open_state: bool,
    pub(super) pointer_down_handler: EventHandler<PointerEvent>,
    pub(super) click_handler: EventHandler<MouseEvent>,
    pub(super) open_change_handler: Callback<bool>,
}

pub(super) fn use_preview_button() -> PreviewButtonPresentation {
    let open_signal = use_signal::<bool>(|| false);
    let open_state = open_signal();
    let toggle = use_dialog_toggle(open_signal);
    let pointer_down_handler = toggle.compose_press_handler();
    let click_handler = toggle.compose_click_handler();
    let open_change_handler = toggle.open_change_handler();
    let accessible_label = if open_state { HIDE_LABEL } else { LABEL };
    let press_state = Some(open_state);
    PreviewButtonPresentation {
        icon: ICON_PREVIEW,
        accessible_label,
        press_state,
        open_state,
        pointer_down_handler,
        click_handler,
        open_change_handler,
    }
}

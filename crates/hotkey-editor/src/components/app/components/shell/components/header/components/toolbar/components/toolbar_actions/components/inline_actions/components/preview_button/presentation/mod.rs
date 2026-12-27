use super::data::{HIDE_LABEL, LABEL};
use crate::components::app::components::shell::components::dialog_toggle::use_dialog_toggle;
use crate::components::app::components::shell::components::icons::ICON_PREVIEW;
use dioxus::prelude::{Callback, EventHandler, MouseEvent, PointerEvent, use_signal};

pub(super) struct PreviewButtonPresentation {
    pub(super) icon: &'static str,
    pub(super) aria_label: &'static str,
    pub(super) press_state: Option<bool>,
    pub(super) open: bool,
    pub(super) onpointerdown: EventHandler<PointerEvent>,
    pub(super) onclick: EventHandler<MouseEvent>,
    pub(super) on_open_change: Callback<bool>,
}

pub(super) fn use_preview_button() -> PreviewButtonPresentation {
    let open_signal = use_signal::<bool>(|| false);
    let open = open_signal();
    let toggle = use_dialog_toggle(open_signal);
    let onpointerdown = toggle.onpointerdown();
    let onclick = toggle.onclick();
    let on_open_change = toggle.on_open_change();
    let aria_label = if open { HIDE_LABEL } else { LABEL };
    let press_state = Some(open);
    PreviewButtonPresentation {
        icon: ICON_PREVIEW,
        aria_label,
        press_state,
        open,
        onpointerdown,
        onclick,
        on_open_change,
    }
}

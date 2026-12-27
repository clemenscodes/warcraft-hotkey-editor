use super::data::HIDE_LABEL;
use super::data::LABEL;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::burger_menu::components::burger_drawer::components::burger_drawer_body::components::burger_menu_item::BurgerItemState;
use crate::components::app::components::shell::components::icons::ICON_PREVIEW;
use dioxus::prelude::{Callback, EventHandler, MouseEvent, ReadableExt, WritableExt, use_signal};

pub(super) struct BurgerPreviewItemPresentation {
    pub(super) icon: &'static str,
    pub(super) label: String,
    pub(super) state: BurgerItemState,
    pub(super) role: Option<&'static str>,
    pub(super) press_state: Option<&'static str>,
    pub(super) open: bool,
    pub(super) onclick: EventHandler<MouseEvent>,
    pub(super) on_open_change: Callback<bool>,
}

pub(super) fn use_burger_preview_item() -> BurgerPreviewItemPresentation {
    let mut open_signal = use_signal::<bool>(|| false);
    let open = open_signal();
    let onclick = EventHandler::new(move |_event: MouseEvent| {
        let next = !*open_signal.read();
        open_signal.set(next);
    });
    let on_open_change = Callback::new(move |is_open: bool| {
        open_signal.set(is_open);
    });
    let label = if open { HIDE_LABEL } else { LABEL };
    let press_state = if open { Some("true") } else { Some("false") };
    BurgerPreviewItemPresentation {
        icon: ICON_PREVIEW,
        label: String::from(label),
        state: BurgerItemState::Idle,
        role: Some("menuitem"),
        press_state,
        open,
        onclick,
        on_open_change,
    }
}

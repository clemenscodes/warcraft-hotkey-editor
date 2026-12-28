use super::data::HIDE_LABEL;
use super::data::LABEL;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::burger_menu::components::burger_drawer::components::drawer_body::components::burger_menu_item::BurgerItemState;
use crate::components::app::components::shell::components::icons::ICON_PREVIEW;
use dioxus::prelude::{Callback, EventHandler, MouseEvent, ReadableExt, WritableExt, use_signal};

pub(super) struct PreviewItemPresentation {
    pub(super) icon: &'static str,
    pub(super) label: String,
    pub(super) state: BurgerItemState,
    pub(super) role: Option<&'static str>,
    pub(super) press_state: Option<&'static str>,
    pub(super) open_state: bool,
    pub(super) click_handler: EventHandler<MouseEvent>,
    pub(super) open_change_handler: Callback<bool>,
}

pub(super) fn use_preview_item() -> PreviewItemPresentation {
    let mut open_signal = use_signal::<bool>(|| false);
    let open_state = open_signal();
    let click_handler = EventHandler::new(move |_event: MouseEvent| {
        let next_state = !*open_signal.read();
        open_signal.set(next_state);
    });
    let open_change_handler = Callback::new(move |open_state: bool| {
        open_signal.set(open_state);
    });
    let label = if open_state { HIDE_LABEL } else { LABEL };
    let press_state = if open_state {
        Some("true")
    } else {
        Some("false")
    };
    PreviewItemPresentation {
        icon: ICON_PREVIEW,
        label: String::from(label),
        state: BurgerItemState::Idleness,
        role: Some("menuitem"),
        press_state,
        open_state,
        click_handler,
        open_change_handler,
    }
}

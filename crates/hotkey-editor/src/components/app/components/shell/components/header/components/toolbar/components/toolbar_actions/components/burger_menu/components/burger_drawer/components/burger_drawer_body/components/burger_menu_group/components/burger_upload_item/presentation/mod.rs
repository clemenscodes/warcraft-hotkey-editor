use super::data::LABEL;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::burger_menu::components::burger_drawer::components::burger_drawer_body::components::burger_menu_item::BurgerItemState;
use crate::components::app::components::shell::components::icons::ICON_UPLOAD;
use dioxus::prelude::{Callback, EventHandler, MouseEvent, WritableExt, use_signal};

pub(super) struct BurgerUploadItemPresentation {
    pub(super) icon: &'static str,
    pub(super) label: String,
    pub(super) state: BurgerItemState,
    pub(super) role: Option<&'static str>,
    pub(super) open: bool,
    pub(super) onclick: EventHandler<MouseEvent>,
    pub(super) on_open_change: Callback<bool>,
}

pub(super) fn use_burger_upload_item() -> BurgerUploadItemPresentation {
    let mut open_signal = use_signal::<bool>(|| false);
    let open = open_signal();
    let onclick = EventHandler::new(move |_event: MouseEvent| open_signal.set(true));
    let on_open_change = Callback::new(move |is_open: bool| {
        open_signal.set(is_open);
    });
    BurgerUploadItemPresentation {
        icon: ICON_UPLOAD,
        label: String::from(LABEL),
        state: BurgerItemState::Idle,
        role: Some("menuitem"),
        open,
        onclick,
        on_open_change,
    }
}

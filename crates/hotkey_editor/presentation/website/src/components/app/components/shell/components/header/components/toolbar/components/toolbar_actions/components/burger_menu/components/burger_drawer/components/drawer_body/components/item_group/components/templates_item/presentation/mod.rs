use super::data::LABEL;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::burger_menu::components::burger_drawer::components::drawer_body::components::burger_menu_item::BurgerItemState;
use crate::components::app::components::shell::components::icons::ICON_TEMPLATES;
use dioxus::prelude::{Callback, EventHandler, MouseEvent, ReadableExt, WritableExt, use_signal};

pub(super) struct TemplatesItemPresentation {
    pub(super) icon: &'static str,
    pub(super) label: String,
    pub(super) state: BurgerItemState,
    pub(super) role: Option<&'static str>,
    pub(super) popup_kind: Option<&'static str>,
    pub(super) expansion_state: Option<&'static str>,
    pub(super) open_state: bool,
    pub(super) click_handler: EventHandler<MouseEvent>,
    pub(super) open_change_handler: Callback<bool>,
}

pub(super) fn use_templates_item() -> TemplatesItemPresentation {
    let mut open_signal = use_signal::<bool>(|| false);
    let open_state = open_signal();
    let click_handler = EventHandler::new(move |_event: MouseEvent| {
        let next_state = !*open_signal.read();
        open_signal.set(next_state);
    });
    let open_change_handler = Callback::new(move |open_state: bool| {
        open_signal.set(open_state);
    });
    let expansion_state = if open_state {
        Some("true")
    } else {
        Some("false")
    };
    TemplatesItemPresentation {
        icon: ICON_TEMPLATES,
        label: String::from(LABEL),
        state: BurgerItemState::Idleness,
        role: Some("menuitem"),
        popup_kind: Some("dialog"),
        expansion_state,
        open_state,
        click_handler,
        open_change_handler,
    }
}

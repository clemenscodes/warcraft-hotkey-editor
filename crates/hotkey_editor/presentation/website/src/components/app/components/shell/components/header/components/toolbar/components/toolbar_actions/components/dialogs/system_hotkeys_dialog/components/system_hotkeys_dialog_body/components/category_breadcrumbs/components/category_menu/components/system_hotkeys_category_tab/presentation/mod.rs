use super::model::SystemHotkeysCategoryTabModel;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::system_hotkeys_dialog::state::use_system_hotkeys_dialog_state;
use dioxus::prelude::{EventHandler, MouseEvent, WritableExt};

pub(super) struct SystemHotkeysCategoryTabPresentation {
    pub(super) label: String,
    pub(super) activity: bool,
    pub(super) menu_state: bool,
    pub(super) separator_presence: bool,
    pub(super) click_handler: EventHandler<MouseEvent>,
}

pub(super) fn use_system_hotkeys_category_tab(
    props: &SystemHotkeysCategoryTabModel,
) -> SystemHotkeysCategoryTabPresentation {
    let dialog_state = use_system_hotkeys_dialog_state();
    let category = props.category;
    let activity = props.activity;
    let menu_state = props.menu_state;
    let separator_presence = props.separator_presence;
    let mut active_category = dialog_state.active_category();
    let mut picker_state = props.picker_state;
    let label = category.to_string();
    let click_handler = EventHandler::new(move |_event: MouseEvent| {
        active_category.set(category);
        picker_state.set(false);
    });
    SystemHotkeysCategoryTabPresentation {
        label,
        activity,
        menu_state,
        separator_presence,
        click_handler,
    }
}

use super::model::CategoryMenuModel;
use dioxus::prelude::{ReadableExt, Signal};
use hotkey_editor_application::system_hotkey::SystemHotkeyCategory;

#[derive(Clone, PartialEq)]
pub(crate) struct SystemHotkeysCategoryTabDescriptor {
    pub(super) category: SystemHotkeyCategory,
    pub(super) activity: bool,
    pub(super) separator_presence: bool,
    pub(super) menu_state: bool,
    pub(super) picker_state: Signal<bool>,
}

pub(super) fn use_category_menu(
    props: &CategoryMenuModel,
) -> Vec<SystemHotkeysCategoryTabDescriptor> {
    let active_category = *props.active_category.read();
    let menu_state = props.open_state;
    let category_count = SystemHotkeyCategory::CATEGORIES.len();
    SystemHotkeyCategory::CATEGORIES
        .iter()
        .copied()
        .enumerate()
        .map(|(index, category)| {
            let activity = category == active_category;
            let separator_presence = index + 1 < category_count;
            let picker_state = props.picker_state;
            SystemHotkeysCategoryTabDescriptor {
                category,
                activity,
                separator_presence,
                menu_state,
                picker_state,
            }
        })
        .collect()
}

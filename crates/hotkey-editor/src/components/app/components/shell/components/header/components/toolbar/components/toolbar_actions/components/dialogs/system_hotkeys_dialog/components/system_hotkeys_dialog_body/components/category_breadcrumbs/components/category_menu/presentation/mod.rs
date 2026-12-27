use super::model::CategoryMenuModel;
use dioxus::prelude::{ReadableExt, Signal};
use warcraft_core_hotkey::SystemHotkeyCategory;

#[derive(Clone, PartialEq)]
pub(crate) struct SystemHotkeysCategoryTabDescriptor {
    pub(super) category: SystemHotkeyCategory,
    pub(super) is_active: bool,
    pub(super) has_separator: bool,
    pub(super) menu_open: bool,
    pub(super) picker_open: Signal<bool>,
}

pub(super) fn use_category_menu(
    props: &CategoryMenuModel,
) -> Vec<SystemHotkeysCategoryTabDescriptor> {
    let active = *props.active_category.read();
    let menu_open = props.is_open;
    let category_count = SystemHotkeyCategory::CATEGORIES.len();
    SystemHotkeyCategory::CATEGORIES
        .iter()
        .copied()
        .enumerate()
        .map(|(index, category)| {
            let is_active = category == active;
            let has_separator = index + 1 < category_count;
            let picker_open = props.picker_open;
            SystemHotkeysCategoryTabDescriptor {
                category,
                is_active,
                has_separator,
                menu_open,
                picker_open,
            }
        })
        .collect()
}

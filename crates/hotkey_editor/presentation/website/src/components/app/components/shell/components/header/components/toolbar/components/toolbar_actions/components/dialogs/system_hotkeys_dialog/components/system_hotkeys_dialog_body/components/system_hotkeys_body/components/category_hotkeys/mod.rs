pub mod components;
mod model;
mod view;

pub use view::CategoryHotkeysView;

use components::control_groups_hotkeys_view::ControlGroupsHotkeysView;
use components::hero_selection_hotkeys_view::HeroSelectionHotkeysView;
use components::inventory_hotkeys_view::InventoryHotkeysView;
use components::list_view::ListView;
use dioxus::prelude::{Element, component, rsx};
use hotkey_editor_application::system_hotkey::SystemHotkeyCategory;
use model::CategoryHotkeysModel;
use tw_macro::assert_component;

#[component]
pub fn CategoryHotkeys(props: CategoryHotkeysView) -> Element {
    let model = CategoryHotkeysModel::from(&props);
    match model.category {
        SystemHotkeyCategory::Inventory => rsx! {
            InventoryHotkeysView {}
        },
        SystemHotkeyCategory::HeroSelection => rsx! {
            HeroSelectionHotkeysView {}
        },
        SystemHotkeyCategory::ControlGroup => rsx! {
            ControlGroupsHotkeysView {}
        },
        category => rsx! {
            ListView {
                category: category,
            }
        },
    }
}

assert_component!(CategoryHotkeys);

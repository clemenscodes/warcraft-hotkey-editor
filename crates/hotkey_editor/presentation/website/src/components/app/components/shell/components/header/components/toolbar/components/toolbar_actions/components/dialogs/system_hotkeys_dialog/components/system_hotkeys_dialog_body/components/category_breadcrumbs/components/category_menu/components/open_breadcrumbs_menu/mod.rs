mod model;
mod view;

pub use view::OpenBreadcrumbsMenuView;
mod style;

use super::system_hotkeys_category_tab::SystemHotkeysCategoryTab;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::OpenBreadcrumbsMenuModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn OpenBreadcrumbsMenu(props: OpenBreadcrumbsMenuView) -> Element {
    let model = OpenBreadcrumbsMenuModel::from(&props);
    let tabs = model.tabs;
    rsx! {
        div {
            class: CLASS,
            role: "listbox",
            for descriptor in tabs {
                SystemHotkeysCategoryTab {
                    category: descriptor.category,
                    activity: descriptor.activity,
                    separator_presence: descriptor.separator_presence,
                    menu_state: descriptor.menu_state,
                    picker_state: descriptor.picker_state,
                }
            }
        }
    }
}

assert_component!(OpenBreadcrumbsMenu);

mod model;
mod view;

pub use view::ClosedBreadcrumbsMenuView;
mod style;

use super::system_hotkeys_category_tab::SystemHotkeysCategoryTab;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ClosedBreadcrumbsMenuModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ClosedBreadcrumbsMenu(props: ClosedBreadcrumbsMenuView) -> Element {
    let model = ClosedBreadcrumbsMenuModel::from(&props);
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

assert_component!(ClosedBreadcrumbsMenu);

pub mod components;
mod model;
mod presentation;
mod view;

pub use view::CategoryBreadcrumbsView;
mod style;

use components::category_menu::CategoryMenu;
use components::system_hotkeys_breadcrumbs_trigger::SystemHotkeysBreadcrumbsTrigger;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::CategoryBreadcrumbsModel;
use presentation::use_category_breadcrumbs;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn CategoryBreadcrumbs(props: CategoryBreadcrumbsView) -> Element {
    let model = CategoryBreadcrumbsModel::from(&props);
    let model = use_category_breadcrumbs(&model);
    let trigger_label = model.trigger_label.clone();
    let trigger_open_state = model.open_state;
    let toggle_handler = model.toggle_handler;
    let menu_active_category = model.active_category;
    let menu_picker_state = model.open_signal;
    let menu_open_state = model.open_state;
    rsx! {
        nav {
            class: CLASS,
            aria_label: "System hotkeys categories",
            SystemHotkeysBreadcrumbsTrigger {
                label: trigger_label,
                open_state: trigger_open_state,
                toggle_handler,
            }
            CategoryMenu {
                active_category: menu_active_category,
                picker_state: menu_picker_state,
                open_state: menu_open_state,
            }
        }
    }
}

assert_component!(CategoryBreadcrumbs);

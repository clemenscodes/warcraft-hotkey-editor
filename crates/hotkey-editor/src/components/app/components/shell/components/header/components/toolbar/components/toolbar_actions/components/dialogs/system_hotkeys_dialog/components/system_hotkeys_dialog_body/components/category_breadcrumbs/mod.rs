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
pub fn CategoryBreadcrumbs(props: CategoryBreadcrumbsModel) -> Element {
    let model = use_category_breadcrumbs(&props);
    let trigger_label = model.trigger_label.clone();
    let trigger_is_open = model.is_open;
    let on_toggle = model.on_toggle;
    let menu_active_category = model.active_category;
    let menu_picker_open = model.open;
    let menu_is_open = model.is_open;
    rsx! {
        nav {
            class: CLASS,
            aria_label: "System hotkeys categories",
            SystemHotkeysBreadcrumbsTrigger {
                label: trigger_label,
                is_open: trigger_is_open,
                on_toggle,
            }
            CategoryMenu {
                active_category: menu_active_category,
                picker_open: menu_picker_open,
                is_open: menu_is_open,
            }
        }
    }
}

assert_component!(CategoryBreadcrumbs);

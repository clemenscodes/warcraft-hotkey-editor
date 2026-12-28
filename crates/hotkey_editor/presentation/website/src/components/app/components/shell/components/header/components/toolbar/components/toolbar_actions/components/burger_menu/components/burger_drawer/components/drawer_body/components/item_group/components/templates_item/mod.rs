mod data;
mod presentation;
mod style;

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::burger_menu::components::burger_drawer::components::drawer_body::components::burger_menu_item::BurgerMenuItem;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::templates_dialog::TemplatesDialog;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use presentation::{TemplatesItemPresentation, use_templates_item};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn TemplatesItem() -> Element {
    let TemplatesItemPresentation {
        icon,
        label,
        state,
        role,
        popup_kind,
        expansion_state,
        open_state,
        click_handler,
        open_change_handler,
    } = use_templates_item();
    rsx! {
        div {
            class: CLASS,
            BurgerMenuItem {
                icon,
                label,
                state,
                lock_state: false,
                role,
                popup_kind,
                expansion_state,
                press_state: None,
                accessible_label: None,
                click_handler,
            }
            TemplatesDialog {
                open_state,
                open_change_handler,
            }
        }
    }
}

assert_component!(TemplatesItem);

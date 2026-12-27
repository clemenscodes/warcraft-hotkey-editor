mod data;
mod presentation;
mod style;

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::burger_menu::components::burger_drawer::components::burger_drawer_body::components::burger_menu_item::BurgerMenuItem;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::templates_dialog::TemplatesDialog;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use presentation::{BurgerTemplatesItemPresentation, use_burger_templates_item};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn BurgerTemplatesItem() -> Element {
    let BurgerTemplatesItemPresentation {
        icon,
        label,
        state,
        role,
        aria_haspopup,
        expansion_state,
        open,
        onclick,
        on_open_change,
    } = use_burger_templates_item();
    rsx! {
        div {
            class: CLASS,
            BurgerMenuItem {
                icon,
                label,
                state,
                lock_state: false,
                role,
                aria_haspopup,
                expansion_state,
                press_state: None,
                aria_label: None,
                onclick,
            }
            TemplatesDialog {
                open,
                on_open_change,
            }
        }
    }
}

assert_component!(BurgerTemplatesItem);

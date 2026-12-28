mod data;
mod presentation;
mod style;

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::burger_menu::components::burger_drawer::components::drawer_body::components::burger_menu_item::BurgerMenuItem;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::preview_dialog::PreviewDialog;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use presentation::{PreviewItemPresentation, use_preview_item};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn PreviewItem() -> Element {
    let PreviewItemPresentation {
        icon,
        label,
        state,
        role,
        press_state,
        open_state,
        click_handler,
        open_change_handler,
    } = use_preview_item();
    rsx! {
        div {
            class: CLASS,
            BurgerMenuItem {
                icon,
                label,
                state,
                lock_state: false,
                role,
                popup_kind: None,
                expansion_state: None,
                press_state,
                accessible_label: None,
                click_handler,
            }
            PreviewDialog {
                open_state,
                open_change_handler,
            }
        }
    }
}

assert_component!(PreviewItem);

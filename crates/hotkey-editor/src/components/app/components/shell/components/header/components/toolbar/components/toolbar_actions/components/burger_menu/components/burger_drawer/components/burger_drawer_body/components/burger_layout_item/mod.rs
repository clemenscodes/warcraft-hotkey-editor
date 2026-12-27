mod data;
mod presentation;
mod style;

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::burger_menu::components::burger_drawer::components::burger_drawer_body::components::burger_menu_item::BurgerMenuItem;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::grid_layout_editor_dialog::GridLayoutEditorDialog;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use presentation::{BurgerLayoutItemPresentation, use_burger_layout_item};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn BurgerLayoutItem() -> Element {
    let BurgerLayoutItemPresentation {
        icon,
        label,
        state,
        aria_haspopup,
        expansion_state,
        aria_label,
        open,
        onclick,
        on_open_change,
    } = use_burger_layout_item();
    rsx! {
        div {
            class: CLASS,
            BurgerMenuItem {
                icon,
                label,
                state,
                lock_state: false,
                role: None,
                aria_haspopup,
                expansion_state,
                press_state: None,
                aria_label,
                onclick,
            }
            GridLayoutEditorDialog {
                open,
                on_open_change,
            }
        }
    }
}

assert_component!(BurgerLayoutItem);

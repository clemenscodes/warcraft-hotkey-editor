mod data;
mod presentation;
mod style;

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::burger_menu::components::burger_drawer::components::drawer_body::components::burger_menu_item::BurgerMenuItem;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::grid_layout_editor_dialog::GridLayoutEditorDialog;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use presentation::{LayoutItemPresentation, use_layout_item};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn LayoutItem() -> Element {
    let LayoutItemPresentation {
        icon,
        label,
        state,
        popup_kind,
        expansion_state,
        accessible_label,
        open_state,
        click_handler,
        open_change_handler,
    } = use_layout_item();
    rsx! {
        div {
            class: CLASS,
            BurgerMenuItem {
                icon,
                label,
                state,
                lock_state: false,
                role: None,
                popup_kind,
                expansion_state,
                press_state: None,
                accessible_label,
                click_handler,
            }
            GridLayoutEditorDialog {
                open_state,
                open_change_handler,
            }
        }
    }
}

assert_component!(LayoutItem);

mod data;
mod presentation;
mod style;

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::inline_actions::components::toolbar_button::ToolbarButton;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use presentation::{UndoButtonPresentation, use_undo_button};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn UndoButton() -> Element {
    let UndoButtonPresentation {
        icon,
        accessible_label,
        lock_state,
        click_handler,
    } = use_undo_button();
    rsx! {
        div {
            class: CLASS,
            ToolbarButton {
                icon,
                accessible_label,
                lock_state,
                click_handler,
            }
        }
    }
}

assert_component!(UndoButton);

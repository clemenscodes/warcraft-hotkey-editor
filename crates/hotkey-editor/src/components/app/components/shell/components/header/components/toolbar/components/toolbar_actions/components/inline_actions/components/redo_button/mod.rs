mod data;
mod presentation;
mod style;

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::inline_actions::components::toolbar_button::ToolbarButton;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use presentation::{RedoButtonPresentation, use_redo_button};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn RedoButton() -> Element {
    let RedoButtonPresentation {
        icon,
        aria_label,
        lock_state,
        onclick,
    } = use_redo_button();
    rsx! {
        div {
            class: CLASS,
            ToolbarButton {
                icon,
                aria_label,
                lock_state,
                onclick,
            }
        }
    }
}

assert_component!(RedoButton);

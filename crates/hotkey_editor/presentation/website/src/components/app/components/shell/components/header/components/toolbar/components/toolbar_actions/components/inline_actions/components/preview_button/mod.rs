mod data;
mod presentation;
mod style;

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::inline_actions::components::toolbar_button::ToolbarButton;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::preview_dialog::PreviewDialog;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use presentation::{PreviewButtonPresentation, use_preview_button};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn PreviewButton() -> Element {
    let PreviewButtonPresentation {
        icon,
        accessible_label,
        press_state,
        open_state,
        pointer_down_handler,
        click_handler,
        open_change_handler,
    } = use_preview_button();
    rsx! {
        div {
            class: CLASS,
            onpointerdown: pointer_down_handler,
            ToolbarButton {
                icon,
                accessible_label,
                press_state,
                click_handler,
            }
            PreviewDialog {
                open_state,
                open_change_handler,
            }
        }
    }
}

assert_component!(PreviewButton);

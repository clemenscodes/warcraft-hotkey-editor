pub mod components;
mod data;
mod presentation;
mod style;

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::inline_actions::components::toolbar_button::ToolbarButton;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::information_dialogs::upload_information_dialog::UploadInformationDialog;
use components::upload_button_input::UploadButtonInput;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use presentation::{UploadButtonPresentation, use_upload_button};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn UploadButton() -> Element {
    let UploadButtonPresentation {
        icon,
        accessible_label,
        open_state,
        click_handler,
        open_change_handler,
        change_handler,
    } = use_upload_button();
    rsx! {
        div {
            class: CLASS,
            UploadButtonInput {
                change_handler,
            }
            ToolbarButton {
                icon,
                accessible_label,
                click_handler,
            }
            UploadInformationDialog {
                open_state,
                open_change_handler,
            }
        }
    }
}

assert_component!(UploadButton);

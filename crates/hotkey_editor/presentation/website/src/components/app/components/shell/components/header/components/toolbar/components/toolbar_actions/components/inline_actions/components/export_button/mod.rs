mod data;
mod presentation;
mod style;

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::inline_actions::components::toolbar_button::ToolbarButton;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::information_dialogs::download_information_dialog::DownloadInformationDialog;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use presentation::{ExportButtonPresentation, use_export_button};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ExportButton() -> Element {
    let ExportButtonPresentation {
        icon,
        accessible_label,
        open_state,
        click_handler,
        open_change_handler,
    } = use_export_button();
    rsx! {
        div {
            class: CLASS,
            ToolbarButton {
                icon,
                accessible_label,
                click_handler,
            }
            DownloadInformationDialog {
                open_state,
                open_change_handler,
            }
        }
    }
}

assert_component!(ExportButton);

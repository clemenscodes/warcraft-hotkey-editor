mod data;
mod presentation;
mod style;

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::inline_actions::components::toolbar_button::ToolbarButton;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::templates_dialog::TemplatesDialog;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use presentation::{TemplatesButtonPresentation, use_templates_button};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn TemplatesButton() -> Element {
    let TemplatesButtonPresentation {
        icon,
        accessible_label,
        popup_kind,
        expansion_state,
        open_state,
        pointer_down_handler,
        click_handler,
        open_change_handler,
    } = use_templates_button();
    rsx! {
        div {
            class: CLASS,
            onpointerdown: pointer_down_handler,
            ToolbarButton {
                icon,
                accessible_label,
                popup_kind,
                expansion_state,
                click_handler,
            }
            TemplatesDialog {
                open_state,
                open_change_handler,
            }
        }
    }
}

assert_component!(TemplatesButton);

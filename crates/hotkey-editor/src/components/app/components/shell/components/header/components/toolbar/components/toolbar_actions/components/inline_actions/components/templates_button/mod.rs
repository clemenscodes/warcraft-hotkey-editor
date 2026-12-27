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
        aria_label,
        aria_haspopup,
        expansion_state,
        open,
        onpointerdown,
        onclick,
        on_open_change,
    } = use_templates_button();
    rsx! {
        div {
            class: CLASS,
            onpointerdown,
            ToolbarButton {
                icon,
                aria_label,
                aria_haspopup,
                expansion_state,
                onclick,
            }
            TemplatesDialog {
                open,
                on_open_change,
            }
        }
    }
}

assert_component!(TemplatesButton);

mod presentation;
mod style;

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::help_dialog::HelpDialog;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use presentation::{FirstVisitHintPresentation, use_first_visit_hint};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn FirstVisitHint() -> Element {
    let FirstVisitHintPresentation {
        open_state,
        open_change_handler,
    } = use_first_visit_hint();
    rsx! {
        div {
            class: CLASS,
            HelpDialog {
                open_state,
                open_change_handler,
            }
        }
    }
}

assert_component!(FirstVisitHint);

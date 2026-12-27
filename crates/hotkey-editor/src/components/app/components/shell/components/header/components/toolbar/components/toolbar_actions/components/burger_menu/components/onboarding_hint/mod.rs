mod presentation;
mod style;

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::help_dialog::HelpDialog;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use presentation::{OnboardingHintPresentation, use_onboarding_hint};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn OnboardingHint() -> Element {
    let OnboardingHintPresentation {
        open,
        on_open_change,
    } = use_onboarding_hint();
    rsx! {
        div {
            class: CLASS,
            HelpDialog {
                open,
                on_open_change,
            }
        }
    }
}

assert_component!(OnboardingHint);

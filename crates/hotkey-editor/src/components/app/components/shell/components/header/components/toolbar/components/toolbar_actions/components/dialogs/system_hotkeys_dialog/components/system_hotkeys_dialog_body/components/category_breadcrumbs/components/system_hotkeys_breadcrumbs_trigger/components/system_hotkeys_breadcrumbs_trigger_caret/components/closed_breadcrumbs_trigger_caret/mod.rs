mod style;

use crate::components::app::components::shell::components::icons::ICON_CHEVRON_DOWN;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ClosedBreadcrumbsTriggerCaret() -> Element {
    rsx! {
        span {
            class: CLASS,
            aria_hidden: "true",
            dangerous_inner_html: ICON_CHEVRON_DOWN,
        }
    }
}

assert_component!(ClosedBreadcrumbsTriggerCaret);

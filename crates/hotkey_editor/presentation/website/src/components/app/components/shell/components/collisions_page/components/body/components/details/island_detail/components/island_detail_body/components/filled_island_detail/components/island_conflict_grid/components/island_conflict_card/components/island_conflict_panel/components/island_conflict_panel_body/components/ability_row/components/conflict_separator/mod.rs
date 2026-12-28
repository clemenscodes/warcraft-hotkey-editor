mod style;
use crate::components::app::components::shell::components::icons::ICON_CLOSE;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ConflictSeparator() -> Element {
    rsx! {
        span {
            class: CLASS,
            aria_hidden: "true",
            dangerous_inner_html: ICON_CLOSE,
        }
    }
}

assert_component!(ConflictSeparator);

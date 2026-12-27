mod style;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use style::CLASS;
use tw_macro::assert_component;
#[component]
pub fn TrailSeparator() -> Element {
    rsx! {
        span {
            class: CLASS,
            aria_hidden: "true",
            "|"
        }
    }
}

assert_component!(TrailSeparator);

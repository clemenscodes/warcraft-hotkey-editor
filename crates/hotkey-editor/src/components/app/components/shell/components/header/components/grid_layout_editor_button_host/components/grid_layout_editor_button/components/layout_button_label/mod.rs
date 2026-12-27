mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn LayoutButtonLabel() -> Element {
    rsx! {
        span {
            class: CLASS,
            "GRID LAYOUT"
        }
    }
}

assert_component!(LayoutButtonLabel);

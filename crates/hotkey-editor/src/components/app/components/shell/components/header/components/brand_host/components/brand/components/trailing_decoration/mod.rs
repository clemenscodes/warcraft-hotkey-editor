mod style;

use super::decoration_host::DecorationHost;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn TrailingDecoration() -> Element {
    rsx! {
        span {
            class: CLASS,
            DecorationHost {}
        }
    }
}

assert_component!(TrailingDecoration);

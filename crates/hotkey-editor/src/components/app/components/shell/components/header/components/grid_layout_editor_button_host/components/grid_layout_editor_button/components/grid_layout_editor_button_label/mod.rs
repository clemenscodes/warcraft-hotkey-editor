mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn GridLayoutEditorButtonLabel() -> Element {
    rsx! {
        span {
            class: CLASS,
            "GRID LAYOUT"
        }
    }
}

assert_component!(GridLayoutEditorButtonLabel);

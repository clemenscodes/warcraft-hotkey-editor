mod style;

use super::dialog_header_decoration::DialogHeaderDecoration;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn DialogHeaderDecorationTrailing() -> Element {
    rsx! {
        span {
            class: CLASS,
            DialogHeaderDecoration {}
        }
    }
}

assert_component!(DialogHeaderDecorationTrailing);

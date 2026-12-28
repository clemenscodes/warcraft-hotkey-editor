mod style;

use super::ornament_image::OrnamentImage;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn TrailingOrnament() -> Element {
    rsx! {
        span {
            class: CLASS,
            OrnamentImage {}
        }
    }
}

assert_component!(TrailingOrnament);

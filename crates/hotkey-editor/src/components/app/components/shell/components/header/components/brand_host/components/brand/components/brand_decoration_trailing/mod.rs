mod style;

use super::brand_decoration_host::BrandDecorationHost;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn BrandDecorationTrailing() -> Element {
    rsx! {
        span {
            class: CLASS,
            BrandDecorationHost {}
        }
    }
}

assert_component!(BrandDecorationTrailing);

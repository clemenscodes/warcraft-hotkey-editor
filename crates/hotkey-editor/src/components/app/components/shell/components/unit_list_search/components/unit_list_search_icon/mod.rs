mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};

use crate::components::app::components::shell::components::icons::ICON_SEARCH;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn UnitListSearchIcon() -> Element {
    rsx! {
        span {
            class: CLASS,
            dangerous_inner_html: ICON_SEARCH,
        }
    }
}

assert_component!(UnitListSearchIcon);

pub mod components;
mod data;
mod presentation;
mod style;

use components::brand_title::BrandTitle;
use components::leading_decoration::LeadingDecoration;
use components::trailing_decoration::TrailingDecoration;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use presentation::use_brand;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn Brand() -> Element {
    let click_handler = use_brand();
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            "aria-label": "Warcraft III Hotkey Editor \u{2014} return to editor",
            onclick: click_handler,
            LeadingDecoration {}
            BrandTitle {
                title: data::TITLE,
            }
            TrailingDecoration {}
        }
    }
}

assert_component!(Brand);

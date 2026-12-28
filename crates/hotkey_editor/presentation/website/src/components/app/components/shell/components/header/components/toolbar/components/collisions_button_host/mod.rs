pub mod components;
mod presentation;
mod style;

use components::collisions_button::CollisionsButton;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use presentation::use_collisions_button;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn CollisionsButtonHost() -> Element {
    let model = use_collisions_button();
    let summary = model.summary;
    let click_handler = model.click_handler;
    rsx! {
        div {
            class: CLASS,
            CollisionsButton {
                summary,
                click_handler,
            }
        }
    }
}

assert_component!(CollisionsButtonHost);

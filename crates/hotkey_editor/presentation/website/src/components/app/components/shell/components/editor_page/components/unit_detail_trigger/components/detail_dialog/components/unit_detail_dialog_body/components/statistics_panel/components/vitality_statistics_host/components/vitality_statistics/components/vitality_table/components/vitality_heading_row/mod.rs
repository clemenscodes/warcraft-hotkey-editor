pub mod components;
mod style;

use components::maximum_heading::MaximumHeading;
use components::regeneration_heading::RegenerationHeading;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use style::CLASS;
use tw_macro::assert_component;

const MAXIMUM_TEXT: &str = "Max";
const REGENERATION_TEXT: &str = "Regeneration";

#[component]
pub fn VitalityHeadingRow() -> Element {
    rsx! {
        div {
            class: CLASS,
            MaximumHeading {
                text: MAXIMUM_TEXT,
            }
            RegenerationHeading {
                text: REGENERATION_TEXT,
            }
        }
    }
}

assert_component!(VitalityHeadingRow);

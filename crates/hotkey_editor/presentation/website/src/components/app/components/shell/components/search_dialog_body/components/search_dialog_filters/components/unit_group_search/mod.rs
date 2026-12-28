mod data;
mod presentation;
mod style;

use super::group_label::GroupLabel;
use super::segmented_control::SegmentedControl;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use presentation::use_unit_group_search;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn UnitGroupSearch() -> Element {
    let options = use_unit_group_search();
    rsx! {
        div {
            class: CLASS,
            GroupLabel {
                label: data::LABEL,
            }
            SegmentedControl {
                options,
            }
        }
    }
}

assert_component!(UnitGroupSearch);

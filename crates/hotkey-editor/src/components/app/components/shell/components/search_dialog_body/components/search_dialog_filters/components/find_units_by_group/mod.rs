mod data;
mod presentation;
mod style;

use super::filter_group_label::FilterGroupLabel;
use super::segmented_control::SegmentedControl;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use presentation::use_find_units_by_group;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn FindUnitsByGroup() -> Element {
    let options = use_find_units_by_group();
    rsx! {
        div {
            class: CLASS,
            FilterGroupLabel {
                label: data::LABEL,
            }
            SegmentedControl {
                options,
            }
        }
    }
}

assert_component!(FindUnitsByGroup);

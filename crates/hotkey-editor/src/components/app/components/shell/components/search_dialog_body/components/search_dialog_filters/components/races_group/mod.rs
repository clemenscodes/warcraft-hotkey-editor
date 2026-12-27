pub mod components;
mod data;
mod style;

use super::filter_group_label::FilterGroupLabel;
use components::race_scope_menu::RaceScopeMenu;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn RacesGroup() -> Element {
    rsx! {
        div {
            class: CLASS,
            FilterGroupLabel {
                label: data::LABEL,
            }
            RaceScopeMenu {}
        }
    }
}

assert_component!(RacesGroup);

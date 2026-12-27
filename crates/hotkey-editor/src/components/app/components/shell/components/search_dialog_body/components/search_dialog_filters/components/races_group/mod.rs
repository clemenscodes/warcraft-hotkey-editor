pub mod components;
mod data;
mod style;

use super::group_label::GroupLabel;
use components::race_scope_menu::RaceScopeMenu;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn RacesGroup() -> Element {
    rsx! {
        div {
            class: CLASS,
            GroupLabel {
                label: data::LABEL,
            }
            RaceScopeMenu {}
        }
    }
}

assert_component!(RacesGroup);

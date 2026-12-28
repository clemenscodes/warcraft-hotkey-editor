pub mod components;
mod data;
mod presentation;
mod style;

use super::group_label::GroupLabel;
use components::companion_switch::CompanionSwitch;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use presentation::use_companion_group;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn CompanionGroup() -> Element {
    let switches = use_companion_group();
    rsx! {
        div {
            class: CLASS,
            GroupLabel {
                label: data::LABEL,
            }
            for switch in switches {
                CompanionSwitch {
                    key: "{switch.key}",
                    label: switch.label,
                    popover_text: switch.popover_text,
                    switch_state: switch.switch_state,
                    click_handler: switch.click_handler,
                }
            }
        }
    }
}

assert_component!(CompanionGroup);

mod presentation;
mod style;

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::system_hotkeys_dialog::components::system_hotkeys_dialog_body::components::system_hotkeys_body::components::category_hotkeys::components::slot_button::SlotButton;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use presentation::use_control_groups_row;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ControlGroupsRow() -> Element {
    let model = use_control_groups_row();
    rsx! {
        div {
            class: CLASS,
            style: model.frame,
            for entry in model.slots {
                SlotButton {
                    slot_label: entry.slot_label.clone(),
                    section_identity: entry.section_identity,
                }
            }
        }
    }
}

assert_component!(ControlGroupsRow);

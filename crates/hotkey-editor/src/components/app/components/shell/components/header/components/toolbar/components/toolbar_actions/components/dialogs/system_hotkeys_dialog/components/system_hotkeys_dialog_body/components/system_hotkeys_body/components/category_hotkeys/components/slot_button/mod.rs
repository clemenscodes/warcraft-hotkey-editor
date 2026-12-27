mod model;
mod presentation;
mod view;

pub use view::SlotButtonView;
mod style;

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::system_hotkeys_dialog::components::system_hotkeys_dialog_body::components::system_hotkeys_body::components::category_hotkeys::components::system_slot::SystemSlot;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::system_key_picker_dialog::SystemKeyPickerDialog;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use presentation::SlotButtonPresentation;
use presentation::use_slot_button;
use model::SlotButtonModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn SlotButton(props: SlotButtonModel) -> Element {
    let SlotButtonPresentation {
        state,
        slot_label,
        key_label,
        conflict,
        tooltip_text,
        tooltip_placement,
        drag_state,
        edit_state,
        title,
        current_code,
        conflicts,
        open,
        on_click,
        on_pick,
        on_close,
    } = use_slot_button(&props);
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            tabindex: "0",
            onclick: on_click,
            SystemSlot {
                state,
                slot_label,
                key_label,
                conflict,
                tooltip_text,
                tooltip_placement,
                drag_state,
            }
        }
        if edit_state {
            SystemKeyPickerDialog {
                title,
                current_code,
                conflicts,
                open,
                on_pick,
                on_close,
            }
        }
    }
}

assert_component!(SlotButton);

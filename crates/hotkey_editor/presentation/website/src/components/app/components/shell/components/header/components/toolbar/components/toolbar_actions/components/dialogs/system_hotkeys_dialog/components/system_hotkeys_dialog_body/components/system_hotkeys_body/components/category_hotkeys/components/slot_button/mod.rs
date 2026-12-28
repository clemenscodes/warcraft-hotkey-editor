mod model;
mod presentation;
mod view;

pub use view::SlotButtonView;
mod style;

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::system_hotkeys_dialog::components::system_hotkeys_dialog_body::components::system_hotkeys_body::components::category_hotkeys::components::hotkey_slot::HotkeySlot;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::picker_dialog::PickerDialog;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use presentation::SlotButtonPresentation;
use presentation::use_slot_button;
use model::SlotButtonModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn SlotButton(props: SlotButtonView) -> Element {
    let model = SlotButtonModel::from(&props);
    let SlotButtonPresentation {
        state,
        slot_label,
        key_label,
        conflict,
        tooltip_text,
        tooltip_position,
        drag_state,
        edit_state,
        title,
        current_code,
        conflicts,
        open_state,
        click_handler,
        pick_handler,
        close_handler,
    } = use_slot_button(&model);
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            tabindex: "0",
            onclick: click_handler,
            HotkeySlot {
                state,
                slot_label,
                key_label,
                conflict,
                tooltip_text,
                tooltip_position,
                drag_state,
            }
        }
        if edit_state {
            PickerDialog {
                title,
                current_code,
                conflicts,
                open_state,
                pick_handler,
                close_handler,
            }
        }
    }
}

assert_component!(SlotButton);

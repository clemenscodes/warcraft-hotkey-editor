mod model;
mod presentation;
mod view;

pub use view::InventoryFilledSlotView;
mod style;

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::system_hotkeys_dialog::components::system_hotkeys_dialog_body::components::system_hotkeys_body::components::category_hotkeys::components::system_slot::SystemSlot;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::system_key_picker_dialog::SystemKeyPickerDialog;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use presentation::InventoryFilledSlotPresentation;
use presentation::use_inventory_filled_slot;
use model::InventoryFilledSlotModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn InventoryFilledSlot(props: InventoryFilledSlotModel) -> Element {
    let InventoryFilledSlotPresentation {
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
        on_pick,
        on_close,
        on_pointerdown,
        on_pointermove,
        on_pointerup,
        on_pointercancel,
        on_click,
    } = use_inventory_filled_slot(&props);
    rsx! {
        div {
            class: CLASS,
            tabindex: "0",
            onpointerdown: on_pointerdown,
            onpointermove: on_pointermove,
            onpointerup: on_pointerup,
            onpointercancel: on_pointercancel,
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

assert_component!(InventoryFilledSlot);

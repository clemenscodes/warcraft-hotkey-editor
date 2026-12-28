mod model;
mod presentation;
mod view;

pub use view::InventoryFilledSlotView;
mod style;

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::system_hotkeys_dialog::components::system_hotkeys_dialog_body::components::system_hotkeys_body::components::category_hotkeys::components::hotkey_slot::HotkeySlot;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::picker_dialog::PickerDialog;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use presentation::InventoryFilledSlotPresentation;
use presentation::use_inventory_filled_slot;
use model::InventoryFilledSlotModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn InventoryFilledSlot(props: InventoryFilledSlotView) -> Element {
    let model = InventoryFilledSlotModel::from(&props);
    let InventoryFilledSlotPresentation {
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
        pick_handler,
        close_handler,
        pointerdown_handler,
        pointer_move_handler,
        pointer_up_handler,
        pointer_cancellation_handler,
        click_handler,
    } = use_inventory_filled_slot(&model);
    rsx! {
        div {
            class: CLASS,
            tabindex: "0",
            onpointerdown: pointerdown_handler,
            onpointermove: pointer_move_handler,
            onpointerup: pointer_up_handler,
            onpointercancel: pointer_cancellation_handler,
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

assert_component!(InventoryFilledSlot);

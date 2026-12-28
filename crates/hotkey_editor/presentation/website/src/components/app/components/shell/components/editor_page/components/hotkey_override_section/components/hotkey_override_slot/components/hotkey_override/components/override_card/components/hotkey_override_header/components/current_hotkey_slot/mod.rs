pub mod components;
mod model;
mod presentation;
mod view;

pub use view::CurrentHotkeySlotView;

use dioxus::prelude::{Element, component, rsx};

use crate::components::app::components::shell::components::editor_page::components::hotkey_override_section::components::hotkey_override_slot::components::hotkey_override::components::override_card::components::override_key::OverrideKey;
use components::unbindable_note::UnbindableNote;
use presentation::{HotkeySlotKeyCell, CurrentHotkeySlotDispatch};
use tw_macro::assert_component;

use model::CurrentHotkeySlotModel;

#[component]
pub fn CurrentHotkeySlot(props: CurrentHotkeySlotView) -> Element {
    let model = CurrentHotkeySlotModel::from(&props);
    let dispatch = CurrentHotkeySlotDispatch::from(&model);
    if let Some(key_cell) = dispatch.key_cell {
        let HotkeySlotKeyCell {
            label,
            edit_state,
            special_state,
            title,
            activate_handler,
        } = key_cell;
        return rsx! {
            OverrideKey {
                label,
                edit_state,
                special_state,
                title,
                activate_handler,
            }
        };
    }
    if let Some(text) = dispatch.information_text {
        return rsx! {
            UnbindableNote {
                text,
            }
        };
    }
    rsx! {}
}

assert_component!(CurrentHotkeySlot);

pub mod components;
mod model;
mod view;

pub use view::HotkeySlotView;
mod state;

use components::conflict_slot::ConflictSlot;
use components::highlighted_slot::HighlightedSlot;
use components::idle_slot::IdleSlot;
use dioxus::prelude::{Element, component, rsx};
use model::HotkeySlotModel;
pub use state::SystemSlotState;
use tw_macro::assert_component;

#[component]
pub fn HotkeySlot(props: HotkeySlotView) -> Element {
    let model = HotkeySlotModel::from(&props);
    match model.state {
        SystemSlotState::Idleness => {
            let slot_label = model.slot_label.clone();
            let key_label = model.key_label.clone();
            let conflict = model.conflict;
            let tooltip_text = model.tooltip_text.clone();
            let tooltip_position = model.tooltip_position;
            let drag_state = model.drag_state;
            rsx! {
                IdleSlot {
                    slot_label,
                    key_label,
                    conflict,
                    tooltip_text,
                    tooltip_position,
                    drag_state,
                }
            }
        }
        SystemSlotState::HighlightState => {
            let slot_label = model.slot_label.clone();
            let key_label = model.key_label.clone();
            let conflict = model.conflict;
            let tooltip_text = model.tooltip_text.clone();
            let tooltip_position = model.tooltip_position;
            let drag_state = model.drag_state;
            rsx! {
                HighlightedSlot {
                    slot_label,
                    key_label,
                    conflict,
                    tooltip_text,
                    tooltip_position,
                    drag_state,
                }
            }
        }
        SystemSlotState::Conflict => {
            let slot_label = model.slot_label.clone();
            let key_label = model.key_label.clone();
            let conflict = model.conflict;
            let tooltip_text = model.tooltip_text.clone();
            let tooltip_position = model.tooltip_position;
            let drag_state = model.drag_state;
            rsx! {
                ConflictSlot {
                    slot_label,
                    key_label,
                    conflict,
                    tooltip_text,
                    tooltip_position,
                    drag_state,
                }
            }
        }
    }
}

assert_component!(HotkeySlot);

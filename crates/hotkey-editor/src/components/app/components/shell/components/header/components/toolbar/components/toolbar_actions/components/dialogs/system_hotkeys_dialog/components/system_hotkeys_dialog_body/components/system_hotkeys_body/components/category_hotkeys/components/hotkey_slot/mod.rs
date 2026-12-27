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
pub fn HotkeySlot(props: HotkeySlotModel) -> Element {
    match props.state {
        SystemSlotState::Idle => {
            let slot_label = props.slot_label.clone();
            let key_label = props.key_label.clone();
            let conflict = props.conflict;
            let tooltip_text = props.tooltip_text.clone();
            let tooltip_placement = props.tooltip_placement;
            let drag_state = props.drag_state;
            rsx! {
                IdleSlot {
                    slot_label,
                    key_label,
                    conflict,
                    tooltip_text,
                    tooltip_placement,
                    drag_state,
                }
            }
        }
        SystemSlotState::Highlighted => {
            let slot_label = props.slot_label.clone();
            let key_label = props.key_label.clone();
            let conflict = props.conflict;
            let tooltip_text = props.tooltip_text.clone();
            let tooltip_placement = props.tooltip_placement;
            let drag_state = props.drag_state;
            rsx! {
                HighlightedSlot {
                    slot_label,
                    key_label,
                    conflict,
                    tooltip_text,
                    tooltip_placement,
                    drag_state,
                }
            }
        }
        SystemSlotState::Conflict => {
            let slot_label = props.slot_label.clone();
            let key_label = props.key_label.clone();
            let conflict = props.conflict;
            let tooltip_text = props.tooltip_text.clone();
            let tooltip_placement = props.tooltip_placement;
            let drag_state = props.drag_state;
            rsx! {
                ConflictSlot {
                    slot_label,
                    key_label,
                    conflict,
                    tooltip_text,
                    tooltip_placement,
                    drag_state,
                }
            }
        }
    }
}

assert_component!(HotkeySlot);

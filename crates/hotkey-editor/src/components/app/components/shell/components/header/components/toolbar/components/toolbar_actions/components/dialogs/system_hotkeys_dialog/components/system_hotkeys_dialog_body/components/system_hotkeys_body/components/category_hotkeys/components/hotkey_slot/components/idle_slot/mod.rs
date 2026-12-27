mod model;
mod view;

pub use view::IdleSlotView;
mod style;

use super::slot_contents::SlotContents;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::IdleSlotModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn IdleSlot(props: IdleSlotModel) -> Element {
    let slot_label = props.slot_label;
    let key_label = props.key_label;
    let conflict = props.conflict;
    let tooltip_text = props.tooltip_text;
    let tooltip_placement = props.tooltip_placement;
    let drag_state = props.drag_state;
    rsx! {
        div {
            class: CLASS,
            SlotContents {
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

assert_component!(IdleSlot);

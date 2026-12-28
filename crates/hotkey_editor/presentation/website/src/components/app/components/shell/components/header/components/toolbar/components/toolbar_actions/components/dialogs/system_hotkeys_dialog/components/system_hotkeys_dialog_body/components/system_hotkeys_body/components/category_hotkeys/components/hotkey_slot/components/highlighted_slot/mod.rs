mod model;
mod view;

pub use view::HighlightedSlotView;
mod style;

use super::slot_contents::SlotContents;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::HighlightedSlotModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn HighlightedSlot(props: HighlightedSlotView) -> Element {
    let model = HighlightedSlotModel::from(&props);
    let slot_label = model.slot_label;
    let key_label = model.key_label;
    let conflict = model.conflict;
    let tooltip_text = model.tooltip_text;
    let tooltip_position = model.tooltip_position;
    let drag_state = model.drag_state;
    rsx! {
        div {
            class: CLASS,
            SlotContents {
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

assert_component!(HighlightedSlot);

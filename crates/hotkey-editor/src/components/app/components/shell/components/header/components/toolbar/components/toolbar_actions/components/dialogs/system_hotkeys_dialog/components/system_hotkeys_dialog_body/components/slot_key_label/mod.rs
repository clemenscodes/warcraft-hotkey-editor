pub mod components;
mod model;
mod view;

pub use view::SlotKeyLabelView;

use components::conflict_slot_key::ConflictSlotKey;
use components::plain_slot_key::PlainSlotKey;
use dioxus::prelude::{Element, component, rsx};
use model::SlotKeyLabelModel;
use tw_macro::assert_component;

#[component]
pub fn SlotKeyLabel(props: SlotKeyLabelModel) -> Element {
    match props.conflict {
        false => {
            let label = props.label.clone();
            rsx! {
                PlainSlotKey {
                    label,
                }
            }
        }
        true => {
            let label = props.label.clone();
            rsx! {
                ConflictSlotKey {
                    label,
                }
            }
        }
    }
}

assert_component!(SlotKeyLabel);

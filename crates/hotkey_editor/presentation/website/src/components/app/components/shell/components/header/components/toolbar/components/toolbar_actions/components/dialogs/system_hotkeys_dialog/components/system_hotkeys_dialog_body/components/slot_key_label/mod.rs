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
pub fn SlotKeyLabel(props: SlotKeyLabelView) -> Element {
    let model = SlotKeyLabelModel::from(&props);
    match model.conflict {
        false => {
            let label = model.label.clone();
            rsx! {
                PlainSlotKey {
                    label,
                }
            }
        }
        true => {
            let label = model.label.clone();
            rsx! {
                ConflictSlotKey {
                    label,
                }
            }
        }
    }
}

assert_component!(SlotKeyLabel);

pub mod components;
mod model;
mod view;

pub use view::InventorySlotView;

use components::inventory_filled_slot::InventoryFilledSlot;
use dioxus::prelude::{Element, component, rsx};
use model::InventorySlotModel;
use tw_macro::assert_component;

#[component]
pub fn InventorySlot(props: InventorySlotView) -> Element {
    let model = InventorySlotModel::from(&props);
    let content_entry = model.content_entry;
    let slot_index = content_entry.slot_index;
    let section_identity = content_entry.section_identity;
    let dragging_source = content_entry.dragging_source;
    let drop_target = content_entry.drop_target;
    let drag_follower = content_entry.drag_follower;
    rsx! {
        InventoryFilledSlot {
            slot_index,
            section_identity,
            dragging_source,
            drop_target,
            drag_follower,
        }
    }
}

assert_component!(InventorySlot);

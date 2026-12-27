pub mod components;
mod model;
mod view;

pub use view::InventorySlotView;

use components::inventory_empty_slot::InventoryEmptySlot;
use components::inventory_filled_slot::InventoryFilledSlot;
use dioxus::prelude::{Element, component, rsx};
use model::InventorySlotModel;
use tw_macro::assert_component;

#[component]
pub fn InventorySlot(props: InventorySlotModel) -> Element {
    let Some(content_entry) = props.content_entry else {
        return rsx! {
            InventoryEmptySlot {}
        };
    };
    let slot_index = content_entry.slot_index;
    let section_id = content_entry.section_id;
    let dragging_source = content_entry.dragging_source;
    let drop_target = content_entry.drop_target;
    let drag_follower = content_entry.drag_follower;
    rsx! {
        InventoryFilledSlot {
            slot_index,
            section_id,
            dragging_source,
            drop_target,
            drag_follower,
        }
    }
}

assert_component!(InventorySlot);

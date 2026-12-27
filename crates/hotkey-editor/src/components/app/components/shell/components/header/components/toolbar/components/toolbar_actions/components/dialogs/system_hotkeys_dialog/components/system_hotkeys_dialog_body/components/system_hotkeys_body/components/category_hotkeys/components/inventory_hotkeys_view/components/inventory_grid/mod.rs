pub mod components;
mod presentation;
mod style;

use components::inventory_slot::InventorySlot;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use presentation::use_inventory_grid;
use style::CLASS;
use tw_macro::assert_component;

pub(crate) use presentation::{
    DID_DRAG_MOVE, DRAG_MOVEMENT_THRESHOLD_PIXELS, DRAG_ORIGIN, DRAG_RAF_CLOSURE, DRAG_RAF_HANDLE,
    DragMovePoint, DragOrigin, DragRafClosure, InventoryFilledSlotEntry, InventorySlotEntry,
    LATEST_DRAG_MOVE, PENDING_INVENTORY_DRAG, PendingInventoryDrag, SUPPRESS_NEXT_CLICK,
    cancel_drag_raf,
};
pub use presentation::{InventoryDragFollower, InventoryDragSource};

#[component]
pub fn InventoryGrid() -> Element {
    let model = use_inventory_grid();
    rsx! {
        div {
            class: CLASS,
            style: model.frame,
            for InventorySlotEntry { content_entry } in model.entries {
                InventorySlot {
                    content_entry,
                }
            }
        }
    }
}

assert_component!(InventoryGrid);

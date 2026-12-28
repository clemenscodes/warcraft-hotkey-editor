pub mod components;
mod presentation;
mod style;

use components::inventory_slot::InventorySlot;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use presentation::use_inventory_grid;
use style::CLASS;
use tw_macro::assert_component;

pub(crate) use presentation::{
    CLICK_SUPPRESSION_STATE, DRAG_ANIMATION_FRAME_CLOSURE, DRAG_ANIMATION_FRAME_HANDLE,
    DRAG_MOVEMENT, DRAG_MOVEMENT_THRESHOLD_PIXELS, DragAnimationFrameClosure, DragMovePoint,
    DragOrigin, InventoryFilledSlotEntry, InventorySlotEntry, LATEST_DRAG_MOVE,
    PENDING_INVENTORY_DRAG, PendingInventoryDrag, cancel_drag_animation_frame, flush_drag_move,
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

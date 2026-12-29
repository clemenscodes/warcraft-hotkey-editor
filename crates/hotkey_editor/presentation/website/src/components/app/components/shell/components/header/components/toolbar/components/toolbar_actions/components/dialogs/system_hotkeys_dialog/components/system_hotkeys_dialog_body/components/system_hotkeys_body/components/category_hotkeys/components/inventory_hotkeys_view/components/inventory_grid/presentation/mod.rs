use crate::services::browser_page::{compute_neighbor_count, document, resolve_ancestor, window};
use crate::services::rejection::report_rejection;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::system_hotkeys_dialog::state::use_system_hotkeys_dialog_state;
use crate::services::drag_state::{CursorPoint, HitTestPoint};
use dioxus::prelude::{Asset, ReadableExt, Signal, WritableExt, asset, manganis, use_signal};
use std::cell::{Cell, RefCell};
use hotkey_editor_application::system_hotkey::slot::SlotGroup;
use hotkey_editor_application::system_hotkey::SystemHotkeySlot;
use hotkey_editor_application::identity::ObjectIdentity;
use wasm_bindgen::closure::Closure;

pub(crate) const DRAG_MOVEMENT_THRESHOLD_PIXELS: f64 = 4.0;

#[derive(Clone, Copy)]
pub(crate) struct DragOrigin {
    pub(crate) cursor_horizontal_position: f64,
    pub(crate) cursor_vertical_position: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct DragMovePoint {
    pub(crate) horizontal_client_position: f64,
    pub(crate) vertical_client_position: f64,
}

pub(crate) fn flush_drag_move(
    mut drop_target: Signal<Option<ObjectIdentity>>,
    mut drag_follower: Signal<Option<InventoryDragFollower>>,
    section_identity: ObjectIdentity,
) {
    let Some(point) = LATEST_DRAG_MOVE.with(|cell| cell.take()) else {
        return;
    };
    let current_follower = drag_follower.read().clone();
    let follower = current_follower.map(|follower| InventoryDragFollower {
        cursor_horizontal_position: point.horizontal_client_position,
        cursor_vertical_position: point.vertical_client_position,
        ..follower
    });
    drag_follower.set(follower);
    let target_section = maybe_target_section(point)
        .filter(|target_section| *target_section != section_identity);
    let target_change = *drop_target.read() != target_section;
    if target_change {
        drop_target.set(target_section);
    }
}

fn maybe_target_section(point: DragMovePoint) -> Option<ObjectIdentity> {
    let cursor_point = CursorPoint::from((
        point.horizontal_client_position,
        point.vertical_client_position,
    ));
    let hit_test_point = HitTestPoint::from(cursor_point);
    let target_element = document().element_from_point(
        hit_test_point.horizontal_position(),
        hit_test_point.vertical_position(),
    );
    let target_cell = target_element
        .and_then(|element| resolve_ancestor(&element, ".inventory-filled-slot"));
    let inventory_slots = SystemHotkeySlot::resolve_group(SlotGroup::Inventory);
    let target_slot = target_cell.and_then(|cell| {
        inventory_slots
            .into_iter()
            .nth(compute_neighbor_count(&cell))
    });
    target_slot.map(|slot| slot.section())
}

pub(crate) type DragAnimationFrameClosure = Closure<dyn FnMut(f64)>;

thread_local! {
    pub(crate) static CLICK_SUPPRESSION_STATE: Cell<bool> = const {Cell::new(false)};
    pub(crate) static DRAG_MOVEMENT: Cell<bool> = const {Cell::new(false)};

    pub(crate) static LATEST_DRAG_MOVE: Cell<Option<DragMovePoint>> = const {Cell::new(None)};

    pub(crate) static DRAG_ANIMATION_FRAME_HANDLE: Cell<Option<i32>> = const {Cell::new(None)};

    pub(crate) static DRAG_ANIMATION_FRAME_CLOSURE: RefCell<Option<DragAnimationFrameClosure>> = const {RefCell::new(None)};

    pub(crate) static PENDING_INVENTORY_DRAG: RefCell<Option<PendingInventoryDrag>> = const {RefCell::new(None)};
}

pub(crate) fn cancel_drag_animation_frame() {
    if let Some(handle) = DRAG_ANIMATION_FRAME_HANDLE.with(|cell| cell.replace(None)) {
        let window = window();
        report_rejection(window.cancel_animation_frame(handle));
    }
    LATEST_DRAG_MOVE.with(|cell| cell.set(None));
    DRAG_ANIMATION_FRAME_CLOSURE.with(|cell| cell.borrow_mut().take());
}

pub(crate) const SLOT_FRAME_GOLD: Asset = asset!(
    "/assets/webui/widgets/listitems/list-item-focus-border.png"
);

#[derive(Clone, PartialEq, Debug)]
pub struct InventoryDragFollower {
    pub(crate) section_identity: ObjectIdentity,
    pub(crate) label: String,
    pub(crate) horizontal_click_offset: f64,
    pub(crate) vertical_click_offset: f64,
    pub(crate) cursor_horizontal_position: f64,
    pub(crate) cursor_vertical_position: f64,
    pub(crate) width: f64,
    pub(crate) height: f64,
}

impl InventoryDragFollower {
    pub(crate) fn left_side(&self) -> f64 {
        self.cursor_horizontal_position - self.horizontal_click_offset
    }

    pub(crate) fn top(&self) -> f64 {
        self.cursor_vertical_position - self.vertical_click_offset
    }

    pub(crate) fn width(&self) -> f64 {
        self.width
    }

    pub(crate) fn height(&self) -> f64 {
        self.height
    }

    pub(crate) fn label(&self) -> &str {
        &self.label
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct InventoryDragSource {
    pub(crate) section_identity: ObjectIdentity,
}

#[derive(Clone, PartialEq)]
pub(crate) struct InventoryFilledSlotEntry {
    pub(crate) slot_index: usize,
    pub(crate) section_identity: ObjectIdentity,
    pub(crate) dragging_source: Signal<Option<InventoryDragSource>>,
    pub(crate) drop_target: Signal<Option<ObjectIdentity>>,
    pub(crate) drag_follower: Signal<Option<InventoryDragFollower>>,
}

#[derive(Clone, PartialEq)]
pub(crate) struct InventorySlotEntry {
    pub(crate) content_entry: InventoryFilledSlotEntry,
}

pub(crate) struct PendingInventoryDrag {
    pub(crate) origin: DragOrigin,
    pub(crate) section_identity: ObjectIdentity,
    pub(crate) label: String,
    pub(crate) horizontal_click_offset: f64,
    pub(crate) vertical_click_offset: f64,
    pub(crate) width: f64,
    pub(crate) height: f64,
    pub(crate) cell_element: web_sys::Element,
    pub(crate) pointer_identity: i32,
}

pub(super) struct InventoryGridModel {
    pub(super) frame: String,
    pub(super) entries: Vec<InventorySlotEntry>,
}

pub(super) fn use_inventory_grid() -> InventoryGridModel {
    let dialog_state = use_system_hotkeys_dialog_state();
    let drag_follower = dialog_state.drag_follower();
    let dragging_source = use_signal::<Option<InventoryDragSource>>(|| None);
    let drop_target = use_signal::<Option<ObjectIdentity>>(|| None);
    let frame_address = SLOT_FRAME_GOLD;
    let frame = format!("--wc3-slot-frame: url('{frame_address}');");
    let inventory_slots = SystemHotkeySlot::resolve_group(SlotGroup::Inventory);
    let entries = inventory_slots.into_iter().enumerate();
    let entries = entries.map(|(slot_index, slot)| InventorySlotEntry {
        content_entry: InventoryFilledSlotEntry {
            slot_index,
            section_identity: slot.section(),
            dragging_source,
            drop_target,
            drag_follower,
        },
    });
    let entries = entries.collect();
    InventoryGridModel { frame, entries }
}

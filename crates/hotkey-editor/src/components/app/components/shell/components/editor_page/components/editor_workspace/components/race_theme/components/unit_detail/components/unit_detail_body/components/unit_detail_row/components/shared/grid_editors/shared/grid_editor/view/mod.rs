use crate::services::drag_state::{DragFollower, DraggingSlot, DropTargetTile};
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use std::collections::HashMap;
use std::rc::Rc;
use warcraft_api::WarcraftObjectId;
use warcraft_keybinds::CustomKeys;
use warcraft_keybinds::{GridLayout, GridSlotId};

#[derive(Props, Clone, PartialEq)]
pub struct GridEditorView {
    pub heading: &'static str,
    pub slot_ids: Rc<[GridSlotId]>,
    pub loaded_keys: Signal<Option<CustomKeys>>,
    pub selected_slot: Signal<Option<GridSlotId>>,
    // The unit the selection was made on. A tile only renders selected, and only
    // this grid's own tile-clicks record the selection, when this matches
    // `host_unit_id` — so a shared ability selected on one unit does not light up
    // on every other visible unit that has it (the mobile pager shows many).
    pub selected_unit: Signal<Option<WarcraftObjectId>>,
    pub selected_from_research: Signal<bool>,
    pub selected_from_uprooted: Signal<bool>,
    pub tier_overrides: Signal<HashMap<WarcraftObjectId, usize>>,
    pub dragging_slot: Signal<Option<DraggingSlot>>,
    pub drop_target_tile: Signal<Option<DropTargetTile>>,
    pub drag_follower: Signal<Option<DragFollower>>,
    pub grid_layout: Signal<GridLayout>,
    pub update_hotkeys_on_move: Signal<bool>,
    pub hotkey_assign_request: Signal<bool>,
    #[props(default = false)]
    pub prevent_swap_on_drop: bool,
    #[props(default)]
    pub restrict_draggable_to: Vec<GridSlotId>,
    #[props(default)]
    pub host_unit_id: WarcraftObjectId,
}

impl Layer for GridEditorView {
    type Layer = PresentationLayer;
}

impl View for GridEditorView {}

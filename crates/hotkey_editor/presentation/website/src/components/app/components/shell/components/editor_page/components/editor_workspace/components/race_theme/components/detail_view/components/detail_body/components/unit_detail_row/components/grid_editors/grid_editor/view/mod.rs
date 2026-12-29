use crate::services::drag_state::{DragFollower, DraggingSlot, DropTargetTile};
use dioxus::prelude::{Props, Signal};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::custom_keys::KeysText;
use hotkey_editor_application::grid::GridBehavior;
use hotkey_editor_application::grid::TierSelection;
use hotkey_editor_application::grid::layout::GridLayout;
use hotkey_editor_application::identity::ObjectIdentity;
use hotkey_editor_application::slot::SlotIdentity;
use std::sync::Arc;

#[derive(Props, Clone, PartialEq)]
pub struct GridEditorView {
    #[props(default)]
    pub behavior: GridBehavior,
    pub heading: &'static str,
    pub slot_identities: Arc<[SlotIdentity]>,
    pub loaded_keys: Signal<KeysText>,
    pub selected_slot: Signal<Option<SlotIdentity>>,
    pub selected_unit: Signal<Option<ObjectIdentity>>,
    pub research_selection: Signal<bool>,
    pub uproot_selection: Signal<bool>,
    pub tier_overrides: Signal<TierSelection>,
    pub dragging_slot: Signal<Option<DraggingSlot>>,
    pub drop_target_tile: Signal<Option<DropTargetTile>>,
    pub drag_follower: Signal<Option<DragFollower>>,
    pub grid_layout: Signal<GridLayout>,
    pub hotkey_update_state: Signal<bool>,
    pub hotkey_assign_request: Signal<bool>,
    #[props(default = false)]
    pub swap_restriction: bool,
    #[props(default)]
    pub draggable_restriction: Vec<SlotIdentity>,
    #[props(default)]
    pub host_unit_identity: ObjectIdentity,
}

impl Layer for GridEditorView {
    type Layer = PresentationLayer;
}

impl View for GridEditorView {}

use super::view::InventoryFilledSlotView;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::system_hotkeys_dialog::components::system_hotkeys_dialog_body::components::system_hotkeys_body::components::category_hotkeys::components::inventory_hotkeys_view::components::inventory_grid::{
    InventoryDragFollower, InventoryDragSource,
};
use dioxus::prelude::Signal;
use hotkey_editor_application::identity::ObjectIdentity;
use domain_driven_design_application::model::Model;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::layer::Layer;

#[derive(Clone, PartialEq)]
pub struct InventoryFilledSlotModel {
    pub slot_index: usize,
    pub section_identity: ObjectIdentity,
    pub dragging_source: Signal<Option<InventoryDragSource>>,
    pub drop_target: Signal<Option<ObjectIdentity>>,
    pub drag_follower: Signal<Option<InventoryDragFollower>>,
}

impl From<&InventoryFilledSlotView> for InventoryFilledSlotModel {
    fn from(view: &InventoryFilledSlotView) -> Self {
        let InventoryFilledSlotView {
            slot_index,
            section_identity,
            dragging_source,
            drop_target,
            drag_follower,
        } = view.clone();
        Self {
            slot_index,
            section_identity,
            dragging_source,
            drop_target,
            drag_follower,
        }
    }
}

impl Layer for InventoryFilledSlotModel {
    type Layer = PresentationLayer;
}

impl Model for InventoryFilledSlotModel {
    type View = InventoryFilledSlotView;
}

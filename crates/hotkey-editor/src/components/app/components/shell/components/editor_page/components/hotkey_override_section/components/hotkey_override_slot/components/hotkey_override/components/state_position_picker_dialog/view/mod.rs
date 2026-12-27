use dioxus::prelude::Callback;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use keybind_core_slot::SlotIdentity;
use std::rc::Rc;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, PartialEq)]
pub struct StatePositionPickerDialogView {
    pub object_id: ObjectIdentity,
    pub display_name: String,
    pub picker_slots: Rc<[SlotIdentity]>,
    pub open: bool,
    pub on_open_change: Callback<bool>,
}

impl Layer for StatePositionPickerDialogView {
    type Layer = PresentationLayer;
}

impl View for StatePositionPickerDialogView {}

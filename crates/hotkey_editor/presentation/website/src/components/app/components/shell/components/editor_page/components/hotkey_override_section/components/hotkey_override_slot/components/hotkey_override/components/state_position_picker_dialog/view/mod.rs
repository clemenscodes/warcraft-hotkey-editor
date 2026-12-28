use dioxus::prelude::{Callback, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use keybind_core_slot::SlotIdentity;
use std::rc::Rc;
use warcraft_core_identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct StatePositionPickerDialogView {
    pub object_identity: ObjectIdentity,
    pub display_name: String,
    pub picker_slots: Rc<[SlotIdentity]>,
    pub open_state: bool,
    pub open_change_handler: Callback<bool>,
}

impl Layer for StatePositionPickerDialogView {
    type Layer = PresentationLayer;
}

impl View for StatePositionPickerDialogView {}

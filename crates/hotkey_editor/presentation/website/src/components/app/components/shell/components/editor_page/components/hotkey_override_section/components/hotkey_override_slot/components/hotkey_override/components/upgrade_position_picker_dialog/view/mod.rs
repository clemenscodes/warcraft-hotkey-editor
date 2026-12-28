use dioxus::prelude::{Callback, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use keybind_core_slot::SlotIdentity;
use std::rc::Rc;
use warcraft_core_identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct UpgradePositionPickerDialogView {
    pub upgrade_unit_identity: Option<ObjectIdentity>,
    pub display_name: String,
    pub picker_slots: Rc<[SlotIdentity]>,
    pub open_state: bool,
    pub open_change_handler: Callback<bool>,
}

impl Layer for UpgradePositionPickerDialogView {
    type Layer = PresentationLayer;
}

impl View for UpgradePositionPickerDialogView {}

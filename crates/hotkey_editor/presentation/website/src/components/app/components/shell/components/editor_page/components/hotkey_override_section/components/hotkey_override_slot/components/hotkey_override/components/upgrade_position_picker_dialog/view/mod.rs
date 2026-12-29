use dioxus::prelude::{Callback, Props};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::identity::ObjectIdentity;
use hotkey_editor_application::slot::SlotIdentity;
use std::sync::Arc;

#[derive(Props, Clone, PartialEq)]
pub struct UpgradePositionPickerDialogView {
    pub upgrade_unit_identity: Option<ObjectIdentity>,
    pub display_name: String,
    pub picker_slots: Arc<[SlotIdentity]>,
    pub open_state: bool,
    pub open_change_handler: Callback<bool>,
}

impl Layer for UpgradePositionPickerDialogView {
    type Layer = PresentationLayer;
}

impl View for UpgradePositionPickerDialogView {}

use super::view::UpgradePositionPickerDialogView;
use dioxus::prelude::Callback;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::identity::ObjectIdentity;
use hotkey_editor_application::slot::SlotIdentity;
use std::sync::Arc;

#[derive(Clone, PartialEq)]
pub struct UpgradePositionPickerDialogModel {
    pub upgrade_unit_identity: Option<ObjectIdentity>,
    pub display_name: String,
    pub picker_slots: Arc<[SlotIdentity]>,
    pub open_state: bool,
    pub open_change_handler: Callback<bool>,
}

impl From<&UpgradePositionPickerDialogView> for UpgradePositionPickerDialogModel {
    fn from(view: &UpgradePositionPickerDialogView) -> Self {
        let UpgradePositionPickerDialogView {
            upgrade_unit_identity,
            display_name,
            picker_slots,
            open_state,
            open_change_handler,
        } = view.clone();
        Self {
            upgrade_unit_identity,
            display_name,
            picker_slots,
            open_state,
            open_change_handler,
        }
    }
}

impl Layer for UpgradePositionPickerDialogModel {
    type Layer = PresentationLayer;
}

impl Model for UpgradePositionPickerDialogModel {
    type View = UpgradePositionPickerDialogView;
}

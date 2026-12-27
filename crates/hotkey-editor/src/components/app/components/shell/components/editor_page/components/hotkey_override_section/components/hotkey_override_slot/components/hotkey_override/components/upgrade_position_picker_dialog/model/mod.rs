use super::view::UpgradePositionPickerDialogView;
use dioxus::prelude::{Callback, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use keybind_core_slot::SlotIdentity;
use std::rc::Rc;
use warcraft_core_identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct UpgradePositionPickerDialogModel {
    pub upgrade_unit_id: Option<ObjectIdentity>,
    pub display_name: String,
    pub picker_slots: Rc<[SlotIdentity]>,
    pub open: bool,
    pub on_open_change: Callback<bool>,
}

impl From<&UpgradePositionPickerDialogView> for UpgradePositionPickerDialogModel {
    fn from(view: &UpgradePositionPickerDialogView) -> Self {
        let UpgradePositionPickerDialogView {
            upgrade_unit_id,
            display_name,
            picker_slots,
            open,
            on_open_change,
        } = view.clone();
        Self {
            upgrade_unit_id,
            display_name,
            picker_slots,
            open,
            on_open_change,
        }
    }
}

impl Layer for UpgradePositionPickerDialogModel {
    type Layer = PresentationLayer;
}

impl Model for UpgradePositionPickerDialogModel {
    type View = UpgradePositionPickerDialogView;
}

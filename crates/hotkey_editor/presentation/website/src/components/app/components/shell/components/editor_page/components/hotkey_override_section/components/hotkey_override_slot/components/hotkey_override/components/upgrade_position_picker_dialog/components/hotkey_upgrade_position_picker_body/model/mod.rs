use super::view::HotkeyUpgradePositionPickerBodyView;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::identity::ObjectIdentity;
use hotkey_editor_application::slot::SlotIdentity;
use std::sync::Arc;

#[derive(Clone, PartialEq)]
pub struct HotkeyUpgradePositionPickerBodyModel {
    pub upgrade_unit_identity: ObjectIdentity,
    pub picker_slots: Arc<[SlotIdentity]>,
}

impl From<&HotkeyUpgradePositionPickerBodyView> for HotkeyUpgradePositionPickerBodyModel {
    fn from(view: &HotkeyUpgradePositionPickerBodyView) -> Self {
        let HotkeyUpgradePositionPickerBodyView {
            upgrade_unit_identity,
            picker_slots,
        } = view.clone();
        Self {
            upgrade_unit_identity,
            picker_slots,
        }
    }
}

impl Layer for HotkeyUpgradePositionPickerBodyModel {
    type Layer = PresentationLayer;
}

impl Model for HotkeyUpgradePositionPickerBodyModel {
    type View = HotkeyUpgradePositionPickerBodyView;
}

use super::view::HotkeyUpgradePositionPickerBodyView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use keybind_core_slot::SlotIdentity;
use std::rc::Rc;
use warcraft_core_identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct HotkeyUpgradePositionPickerBodyModel {
    pub upgrade_unit_id: ObjectIdentity,
    pub picker_slots: Rc<[SlotIdentity]>,
}

impl From<&HotkeyUpgradePositionPickerBodyView> for HotkeyUpgradePositionPickerBodyModel {
    fn from(view: &HotkeyUpgradePositionPickerBodyView) -> Self {
        let HotkeyUpgradePositionPickerBodyView {
            upgrade_unit_id,
            picker_slots,
        } = view.clone();
        Self {
            upgrade_unit_id,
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

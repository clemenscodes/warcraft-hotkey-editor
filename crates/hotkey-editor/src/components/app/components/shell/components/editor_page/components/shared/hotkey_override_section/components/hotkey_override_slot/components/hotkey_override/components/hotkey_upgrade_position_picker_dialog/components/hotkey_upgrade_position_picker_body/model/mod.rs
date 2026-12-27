use super::view::HotkeyUpgradePositionPickerBodyView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use std::rc::Rc;
use warcraft_api::WarcraftObjectId;
use warcraft_keybinds::GridSlotId;

#[derive(Props, Clone, PartialEq)]
pub struct HotkeyUpgradePositionPickerBodyModel {
    pub upgrade_unit_id: WarcraftObjectId,
    pub picker_slots: Rc<[GridSlotId]>,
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

impl ddd::Layered for HotkeyUpgradePositionPickerBodyModel {
    type Layer = ddd::PresentationLayer;
}

impl ddd::Model for HotkeyUpgradePositionPickerBodyModel {
    type View = HotkeyUpgradePositionPickerBodyView;
}

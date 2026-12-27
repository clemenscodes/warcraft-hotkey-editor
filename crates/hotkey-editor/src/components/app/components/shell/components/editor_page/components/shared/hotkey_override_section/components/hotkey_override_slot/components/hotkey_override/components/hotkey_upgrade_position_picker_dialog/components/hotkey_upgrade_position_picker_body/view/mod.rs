use super::HotkeyUpgradePositionPickerBody;
use super::model::HotkeyUpgradePositionPickerBodyModel;
use browser_kit::frame::Render;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use std::rc::Rc;
use warcraft_api::WarcraftObjectId;
use warcraft_keybinds::GridSlotId;

#[derive(Clone, PartialEq, Default)]
pub struct HotkeyUpgradePositionPickerBodyView {
    pub upgrade_unit_id: WarcraftObjectId,
    pub picker_slots: Rc<[GridSlotId]>,
}

impl Layer for HotkeyUpgradePositionPickerBodyView {
    type Layer = PresentationLayer;
}

impl View for HotkeyUpgradePositionPickerBodyView {}

impl Render for HotkeyUpgradePositionPickerBodyView {
    type Model = HotkeyUpgradePositionPickerBodyModel;
    type Output = Element;
    fn render(&self) -> Self::Output {
        let upgrade_unit_id = self.upgrade_unit_id;
        let picker_slots = self.picker_slots.clone();
        rsx! {
            HotkeyUpgradePositionPickerBody {
                upgrade_unit_id,
                picker_slots,
            }
        }
    }
}

impl ddd::Layered for HotkeyUpgradePositionPickerBodyView {
    type Layer = ddd::PresentationLayer;
}

impl ddd::View for HotkeyUpgradePositionPickerBodyView {}

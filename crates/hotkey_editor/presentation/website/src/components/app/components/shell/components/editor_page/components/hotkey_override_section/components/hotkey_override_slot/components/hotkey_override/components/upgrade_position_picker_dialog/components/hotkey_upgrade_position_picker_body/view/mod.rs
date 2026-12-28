use super::HotkeyUpgradePositionPickerBody;
use browser_application::frame::Region;
use dioxus::prelude::{Element, Props, rsx};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use keybind_core_slot::SlotIdentity;
use std::rc::Rc;
use warcraft_core_identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq, Default)]
pub struct HotkeyUpgradePositionPickerBodyView {
    pub upgrade_unit_identity: ObjectIdentity,
    pub picker_slots: Rc<[SlotIdentity]>,
}

impl Layer for HotkeyUpgradePositionPickerBodyView {
    type Layer = PresentationLayer;
}

impl View for HotkeyUpgradePositionPickerBodyView {}

impl Region for HotkeyUpgradePositionPickerBodyView {
    type Output = Element;
    fn render(&self) -> Self::Output {
        let upgrade_unit_identity = self.upgrade_unit_identity;
        let picker_slots = self.picker_slots.clone();
        rsx! {
            HotkeyUpgradePositionPickerBody {
                upgrade_unit_identity,
                picker_slots,
            }
        }
    }
}

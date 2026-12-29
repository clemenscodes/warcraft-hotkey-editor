use super::HotkeyUpgradePositionPickerBody;
use browser_application::frame::Region;
use dioxus::prelude::{Element, Props, rsx};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::identity::ObjectIdentity;
use hotkey_editor_application::slot::SlotIdentity;
use std::sync::Arc;

#[derive(Props, Clone, PartialEq, Default)]
pub struct HotkeyUpgradePositionPickerBodyView {
    pub upgrade_unit_identity: ObjectIdentity,
    pub picker_slots: Arc<[SlotIdentity]>,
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

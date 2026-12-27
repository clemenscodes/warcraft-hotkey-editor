use super::HotkeyUpgradePositionPickerBody;
use browser_application::frame::Region;
use dioxus::prelude::{Element, rsx};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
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

impl Region for HotkeyUpgradePositionPickerBodyView {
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

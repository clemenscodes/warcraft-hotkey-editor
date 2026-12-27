use super::HotkeyAltPositionPickerDialogBody;
use browser_application::frame::Region;
use dioxus::prelude::{Element, rsx};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use keybind_core_slot::SlotIdentity;
use std::rc::Rc;
use warcraft_core_identity::ObjectIdentity;

#[derive(Clone, PartialEq, Default)]
pub struct HotkeyAltPositionPickerDialogBodyView {
    pub object_id: ObjectIdentity,
    pub picker_slots: Rc<[SlotIdentity]>,
}

impl Layer for HotkeyAltPositionPickerDialogBodyView {
    type Layer = PresentationLayer;
}

impl View for HotkeyAltPositionPickerDialogBodyView {}

impl Region for HotkeyAltPositionPickerDialogBodyView {
    type Output = Element;
    fn render(&self) -> Self::Output {
        let object_id = self.object_id;
        let picker_slots = self.picker_slots.clone();
        rsx! {
            HotkeyAltPositionPickerDialogBody {
                object_id,
                picker_slots,
            }
        }
    }
}

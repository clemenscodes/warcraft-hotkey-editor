use super::HotkeyAlternativePositionPickerDialogBody;
use browser_application::frame::Region;
use dioxus::prelude::{Element, Props, rsx};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use keybind_core_slot::SlotIdentity;
use std::rc::Rc;
use warcraft_core_identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq, Default)]
pub struct HotkeyAlternativePositionPickerDialogBodyView {
    pub object_identity: ObjectIdentity,
    pub picker_slots: Rc<[SlotIdentity]>,
}

impl Layer for HotkeyAlternativePositionPickerDialogBodyView {
    type Layer = PresentationLayer;
}

impl View for HotkeyAlternativePositionPickerDialogBodyView {}

impl Region for HotkeyAlternativePositionPickerDialogBodyView {
    type Output = Element;
    fn render(&self) -> Self::Output {
        let object_identity = self.object_identity;
        let picker_slots = self.picker_slots.clone();
        rsx! {
            HotkeyAlternativePositionPickerDialogBody {
                object_identity,
                picker_slots,
            }
        }
    }
}

use super::HotkeyAlternativePositionPickerDialogBody;
use browser_application::frame::Region;
use dioxus::prelude::{Element, Props, rsx};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::identity::ObjectIdentity;
use hotkey_editor_application::slot::SlotIdentity;
use std::sync::Arc;

#[derive(Props, Clone, PartialEq, Default)]
pub struct HotkeyAlternativePositionPickerDialogBodyView {
    pub object_identity: ObjectIdentity,
    pub picker_slots: Arc<[SlotIdentity]>,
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

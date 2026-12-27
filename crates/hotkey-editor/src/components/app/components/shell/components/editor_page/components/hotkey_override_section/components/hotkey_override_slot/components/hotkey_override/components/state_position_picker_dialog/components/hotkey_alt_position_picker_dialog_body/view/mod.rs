use super::HotkeyAltPositionPickerDialogBody;
use browser_application::frame::Region;
use dioxus::prelude::{Element, rsx};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use std::rc::Rc;
use warcraft_api::WarcraftObjectId;
use warcraft_keybinds::GridSlotId;

#[derive(Clone, PartialEq, Default)]
pub struct HotkeyAltPositionPickerDialogBodyView {
    pub object_id: WarcraftObjectId,
    pub picker_slots: Rc<[GridSlotId]>,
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

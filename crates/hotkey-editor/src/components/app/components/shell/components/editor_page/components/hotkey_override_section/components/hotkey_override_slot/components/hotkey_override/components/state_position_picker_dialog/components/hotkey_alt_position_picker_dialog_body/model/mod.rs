use super::view::HotkeyAltPositionPickerDialogBodyView;
use dioxus::prelude::Props;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use keybind_core_slot::SlotIdentity;
use std::rc::Rc;
use warcraft_core_identity::ObjectIdentity;

#[derive(Props, Clone, PartialEq)]
pub struct HotkeyAltPositionPickerDialogBodyModel {
    pub object_id: ObjectIdentity,
    pub picker_slots: Rc<[SlotIdentity]>,
}

impl From<&HotkeyAltPositionPickerDialogBodyView> for HotkeyAltPositionPickerDialogBodyModel {
    fn from(view: &HotkeyAltPositionPickerDialogBodyView) -> Self {
        let HotkeyAltPositionPickerDialogBodyView {
            object_id,
            picker_slots,
        } = view.clone();
        Self {
            object_id,
            picker_slots,
        }
    }
}

impl Layer for HotkeyAltPositionPickerDialogBodyModel {
    type Layer = PresentationLayer;
}

impl Model for HotkeyAltPositionPickerDialogBodyModel {
    type View = HotkeyAltPositionPickerDialogBodyView;
}

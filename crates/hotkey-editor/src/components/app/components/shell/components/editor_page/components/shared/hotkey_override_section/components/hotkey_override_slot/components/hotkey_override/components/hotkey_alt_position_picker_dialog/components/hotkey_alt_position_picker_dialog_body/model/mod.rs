use super::view::HotkeyAltPositionPickerDialogBodyView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use std::rc::Rc;
use warcraft_api::WarcraftObjectId;
use warcraft_keybinds::GridSlotId;

#[derive(Props, Clone, PartialEq)]
pub struct HotkeyAltPositionPickerDialogBodyModel {
    pub object_id: WarcraftObjectId,
    pub picker_slots: Rc<[GridSlotId]>,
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

impl ddd::Layered for HotkeyAltPositionPickerDialogBodyModel {
    type Layer = ddd::PresentationLayer;
}

impl ddd::Model for HotkeyAltPositionPickerDialogBodyModel {
    type View = HotkeyAltPositionPickerDialogBodyView;
}

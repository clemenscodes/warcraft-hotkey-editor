use super::view::HotkeyAltPositionPickerDialogView;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::model::Model;
use std::rc::Rc;
use warcraft_api::WarcraftObjectId;
use warcraft_keybinds::GridSlotId;

#[derive(Props, Clone, PartialEq)]
pub struct HotkeyAltPositionPickerDialogModel {
    pub object_id: WarcraftObjectId,
    pub display_name: String,
    pub picker_slots: Rc<[GridSlotId]>,
    pub open: bool,
    pub on_open_change: Callback<bool>,
}

impl From<&HotkeyAltPositionPickerDialogView> for HotkeyAltPositionPickerDialogModel {
    fn from(view: &HotkeyAltPositionPickerDialogView) -> Self {
        let HotkeyAltPositionPickerDialogView {
            object_id,
            display_name,
            picker_slots,
            open,
            on_open_change,
        } = view.clone();
        Self {
            object_id,
            display_name,
            picker_slots,
            open,
            on_open_change,
        }
    }
}

impl Layer for HotkeyAltPositionPickerDialogModel {
    type Layer = PresentationLayer;
}

impl Model for HotkeyAltPositionPickerDialogModel {
    type View = HotkeyAltPositionPickerDialogView;
}

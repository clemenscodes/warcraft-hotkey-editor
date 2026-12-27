use super::view::StatePositionPickerDialogView;
use dioxus::prelude::{Callback, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::model::Model;
use std::rc::Rc;
use warcraft_api::WarcraftObjectId;
use warcraft_keybinds::GridSlotId;

#[derive(Props, Clone, PartialEq)]
pub struct StatePositionPickerDialogModel {
    pub object_id: WarcraftObjectId,
    pub display_name: String,
    pub picker_slots: Rc<[GridSlotId]>,
    pub open: bool,
    pub on_open_change: Callback<bool>,
}

impl From<&StatePositionPickerDialogView> for StatePositionPickerDialogModel {
    fn from(view: &StatePositionPickerDialogView) -> Self {
        let StatePositionPickerDialogView {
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

impl Layer for StatePositionPickerDialogModel {
    type Layer = PresentationLayer;
}

impl Model for StatePositionPickerDialogModel {
    type View = StatePositionPickerDialogView;
}

use super::view::StatePositionPickerDialogView;
use dioxus::prelude::Callback;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::identity::ObjectIdentity;
use hotkey_editor_application::slot::SlotIdentity;
use std::sync::Arc;

#[derive(Clone, PartialEq)]
pub struct StatePositionPickerDialogModel {
    pub object_identity: ObjectIdentity,
    pub display_name: String,
    pub picker_slots: Arc<[SlotIdentity]>,
    pub open_state: bool,
    pub open_change_handler: Callback<bool>,
}

impl From<&StatePositionPickerDialogView> for StatePositionPickerDialogModel {
    fn from(view: &StatePositionPickerDialogView) -> Self {
        let StatePositionPickerDialogView {
            object_identity,
            display_name,
            picker_slots,
            open_state,
            open_change_handler,
        } = view.clone();
        Self {
            object_identity,
            display_name,
            picker_slots,
            open_state,
            open_change_handler,
        }
    }
}

impl Layer for StatePositionPickerDialogModel {
    type Layer = PresentationLayer;
}

impl Model for StatePositionPickerDialogModel {
    type View = StatePositionPickerDialogView;
}

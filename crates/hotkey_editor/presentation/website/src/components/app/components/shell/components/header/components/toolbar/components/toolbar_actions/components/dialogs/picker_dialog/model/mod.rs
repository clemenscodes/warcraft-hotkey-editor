use super::view::PickerDialogView;
use dioxus::prelude::EventHandler;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::key::KeyCode;
use std::collections::BTreeMap;

#[derive(Clone, PartialEq)]
pub struct PickerDialogModel {
    pub title: String,
    pub current_code: KeyCode,
    pub conflicts: BTreeMap<KeyCode, Vec<String>>,
    pub open_state: bool,
    pub pick_handler: EventHandler<KeyCode>,
    pub close_handler: EventHandler<()>,
}

impl From<&PickerDialogView> for PickerDialogModel {
    fn from(view: &PickerDialogView) -> Self {
        let PickerDialogView {
            title,
            current_code,
            conflicts,
            open_state,
            pick_handler,
            close_handler,
        } = view.clone();
        Self {
            title,
            current_code,
            conflicts,
            open_state,
            pick_handler,
            close_handler,
        }
    }
}

impl Layer for PickerDialogModel {
    type Layer = PresentationLayer;
}

impl Model for PickerDialogModel {
    type View = PickerDialogView;
}

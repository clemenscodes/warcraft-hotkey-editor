use super::view::KeyPickerColumnView;
use crate::components::app::components::shell::components::key_picker_board::KeyCell;
use dioxus::prelude::EventHandler;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::key::KeyCode;

#[derive(Clone, PartialEq)]
pub struct KeyPickerColumnModel {
    pub rows: Vec<Vec<KeyCell>>,
    pub pick_handler: EventHandler<KeyCode>,
}

impl From<&KeyPickerColumnView> for KeyPickerColumnModel {
    fn from(view: &KeyPickerColumnView) -> Self {
        let KeyPickerColumnView { rows, pick_handler } = view.clone();
        Self { rows, pick_handler }
    }
}

impl Layer for KeyPickerColumnModel {
    type Layer = PresentationLayer;
}

impl Model for KeyPickerColumnModel {
    type View = KeyPickerColumnView;
}

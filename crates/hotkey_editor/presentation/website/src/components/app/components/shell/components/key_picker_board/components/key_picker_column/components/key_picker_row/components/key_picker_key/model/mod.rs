use super::view::KeyPickerKeyView;
use crate::components::app::components::shell::components::key_picker_board::KeyCell;
use dioxus::prelude::EventHandler;
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::model::Model;
use hotkey_editor_application::key::KeyCode;

#[derive(Clone, PartialEq)]
pub struct KeyPickerKeyModel {
    pub cell: KeyCell,
    pub pick_handler: EventHandler<KeyCode>,
}

impl From<&KeyPickerKeyView> for KeyPickerKeyModel {
    fn from(view: &KeyPickerKeyView) -> Self {
        let KeyPickerKeyView { cell, pick_handler } = view.clone();
        Self { cell, pick_handler }
    }
}

impl Layer for KeyPickerKeyModel {
    type Layer = PresentationLayer;
}

impl Model for KeyPickerKeyModel {
    type View = KeyPickerKeyView;
}

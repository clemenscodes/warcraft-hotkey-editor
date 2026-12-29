use crate::components::app::components::shell::components::key_picker_board::KeyCell;
use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::key::KeyCode;

#[derive(Props, Clone, PartialEq)]
pub struct KeyPickerRowView {
    pub keys: Vec<KeyCell>,
    pub pick_handler: EventHandler<KeyCode>,
}

impl Layer for KeyPickerRowView {
    type Layer = PresentationLayer;
}

impl View for KeyPickerRowView {}

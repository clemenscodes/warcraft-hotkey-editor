use super::cell::KeyColumn;
use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::key::KeyCode;

#[derive(Props, Clone, PartialEq)]
pub struct KeyPickerBoardView {
    pub columns: Vec<KeyColumn>,
    pub pick_handler: EventHandler<KeyCode>,
}

impl Layer for KeyPickerBoardView {
    type Layer = PresentationLayer;
}

impl View for KeyPickerBoardView {}

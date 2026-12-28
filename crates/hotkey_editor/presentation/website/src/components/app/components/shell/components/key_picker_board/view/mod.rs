use super::cell::KeyColumn;
use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_key::KeyCode;

#[derive(Props, Clone, PartialEq)]
pub struct KeyPickerBoardView {
    pub columns: Vec<KeyColumn>,
    pub pick_handler: EventHandler<KeyCode>,
}

impl Layer for KeyPickerBoardView {
    type Layer = PresentationLayer;
}

impl View for KeyPickerBoardView {}

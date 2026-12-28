use crate::components::app::components::shell::components::key_picker_board::KeyCell;
use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_key::KeyCode;

#[derive(Props, Clone, PartialEq)]
pub struct KeyPickerColumnView {
    pub rows: Vec<Vec<KeyCell>>,
    pub pick_handler: EventHandler<KeyCode>,
}

impl Layer for KeyPickerColumnView {
    type Layer = PresentationLayer;
}

impl View for KeyPickerColumnView {}

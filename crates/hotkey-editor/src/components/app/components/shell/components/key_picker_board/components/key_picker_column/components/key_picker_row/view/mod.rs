use crate::components::app::components::shell::components::key_picker_board::KeyCell;
use dioxus::prelude::EventHandler;
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;
use warcraft_core_key::KeyCode;

#[derive(Clone, PartialEq)]
pub struct KeyPickerRowView {
    pub keys: Vec<KeyCell>,
    pub on_pick: EventHandler<KeyCode>,
}

impl Layer for KeyPickerRowView {
    type Layer = PresentationLayer;
}

impl View for KeyPickerRowView {}

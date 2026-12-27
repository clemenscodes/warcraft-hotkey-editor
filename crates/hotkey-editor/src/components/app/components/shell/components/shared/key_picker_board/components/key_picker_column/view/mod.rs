use crate::components::app::components::shell::components::shared::key_picker_board::KeyCell;
use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;
use warcraft_keybinds::KeyCode;

#[derive(Clone, PartialEq)]
pub struct KeyPickerColumnView {
    pub rows: Vec<Vec<KeyCell>>,
    pub on_pick: EventHandler<KeyCode>,
}

impl Layer for KeyPickerColumnView {
    type Layer = PresentationLayer;
}

impl View for KeyPickerColumnView {}

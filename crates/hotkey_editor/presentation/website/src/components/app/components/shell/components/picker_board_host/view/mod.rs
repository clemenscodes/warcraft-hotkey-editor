use crate::components::app::components::shell::components::key_picker_board::KeyColumn;
use dioxus::prelude::{EventHandler, Props};
use domain_driven_design_application::layer::Layer;
use domain_driven_design_application::layer::PresentationLayer;
use domain_driven_design_application::view::View;
use hotkey_editor_application::key::KeyCode;

#[derive(Props, Clone, PartialEq)]
pub struct PickerBoardHostView {
    pub columns: Vec<KeyColumn>,
    pub pick_handler: EventHandler<KeyCode>,
    pub close_handler: EventHandler<()>,
}

impl Layer for PickerBoardHostView {
    type Layer = PresentationLayer;
}

impl View for PickerBoardHostView {}

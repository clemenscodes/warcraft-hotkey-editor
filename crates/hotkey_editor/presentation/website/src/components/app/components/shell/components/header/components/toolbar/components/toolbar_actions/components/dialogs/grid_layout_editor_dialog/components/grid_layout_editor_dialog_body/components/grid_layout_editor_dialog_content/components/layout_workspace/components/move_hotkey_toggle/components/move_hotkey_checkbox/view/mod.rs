use dioxus::prelude::{EventHandler, FormEvent, Props};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Props, Clone, PartialEq)]
pub struct MoveHotkeyCheckboxView {
    pub check_state: bool,
    pub toggle_handler: EventHandler<FormEvent>,
}

impl Layer for MoveHotkeyCheckboxView {
    type Layer = PresentationLayer;
}

impl View for MoveHotkeyCheckboxView {}

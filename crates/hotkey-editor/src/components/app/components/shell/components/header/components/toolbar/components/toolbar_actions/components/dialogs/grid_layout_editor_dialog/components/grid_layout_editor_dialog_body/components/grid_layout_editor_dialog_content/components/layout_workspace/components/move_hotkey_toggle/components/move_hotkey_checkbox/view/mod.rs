use dioxus::prelude::{EventHandler, FormEvent};
use domain_driven_design_core::layer::Layer;
use domain_driven_design_core::layer::PresentationLayer;
use domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct MoveHotkeyCheckboxView {
    pub check_state: bool,
    pub on_toggle: EventHandler<FormEvent>,
}

impl Layer for MoveHotkeyCheckboxView {
    type Layer = PresentationLayer;
}

impl View for MoveHotkeyCheckboxView {}

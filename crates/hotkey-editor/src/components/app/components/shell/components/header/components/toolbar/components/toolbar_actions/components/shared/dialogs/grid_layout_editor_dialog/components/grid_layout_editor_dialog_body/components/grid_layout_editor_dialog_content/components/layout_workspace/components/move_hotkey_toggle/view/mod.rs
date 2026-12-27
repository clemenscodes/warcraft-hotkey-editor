use dioxus::prelude::*;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct MoveHotkeyToggleView {
    pub checked: bool,
    pub on_toggle: EventHandler<FormEvent>,
}

impl Layer for MoveHotkeyToggleView {
    type Layer = PresentationLayer;
}

impl View for MoveHotkeyToggleView {}

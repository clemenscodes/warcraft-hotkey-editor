use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::layer::PresentationLayer;
use stack_domain_driven_design_core::view::View;

#[derive(Clone, PartialEq)]
pub struct SystemSlotKeyView {
    pub label: String,
    pub conflict: bool,
}

impl Layer for SystemSlotKeyView {
    type Layer = PresentationLayer;
}

impl View for SystemSlotKeyView {}
